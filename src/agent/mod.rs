mod context;
mod report;
mod util;

use crate::{config::Config, tools};
use rig::{Agent, AgentBuilder, sqlite::SqliteSessionStore};
use std::{env, path::PathBuf};
use tokio_rusqlite::Connection;

const PREAMBLE: &str = include_str!("prompt.txt");

pub async fn build(config: Config, out: PathBuf) -> color_eyre::Result<Agent> {
    color_eyre::eyre::ensure!(
        config.context_window >= 32_768,
        "context_window must be at least 32768 tokens"
    );
    let native_ollama = util::native_ollama_model(&config.provider).is_some();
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

    let builder = AgentBuilder::new(model)
        .name("Fishsticks")
        .description("A skilled and reliable research agent")
        .preamble(PREAMBLE)
        .memory(db)
        .temperature(config.temperature.unwrap_or(0.3) as f64)
        .max_tokens(2048)
        .add_hook(context::ContextHook::new(
            config.context_window,
            PREAMBLE.len(),
        ))
        .add_hook(report::ReportHook)
        .tool(search)
        .tool(request)
        .tool(b64)
        .tool(save)
        .tool(image)
        .tool(pdf)
        .tool(datetime)
        .tool(report)
        .default_max_turns(usize::MAX);

    let builder = if native_ollama {
        builder.additional_params(serde_json::json!({ "num_ctx": config.context_window }))
    } else {
        builder
    };

    Ok(builder.build())
}

#[cfg(test)]
mod tests {
    use super::PREAMBLE;

    #[test]
    fn system_prompt_stays_within_size_budget() {
        // Keep tool documentation in tool schemas, not duplicated in the prompt.
        // This byte budget is not a token limit; tools and history also need context.
        const MAX_PROMPT_BYTES: usize = 4096;
        assert!(
            PREAMBLE.len() <= MAX_PROMPT_BYTES,
            "System prompt is {} bytes; keep it within {MAX_PROMPT_BYTES} bytes",
            PREAMBLE.len(),
        );
    }
}
