use serde::{Deserialize, Serialize};
use std::{
    env::home_dir,
    path::{Path, PathBuf},
};
use tokio::{fs, io};

#[derive(Serialize, Deserialize)]
pub struct Config {
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub credentials: Option<String>,
    pub db: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        let db_dir = home_dir()
            .expect("Expected home dir")
            .join(".fishstick")
            .join("data.db");

        Self {
            provider: String::from("change me!"),
            temperature: None,
            base_url: None,
            credentials: None,
            db: db_dir,
        }
    }
}

impl Config {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn load(p: &Path) -> io::Result<Self> {
        let c = fs::read(p).await?;

        toml::from_slice(&c).map_err(io::Error::other)
    }

    pub async fn save(&self, to: &Path) -> io::Result<()> {
        let c = toml::to_string_pretty(self).map_err(io::Error::other)?;

        fs::write(to, c).await?;

        Ok(())
    }
}
