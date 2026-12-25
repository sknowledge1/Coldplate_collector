#![cfg_attr(windows, windows_subsystem = "windows")]

use clap::Parser;

#[cfg(windows)]
#[path = "Windows/console.rs"]
mod console;

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[arg(
        long,
        help = "Print a report in the terminal instead of opening a window"
    )]
    cli: bool,
    #[command(flatten)]
    collection: coldplate_collect::Options,
    #[arg(
        long,
        value_name = "CODE",
        help = "Show the texts in this language, such as de. The system's language otherwise"
    )]
    language: Option<String>,
    #[arg(long, value_parser = ["light", "dark"], help = "Open the window in this design")]
    design: Option<String>,
    #[arg(
        long,
        help = "Print the version, and whether tests left settings to put back, as one line of JSON"
    )]
    status: bool,
    #[arg(
        long,
        help = "Save a demo window for inspection",
        requires = "demo",
        conflicts_with = "cli"
    )]
    snapshot: Option<std::path::PathBuf>,
    #[arg(long, requires = "snapshot", value_parser = ["start", "questions", "tests", "check", "report"])]
    page: Option<String>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(windows)]
    console::attach();
    let args = Cli::try_parse();
    if args.as_ref().is_ok_and(|args| args.status) {
        println!("{}", coldplate_collect::status());
        return Ok(());
    }
    let language = args.as_ref().ok().and_then(|args| args.language.as_deref());
    coldplate_collect::set_language(language);
    coldplate_collect::restore_instead();
    let args = args.unwrap_or_else(|error| error.exit());
    if args.cli {
        return coldplate_collect::print_report(args.collection);
    }
    coldplate_collect::window(args.collection, args.snapshot, args.page, args.design)?;
    Ok(())
}
