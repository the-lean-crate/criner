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

        /// Ingest this db-dump tarball instead of downloading one
        #[clap(long)]
        db_dump: Option<PathBuf>,

        /// Where to download the db-dump
        #[clap(long, default_value = criner::crates_io::DB_DUMP_URL, conflicts_with = "db_dump")]
        db_dump_url: criner::crates_io::Url,

        /// Only look at this many crates, the most downloaded first
        #[clap(long)]
        limit: Option<usize>,

        #[clap(long)]
        time_limit_secs: Option<u64>,

        /// Contact info (like an email) sent in the User-Agent of every crates.io request, see https://crates.io/data-access
        #[clap(long)]
        contact: String,
    },
}
