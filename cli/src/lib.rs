use clap::{Parser, Subcommand};

mod atomic;
mod config;
mod gh;
mod global;
pub mod home;
mod init;
mod install;
mod release;
mod swap;
mod theme;
mod upgrade;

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
    /// Install repo agent config (rules, local layer, atlas) into the current directory
    Init(init::AtlasArgs),
    /// Replace this binary with the latest CLI release
    Upgrade,
}

pub fn run_cli() {
    let cli = Cli::parse();
    let gh = gh::Gh::new();
    let result = match cli.command {
        Commands::Install(args) => install::run(&args, &gh),
        Commands::Init(args) => init::run(&args, &gh),
        Commands::Upgrade => upgrade::run(&gh),
    };
    if let Err(error) = result {
        eprintln!("{} {error}", theme::error().apply_to("atlas:"));
        std::process::exit(1);
    }
}
