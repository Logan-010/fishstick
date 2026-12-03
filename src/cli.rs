use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = env!("CARGO_PKG_NAME"))]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(about = env!("CARGO_PKG_DESCRIPTION"))]
#[command(author = env!("CARGO_PKG_AUTHORS"))]
pub struct Cli {
    /// Set log level
    #[arg(long, short = 'L', env = "RUST_LOG", default_value_t = String::from(concat!(env!("CARGO_PKG_NAME"), "=info,warn")))]
    pub logging: String,

    /// Log file path
    #[arg(long, env = "FISHSTICK_LOG_PATH")]
    pub log_path: Option<PathBuf>,

    /// Config path
    #[arg(long, short = 'C', env = "FISHSTICK_CONFIG_PATH")]
    pub config_path: Option<PathBuf>,

    /// Output directory for generated Markdown reports
    #[arg(long, short, env = "FISHSTICK_REPORTS_PATH", default_value = "out")]
    pub out: PathBuf,

    /// Session token
    #[arg(long, short)]
    pub session: Option<String>,

    #[clap(subcommand)]
    pub mode: Option<Mode>,
}

#[non_exhaustive]
#[derive(Subcommand)]
pub enum Mode {
    Prompt {
        /// Input prompt
        input: String,
    },
}
