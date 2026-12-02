mod report;
mod util;

use crate::{config::Config, tools};
use rig::{Agent, AgentBuilder, sqlite::SqliteSessionStore};
use std::{env, path::PathBuf};
use tokio_rusqlite::Connection;

const PREAMBLE: &str = include_str!("prompt.txt");

pub async fn build(config: Config, out: PathBuf) -> color_eyre::Result<Agent> {
    let model = util::connect_at(
        &config.provider,
        config.credentials.as_deref(),
        config.base_url.as_deref(),
    )
    .await?;

    let m2 = model.clone();
    let (search, request, b64, save, image, pdf, datetime, report) =
        tools::build(env::var("BRAVE_API_KEY").ok(), m2, out)?;

    let conn = Connection::open(&config.db).await?;
    let db = SqliteSessionStore::open(conn).await?;

    Ok(AgentBuilder::new(model)
        .name("Fishsticks")
        .description("A skilled and reliable research agent")
        .preamble(PREAMBLE)
        .memory(db)
        .temperature(config.temperature.unwrap_or(0.3) as f64)
        .add_hook(report::ReportHook)
        .tool(search)
        .tool(request)
        .tool(b64)
        .tool(save)
        .tool(image)
        .tool(pdf)
        .tool(datetime)
        .tool(report)
        .build())
}
