use clap::{Parser, Subcommand};

mod atomic;
mod config;
mod global;
pub mod home;
mod init;
mod install;
mod release;
mod releases;
mod swap;
mod upgrade;

#[cfg(test)]
#[path = "../tests/support/server.rs"]
mod test_server;

#[derive(Parser)]
#[command(name = "atlas", version, about = "Atlas CLI")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install skills, sub-agents, and commands into your home directory
    Install(install::AgentsArgs),
    /// Install repo agent config (rules, local layer, atlas) into the current directory
    Init(init::AtlasArgs),
    /// Replace this binary with the latest CLI release
    Upgrade,
}

pub fn run_cli() {
    let cli = Cli::parse();
    let releases = releases::Releases::new();
    let result = match cli.command {
        Commands::Install(args) => install::run(&args, &releases),
        Commands::Init(args) => init::run(&args, &releases),
        Commands::Upgrade => upgrade::run(&releases),
    };
    if let Err(error) = result {
        eprintln!("atlas: {error}");
        std::process::exit(1);
    }
}
