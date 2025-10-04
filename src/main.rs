mod cli;
mod config;
mod display;
mod info;
mod logo;
mod error;

use anyhow::Result;
use cli::Args;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    let config = config::Config::load(args.config_path.as_deref())?;
    let merged_config = config.merge_with_args(&args);
    
    if args.genconf {
        config::Config::generate_default()?;
        println!("Configuration file generated successfully.");
        return Ok(());
    }

    let info_data = info::gather_system_info(&merged_config).await?;
    display::render(&info_data, &merged_config)?;

    Ok(())
}