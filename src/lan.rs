use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Write,
    net::{Ipv4Addr, SocketAddr},
    path::Path,
    sync::Arc,
    time::Duration,
};
use tokio::{
    net::{TcpListener, TcpStream},
    task::JoinSet,
    time::timeout,
};
use tokio_rustls::{
    TlsAcceptor,
    rustls::{ServerConfig, crypto::aws_lc_rs, pki_types::PrivatePkcs8KeyDer},
};

pub fn private_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(path.parent().context("invalid path")?)?;
    tmp.write_all(bytes)?;
    tmp.as_file().sync_all()?;
    tmp.persist(path)?;
    Ok(())
}

pub struct Share {
    pub link: String,
    _tasks: JoinSet<()>,
}

impl Share {
    pub async fn open(root: &Path, ip: Ipv4Addr, local: &str, admin: bool) -> Result<Self> {
        ensure!(ip.is_private(), "select a private IPv4 address");
        let (address, token) = local
            .strip_prefix("http://")
            .and_then(|s| s.split_once("/#token="))
            .context("invalid host")?;
        let target: SocketAddr = address.parse()?;
        ensure!(target.ip().is_loopback(), "invalid host");
        let listener = TcpListener::bind((ip, 8818)).await?;
        let cert_file = root.join(format!("{ip}.der"));
        let key_file = root.join(format!("{ip}.pk8"));
        if !cert_file.try_exists()? || !key_file.try_exists()? {
            let identity = rcgen::generate_simple_self_signed(vec![ip.to_string()])?;
            private_file(&key_file, &identity.signing_key.serialize_der())?;
            private_file(&cert_file, identity.cert.der().as_ref())?;
        }
        let cert = fs::read(cert_file)?;
        let pin = format!("{:x}", Sha256::digest(&cert));
        let config = ServerConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
            .with_safe_default_protocol_versions()?
            .with_no_client_auth()
            .with_single_cert(
                vec![cert.into()],
                PrivatePkcs8KeyDer::from(fs::read(key_file)?).into(),
            )?;
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let mut tasks = JoinSet::new();
        tasks.spawn(async move {
            let mut peers = JoinSet::new();
            loop {
                tokio::select! {
                    _ = peers.join_next(), if !peers.is_empty() => {},
                    incoming = listener.accept(), if peers.len() < 64 => {
                        let Ok((stream, addr)) = incoming else { break };
                        if !matches!(addr.ip(), std::net::IpAddr::V4(peer) if peer.is_private()) {
                            continue;
                        }
                        let tls = acceptor.clone();
                        peers.spawn(async move {
                            let handshake = timeout(Duration::from_secs(6), tls.accept(stream));
                            let Ok(Ok(mut remote)) = handshake.await else { return };
                            if let Ok(mut api) = TcpStream::connect(target).await {
                                let _ = tokio::io::copy_bidirectional(&mut remote, &mut api).await;
                            }
                        });
                    }
                }
            }
        });
        Ok(Self {
            link: if admin {
                format!("https://{ip}:8818/#token={token}&sha256={pin}")
            } else {
                format!("https://{ip}:8818/#sha256={pin}")
            },
            _tasks: tasks,
        })
    }
}
