//! The `ferrobreach` command.

use clap::Parser;
use ferrobreach_core::SAFETY_RULE;

#[derive(Parser)]
#[command(
    name = "ferrobreach",
    version,
    about = "Finds weaknesses in your own apps and shows how to fix them.",
    after_help = SAFETY_RULE
)]
struct Cli {}

fn main() {
    Cli::parse();
    println!("This is only the base code. There are no scans yet.");
    println!("{SAFETY_RULE}");
}
