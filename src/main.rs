use clap::Parser;

fn main() -> criner::error::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();
    criner_cli::run_blocking(criner_cli::Args::parse())
}
