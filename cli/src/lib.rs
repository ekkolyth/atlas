use clap::{Parser, Subcommand};

mod atomic;
mod config;
mod design;
mod ecosystem;
mod global;
pub mod home;
mod install;
mod release;
mod releases;
mod swap;
mod sync;
mod theme;
mod upgrade;

#[cfg(test)]
#[path = "../tests/support/server.rs"]
mod test_server;

#[derive(Parser)]
#[command(name = "atlas", version, about = "Atlas CLI", styles = theme::HELP)]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install skills, sub-agents, and commands into your home directory
    Install(install::AgentsArgs),
    /// Install or update repo agent config (rules, local layer, atlas) in the current directory
    Sync(sync::AtlasArgs),
    /// Replace this binary with the latest CLI release
    Upgrade,
    /// Search the design catalog or check a page's copy
    Design(design::DesignArgs),
}

pub fn run_cli() {
    let cli = Cli::parse();
    let releases = releases::Releases::new();
    let result = match cli.command {
        Commands::Install(args) => install::run(&args, &releases),
        Commands::Sync(args) => sync::run(&args, &releases),
        Commands::Upgrade => upgrade::run(&releases),
        Commands::Design(args) => design::run(&args),
    };
    if let Err(error) = result {
        eprintln!("{} {error}", theme::error().apply_to("atlas:"));
        std::process::exit(1);
    }
}
