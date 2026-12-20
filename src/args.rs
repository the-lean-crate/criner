#[derive(Debug, clap::Parser)]
#[clap(about = "Interact with crates.io from the command-line")]
pub struct Args {
    #[clap(subcommand)]
    pub sub: Option<SubCommands>,
}

#[derive(Debug, Default, clap::Parser)]
pub enum SubCommands {
    /// Does nothing at the moment, as it is being rebuilt
    #[default]
    Mine,
}
