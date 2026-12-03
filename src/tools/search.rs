use rig::tool::{Tool, ToolContext};
use serde::Deserialize;
use serde_json::{Value, json};
use std::time::Duration;

#[derive(Clone)]
pub struct SearchTool {
    client: reqwest::Client,
    api_key: Option<String>,
}

impl SearchTool {
    pub fn new(api_key: Option<String>) -> color_eyre::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .build()?;

        Ok(Self { client, api_key })
    }
}

#[derive(Debug)]
pub struct SearchError(String);

impl std::fmt::Display for SearchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for SearchError {}

impl From<String> for SearchError {
    fn from(from: String) -> Self {
        Self(from)
    }
}

#[derive(Deserialize)]
pub struct SearchArgs {
    pub query: String,
}

impl Tool for SearchTool {
    const NAME: &'static str = "web_search";
    type Args = SearchArgs;
    type Output = Value;
    type Error = SearchError;

    fn description(&self) -> String {
        "Search the live web for recent information. Returns source titles, URLs, and snippets."
            .to_owned()
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "query": {
                    "type": "string",
                    "description": "The search engine query"
                }
            },
            "required": ["query"],
            "additionalProperties": false
        })
    }

    #[tracing::instrument(name = "tool", skip_all, fields(tool = Self::NAME, query = %args.query), err)]
    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        tracing::info!("Tool started");

        let key = match self
            .api_key
            .as_deref()
            .map(str::trim)
            .filter(|k| !k.is_empty())
        {
            Some(k) => k,
            None => {
                return Err(SearchError(String::from(
                    "Missing Brave Search API key. Set BRAVE_API_KEY in the environment or .env file.",
                )));
            }
        };

        let data: Value = self
            .client
            .get("https://api.search.brave.com/res/v1/web/search")
            .header("X-Subscription-Token", key)
            .query(&[("q", args.query.as_str()), ("count", "5")])
            .send()
            .await
            .map_err(|e| e.to_string())?
            .error_for_status()
            .map_err(|e| e.to_string())?
            .json()
            .await
            .map_err(|e| e.to_string())?;

        let results: Vec<Value> = data["web"]["results"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|item| {
                json!({
                    "title": item["title"],
                    "url": item["url"],
                    "snippet": item["description"],
                })
            })
            .collect();

        tracing::info!(results = results.len(), "Tool completed");
        Ok(json!({ "results": results }))
    }
}
