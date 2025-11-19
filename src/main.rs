mod cli;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()>{
    let args = cli::parse();
    match args.command {
        cli::Commands::DebugTx { tx, chain, project_src } => {
            println!("Tx: {tx}");
            println!("Chain: {chain}");
            println!("Project src: {project_src}");
        }
    }

    Ok(())
}
