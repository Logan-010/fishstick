mod util;

use crate::{config::Config, tools};
use rig::{Agent, AgentBuilder};
use std::env;

const PREAMBLE: &str = include_str!("prompt.txt");

pub async fn build(config: Config) -> color_eyre::Result<Agent> {
    let model = util::connect_at(
        &config.provider,
        config.credentials.as_deref(),
        config.base_url.as_deref(),
    )
    .await?;

    let m2 = model.clone();
    let (search, request, b64, save, image, pdf, datetime) =
        tools::build(env::var("BRAVE_API_KEY").ok(), m2)?;

    Ok(AgentBuilder::new(model)
        .name("Fishsticks")
        .description("A skilled and reliable research agent")
        .preamble(PREAMBLE)
        .tool(search)
        .tool(request)
        .tool(b64)
        .tool(save)
        .tool(image)
        .tool(pdf)
        .tool(datetime)
        .build())
}
