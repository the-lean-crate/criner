use std::path::PathBuf;

#[derive(Debug, clap::Parser)]
#[clap(about = "Interact with crates.io from the command-line")]
pub struct Args {
    #[clap(subcommand)]
    pub sub: SubCommands,
}

#[derive(Debug, clap::Parser)]
pub enum SubCommands {
    /// Measure how many bytes of each crate's latest version are waste, into a sqlite file with a row per crate
    Mine {
        /// The database the crates.io db-dump is ingested into and read from
        #[clap(default_value = "criner.db")]
        db_path: PathBuf,

        /// The sqlite file to create or update in place
        #[clap(long, short = 'o', default_value = "waste.sqlite")]
        output: PathBuf,

        /// A crates.io db-dump tarball to ingest first
        #[clap(long)]
        db_dump: Option<PathBuf>,

        /// Only look at this many crates, the most downloaded first
        #[clap(long)]
        limit: Option<usize>,

        /// Contact info (like an email) sent in the User-Agent of every crates.io request, see https://crates.io/data-access
        #[clap(long)]
        contact: String,
    },
}
