mod agent;
mod cli;
mod config;
mod tools;

use std::env::home_dir;

use clap::Parser;
use cli::Cli;
use color_eyre::eyre::{ContextCompat, bail};
use config::Config;
use tokio::fs;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    dotenv::dotenv().ok();

    if let Err(e) = tracing_subscriber::registry()
        .with(EnvFilter::new(&cli.logging))
        .with(tracing_subscriber::fmt::layer())
        .try_init()
    {
        eprintln!("Failed to initialize logger: {e:?}");
    }

    let config_path = match cli.config_path {
        Some(p) => p,
        None => home_dir()
            .context("Expected home directory")?
            .join(".fishstick")
            .join("config.toml"),
    };

    if let Some(p) = config_path.parent()
        && !fs::try_exists(p).await?
    {
        fs::create_dir_all(p).await?;
    }

    let config = if fs::try_exists(&config_path).await? {
        Config::load(&config_path).await?
    } else {
        Config::new().save(&config_path).await?;
        println!(
            "Config created at \"{}\", please configure it then start fishstick again.",
            config_path.display()
        );
        return Ok(());
    };

    if config.provider.is_empty() {
        bail!("Config provider not configured!")
    }

    let agent = agent::build(config).await?;

    Ok(())
}
