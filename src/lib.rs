mod args;
pub mod error;
pub use args::*;

pub fn run_blocking(args: Args) -> criner::error::Result<()> {
    match args.sub.unwrap_or_default() {
        SubCommands::Mine => {
            eprintln!("criner mine does nothing for now, as it is being rebuilt");
            Ok(())
        }
    }
}
