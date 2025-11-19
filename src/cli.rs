use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "evm-debugger")]
#[command(version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands
}

#[derive(Subcommand)]
pub enum Commands {
    DebugTx {
        tx: String,
        #[arg(long)]
        chain: String,
        #[arg(long = "project-src")]
        project_src: String
    }
}

pub fn parse() -> Cli {
    Cli::parse()
}
