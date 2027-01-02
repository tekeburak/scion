//! `scion-daemon` binary: serve `ObjectService` on `--socket`, forwarding
//! to the one cache at `--cache`.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

#[derive(Parser)]
#[command(name = "scion-daemon", version = scion_types::version(), about = "Scion per-node object cache")]
struct Cli {
    /// The regional cache this daemon forwards to, e.g. `http://cache:7430`.
    #[arg(long, env = "SCION_CACHE")]
    cache: String,
    /// Unix socket to serve on; clients use `scn clone --objects unix:<path>`.
    #[arg(long, env = "SCION_SOCKET", default_value = "/run/scion/daemon.sock")]
    socket: PathBuf,
}

async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let daemon = scion_daemon::new(&cli.cache)?;
    let listener = scion_daemon::bind(&cli.socket)?;
    eprintln!(
        "scion-daemon listening on unix:{}, cache {}",
        cli.socket.display(),
        cli.cache
    );
    scion_daemon::serve(listener, daemon).await?;
    Ok(())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run(Cli::parse()).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("scion-daemon: {e}");
            ExitCode::FAILURE
        }
    }
}
