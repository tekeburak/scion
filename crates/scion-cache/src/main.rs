//! `scion-cache` binary: serve `ObjectService` on `--listen`, forwarding to
//! the one server at `--upstream`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

use clap::Parser;
use tokio::net::TcpListener;

#[derive(Parser)]
#[command(name = "scion-cache", version = scion_types::version(), about = "Scion regional cache tier")]
struct Cli {
    /// The server this cache forwards to, e.g. `https://scion.example.com`.
    #[arg(long, env = "SCION_UPSTREAM")]
    upstream: String,
    /// Address to serve on.
    #[arg(long, env = "SCION_LISTEN", default_value = "0.0.0.0:7430")]
    listen: String,
}

async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let cache = scion_cache::Cache::new(&cli.upstream)?;
    let listener = TcpListener::bind(&cli.listen).await?;
    eprintln!(
        "scion-cache listening on {}, upstream {}",
        listener.local_addr()?,
        cli.upstream
    );
    scion_cache::serve(listener, cache).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("scion-cache: {e}");
            ExitCode::FAILURE
        }
    }
}
