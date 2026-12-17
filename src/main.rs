use anyhow::Result;
use std::{env, path::PathBuf};

#[tokio::main]
async fn main() -> Result<()> {
    let directory = |name, default: &str| {
        env::var_os(name).map_or_else(|| PathBuf::from(default), PathBuf::from)
    };
    let mut args = env::args().skip(1);
    let web = match args.next().as_deref() {
        Some("serve") | None => Some(directory("FUNCLASH_WEB", "web")),
        Some("api") => None,
        Some("-h" | "--help") => {
            println!(
                "funclash-cli [serve|api]\nserve    Serve the Flutter web panel and API\napi      Serve the API only\nEnvironment: FUNCLASH_DATA, FUNCLASH_WEB, FUNCLASH_LISTEN, FUNCLASH_PROXY_PORT, FUNCLASH_PANEL_ORIGINS"
            );
            return Ok(());
        }
        _ => anyhow::bail!("expected serve or api"),
    };
    anyhow::ensure!(args.next().is_none(), "unexpected argument");
    funclash_api::serve(
        directory("FUNCLASH_DATA", "funclash-data"),
        web,
        env::var("FUNCLASH_LISTEN")
            .unwrap_or_else(|_| "127.0.0.1:8818".into())
            .parse()?,
        env::var("FUNCLASH_PROXY_PORT")
            .unwrap_or_else(|_| "7890".into())
            .parse()?,
    )
    .await
}
