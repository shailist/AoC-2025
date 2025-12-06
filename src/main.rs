mod shailist;

use clap::Parser;
use clap_stdin::FileOrStdin;
use clap_verbosity_flag::{InfoLevel, Verbosity};
use log::error;

#[derive(Parser)]
struct Cli {
    #[arg(short, long)]
    day: u32,

    #[arg(short, long, default_value = "-")]
    input: FileOrStdin,

    #[command(flatten)]
    verbose: Verbosity<InfoLevel>,
}

fn run() -> Result<(), String> {
    let args = Cli::parse();

    env_logger::Builder::new()
        .filter_level(args.verbose.log_level_filter())
        .init();

    let mut input_reader = args.input.into_reader()
        .map_err(|err| format!("failed to open input: {}", err))?;

    match args.day {
        1 => shailist::aoc2025::day1::run(&mut input_reader),
        _ => Err(format!("Day {} is not implemented yet.", args.day)),
    }
}

fn main() {
    let _ = run().inspect_err(|err| error!("Error: {}", err));
}
