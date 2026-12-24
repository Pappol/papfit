use std::{net::SocketAddr, path::PathBuf, time::Duration};

use anyhow::{Context, Result, ensure};
use clap::{Args, Parser, Subcommand};
use papfit::{
    AppState, Example,
    backup::{self, Kind},
    db, push, reminders,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    signal::unix::{SignalKind, signal},
};
use tracing_subscriber::EnvFilter;

/// Self-hosted diet, weight and exercise tracker.
#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    #[command(flatten)]
    config: Config,
}

#[derive(Args)]
struct Config {
    /// Folder that holds the database and its backups.
    #[arg(long, env = "PAPFIT_DATA_DIR", default_value = "data", global = true)]
    data_dir: PathBuf,
    /// Address to listen on. Papfit has no login, so do not expose it beyond this computer.
    #[arg(
        long,
        env = "PAPFIT_LISTEN",
        default_value = "127.0.0.1:8080",
        global = true
    )]
    listen: SocketAddr,
}

impl Config {
    fn database(&self) -> PathBuf {
        self.data_dir.join("papfit.db")
    }

    fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
}

#[derive(Subcommand)]
enum Command {
    /// Run the server.
    Serve,
    /// Back up the database. Safe while the server is running.
    Backup,
    /// Replace the database with a backup. Stop the server first.
    Restore { backup: PathBuf },
    /// Exit successfully if the server is healthy.
    Healthcheck,
}

#[tokio::main]
async fn main() -> Result<()> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    // Standard output is for results, such as the path of a backup, which scripts read.
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .init();

    let Cli { command, config } = Cli::parse();
    match command {
        Command::Serve => serve(config).await,
        Command::Backup => {
            let database = config.database();
            ensure!(database.is_file(), "{} does not exist", database.display());
            let pool = db::open(&database).await?;
            let backup = backup::create(&pool, &config.backup_dir(), Kind::Manual).await?;
            pool.close().await;
            println!("{}", backup.path.display());
            Ok(())
        }
        Command::Restore { backup } => {
            if let Some(previous) = backup::restore(&backup, &config.database()).await? {
                println!("The previous database is at {}", previous.display());
            }
            println!("Restored {}", backup.display());
            Ok(())
        }
        Command::Healthcheck => healthcheck(config.listen.port()).await,
    }
}

async fn serve(config: Config) -> Result<()> {
    std::fs::create_dir_all(&config.data_dir)
        .with_context(|| format!("cannot create {}", config.data_dir.display()))?;
    let backup_dir = config.backup_dir();
    backup::restore_missing(&config.database(), &backup_dir).await?;
    let pool = db::open(&config.database()).await?;
    db::migrate(&pool, &db::MIGRATOR, &backup_dir).await?;
    push::ensure_key(&pool).await?;

    tokio::spawn(reminders::run(pool.clone()));
    tokio::spawn(backup::run_daily(pool.clone(), backup_dir.clone()));

    let listener = TcpListener::bind(config.listen)
        .await
        .with_context(|| format!("cannot listen on {}", config.listen))?;
    tracing::info!(
        version = env!("CARGO_PKG_VERSION"),
        "listening on http://{}",
        config.listen
    );
    let app = papfit::app(AppState {
        pool: pool.clone(),
        backup_dir,
        example: Example::default(),
    });
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await?;
    pool.close().await;
    Ok(())
}

async fn shutdown() {
    let mut terminate = signal(SignalKind::terminate()).expect("cannot listen for SIGTERM");
    tokio::select! {
        _ = terminate.recv() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
    tracing::info!("shutting down");
}

/// Asks the local server for its health. The container image has no curl to do this.
async fn healthcheck(port: u16) -> Result<()> {
    let response = tokio::time::timeout(Duration::from_secs(5), async {
        let mut stream = TcpStream::connect(("127.0.0.1", port)).await?;
        stream
            .write_all(b"GET /api/v1/health HTTP/1.0\r\nHost: localhost\r\n\r\n")
            .await?;
        let mut response = String::new();
        stream.read_to_string(&mut response).await?;
        anyhow::Ok(response)
    })
    .await
    .context("the server did not answer in time")??;
    let status = response.split_whitespace().nth(1);
    ensure!(status == Some("200"), "the server is unhealthy: {response}");
    Ok(())
}
