mod agent;
mod cli;
mod config;
mod tools;
mod ui;

use clap::Parser;
use cli::{Cli, Mode};
use color_eyre::eyre::{ContextCompat, bail};
use config::Config;
use rig::{
    agent::MultiTurnStreamItem,
    streaming::{Item, StreamEvent},
};
use std::{env::home_dir, fs::OpenOptions};
use tokio::{
    fs,
    io::{self, AsyncWriteExt},
};
use tokio_stream::StreamExt;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};
use uuid::Uuid;

#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let cli = Cli::parse();

    dotenv::dotenv().ok();

    let log_path = match cli.log_path {
        Some(path) => path,
        None => home_dir()
            .context("Expected home directory")?
            .join(".fishstick/log.txt"),
    };
    if let Some(parent) = log_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent).await?;
    }
    let log = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)?;

    tracing_subscriber::registry()
        .with(EnvFilter::new(&cli.logging))
        .with(
            tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(log),
        )
        .try_init()?;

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

    fs::create_dir_all(&cli.out).await?;

    let db = config.db.clone();
    let agent = agent::build(config, cli.out).await?;

    let session = cli.session.unwrap_or_else(|| Uuid::now_v7().to_string());

    match cli.mode {
        Some(Mode::Prompt { input }) => {
            let mut s = agent.prompt(input).conversation(session).stream();
            let mut stdout = io::stdout();

            while let Some(n) = s.next().await {
                match n {
                    Ok(MultiTurnStreamItem::StreamAssistantItem(Item::Event(
                        StreamEvent::Text { text, .. },
                    ))) => {
                        stdout.write_all(text.as_bytes()).await?;
                    }
                    Ok(_) => {}
                    Err(e) => eprintln!("Agent error: {e:?}"),
                }
            }

            stdout.write_u8(b'\n').await?;
            stdout.flush().await?;
        }
        None => {
            ui::run(session, agent, db).await?;
        }
    }

    Ok(())
}
