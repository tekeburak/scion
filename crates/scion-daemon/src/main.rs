//! `scion-daemon` binary: serve `ObjectService` on `--socket`, forwarding
//! to the one cache at `--cache`; or, with `seed`, warm a running daemon
//! with every object of one revision.

#![forbid(unsafe_code)]

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "scion-daemon", version = scion_types::version(), about = "Scion per-node object cache", subcommand_negates_reqs = true)]
struct Cli {
    /// The regional cache this daemon forwards to, e.g. `http://cache:7430`.
    #[arg(long, env = "SCION_CACHE", required = true)]
    cache: Option<String>,
    /// Unix socket the daemon serves on and `seed` fills; clients use
    /// `scn clone --objects unix:<path>`.
    #[arg(
        long,
        env = "SCION_SOCKET",
        default_value = "/run/scion/daemon.sock",
        global = true
    )]
    socket: PathBuf,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Fetch every tree and blob of `repo` at `rev` into the daemon on
    /// `--socket`, through its cache, before the node's first clone.
    Seed {
        /// Repository name on the server.
        repo: String,
        /// A changeset id, or a server ref such as `main`.
        rev: String,
        /// The server that resolves `rev` and decides access; the token is
        /// `SCN_TOKEN` or the one `scn login` saved for it.
        #[arg(long, env = "SCION_SERVER")]
        server: String,
    },
}

async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let objects = format!("unix:{}", cli.socket.display());
    match (cli.command, cli.cache) {
        (Some(Command::Seed { repo, rev, server }), _) => {
            let mut remote = scion_client::Remote::connect_planes(&server, Some(&objects)).await?;
            let (changeset, n) = scion_daemon::seed(&mut remote, &repo, &rev).await?;
            println!("seeded {n} objects of {repo} at {changeset}");
        }
        (None, Some(cache)) => {
            let daemon = scion_daemon::new(&cache)?;
            let listener = scion_daemon::bind(&cli.socket)?;
            eprintln!("scion-daemon listening on {objects}, cache {cache}");
            scion_daemon::serve(listener, daemon).await?;
        }
        (None, None) => unreachable!("clap requires --cache without a subcommand"),
    }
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
