use anyhow::{Context, Result};
#[cfg(not(target_os = "android"))]
mod lan;
use std::{env, path::PathBuf};

#[tokio::main]
async fn main() -> Result<()> {
    let directory = |name, default: &str| {
        env::var_os(name).map_or_else(|| PathBuf::from(default), PathBuf::from)
    };
    let mut args = env::args().skip(1);
    let mode = args.next();
    let lan_ip: Option<std::net::Ipv4Addr> = if mode.as_deref() == Some("lan") {
        Some(args.next().context("missing LAN address")?.parse()?)
    } else {
        None
    };
    anyhow::ensure!(args.next().is_none(), "unexpected argument");
    let root = directory("FUNCLASH_DATA", "funclash-data");
    let port = env::var("FUNCLASH_PROXY_PORT")
        .unwrap_or_else(|_| "7890".into())
        .parse()?;
    let web = match mode.as_deref() {
        #[cfg(not(target_os = "android"))]
        Some("managed" | "lan") => {
            return managed(root, port, directory("FUNCLASH_WEB", "web"), lan_ip).await;
        }
        Some("serve") | None => Some(directory("FUNCLASH_WEB", "web")),
        Some("api") => None,
        Some("-h" | "--help") => {
            println!(
                "funclash-cli [serve|api|lan <private-ip>]\nlan      HTTPS API and optional panel on a private IPv4 address\nserve    Serve the Flutter web panel and API\napi      Serve the API only\nEnvironment: FUNCLASH_DATA, FUNCLASH_KEY_FILE, FUNCLASH_WEB, FUNCLASH_LISTEN, FUNCLASH_PROXY_PORT, FUNCLASH_PANEL_ORIGINS"
            );
            return Ok(());
        }
        _ => anyhow::bail!("expected serve, api or lan <private-ip>"),
    };
    funclash_api::serve(
        root,
        web,
        env::var("FUNCLASH_LISTEN")
            .unwrap_or_else(|_| "127.0.0.1:8818".into())
            .parse()?,
        port,
    )
    .await
}

#[cfg(not(target_os = "android"))]
async fn managed(
    root: PathBuf,
    port: u16,
    web: PathBuf,
    lan_ip: Option<std::net::Ipv4Addr>,
) -> Result<()> {
    use std::io::{BufRead, Write};
    let key = if lan_ip.is_none() && env::var_os("FUNCLASH_KEY_STDIN").is_some() {
        let mut key = [0; 32];
        std::io::Read::read_exact(&mut std::io::stdin(), &mut key)?;
        Some(key)
    } else {
        None
    };
    let (tx, rx) =
        tokio::sync::oneshot::channel::<(String, std::sync::Arc<funclash_api::Access>)>();
    let assets = web.join("index.html").is_file().then_some(web);
    let owner = async {
        let (link, access) = rx.await?;
        if let Some(ip) = lan_ip {
            let shared = lan::Share::open(&root, ip, &link, true).await?;
            let path = root.join("panel.link");
            lan::private_file(&path, shared.link.as_bytes())?;
            eprintln!(
                "HTTPS management https://{ip}:8818/  Private management link {}",
                path.display()
            );
            return std::future::pending::<Result<()>>().await;
        }
        let (send, mut commands) = tokio::sync::mpsc::channel(2);
        std::thread::spawn(move || {
            for line in std::io::stdin()
                .lock()
                .lines()
                .map_while(std::result::Result::ok)
            {
                if send.blocking_send(line).is_err() {
                    break;
                }
            }
        });
        writeln!(std::io::stdout().lock(), "{link}")?;
        let mut active = None;
        while let Some(command) = commands.recv().await {
            let answer = match command.as_str() {
                "off" => {
                    access.clear()?;
                    active = None;
                    "off"
                }
                address => match address.parse::<std::net::Ipv4Addr>() {
                    Ok(ip) if active.is_none() => {
                        active = lan::Share::open(&root, ip, &link, false).await.ok();
                        active
                            .as_ref()
                            .map_or("error", |server| server.link.as_str())
                    }
                    _ => "error",
                },
            };
            writeln!(std::io::stdout().lock(), "{answer}")?;
        }
        Ok(())
    };
    tokio::select! {
        result = funclash_api::managed(root.clone(), assets, port, tx, key) => result,
        result = owner => result,
    }
}
