use rig::{
    DynModel,
    catalog::Catalog,
    operation::Completion,
    providers::{ollama::OllamaConfig, registry::ConnectOptions},
};

pub async fn connect_at(
    provider: &str,
    credentials: Option<&str>,
    base_url: Option<&str>,
) -> color_eyre::Result<DynModel<Completion>> {
    if let Some(model) = native_ollama_model(provider) {
        let mut config = OllamaConfig::from_env()?;
        if let Some(credentials) = credentials {
            config = config.with_api_key(credentials);
        }
        let base_url = base_url.unwrap_or(&config.base_url).trim_end_matches('/');
        let base_url = base_url.strip_suffix("/v1").unwrap_or(base_url).to_owned();
        config = config.with_base_url(base_url);
        return Ok(config.client().native_completion(model).into());
    }

    let mut options = ConnectOptions::new();
    if let Some(credentials) = credentials {
        options = options.api_key(credentials);
    }
    if let Some(base_url) = base_url {
        let base_url = base_url.trim_end_matches('/');
        let url = if provider.starts_with("ollama/")
            && !provider.starts_with("ollama/anthropic:")
            && !base_url.ends_with("/v1")
        {
            format!("{base_url}/v1")
        } else {
            base_url.to_owned()
        };
        options = options.base_url(url);
    }
    Ok(Catalog::builtin().connect_with(provider, options)?)
}

pub fn native_ollama_model(provider: &str) -> Option<&str> {
    provider
        .strip_prefix("ollama/")
        .filter(|model| !model.starts_with("openai:") && !model.starts_with("anthropic:"))
}
