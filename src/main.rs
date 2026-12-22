use clap::Parser;
use tracing_subscriber::{EnvFilter, filter::LevelFilter};

fn main() -> criner::error::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::builder()
                .with_default_directive(LevelFilter::INFO.into())
                .from_env_lossy(),
        )
        .init();
    criner_cli::run_blocking(criner_cli::Args::parse())
}
