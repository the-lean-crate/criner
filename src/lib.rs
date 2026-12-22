mod args;
pub mod error;
pub use args::*;

pub fn run_blocking(args: Args) -> criner::error::Result<()> {
    match args.sub {
        SubCommands::Mine {
            db_path,
            output,
            db_dump,
            db_dump_url,
            limit,
            contact,
        } => criner::waste_db::run(criner::waste_db::Options {
            db_path,
            output,
            db_dump,
            db_dump_url,
            limit,
            contact,
        }),
    }
}
