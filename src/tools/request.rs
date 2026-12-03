use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    Method,
    header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};
use rig::tool::{Tool, ToolContext};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, io::Write, path::PathBuf, time::Duration};

#[derive(Clone)]
pub struct RequestTool {
    client: reqwest::Client,
}

const USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64; rv:161.0) Gecko/20100101 Firefox/161.0";

impl RequestTool {
    pub fn new() -> color_eyre::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .user_agent(USER_AGENT)
            .build()?;

        Ok(Self { client })
    }
}

#[derive(Debug)]
pub struct RequestError(String);

impl std::fmt::Display for RequestError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for RequestError {}

impl From<String> for RequestError {
    fn from(from: String) -> Self {
        Self(from)
    }
}

#[derive(Debug, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub enum Body {
    Text(String),
    Bytes(String),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RequestArgs {
    pub method: String,
    pub url: String,
    #[serde(default)]
    pub headers: HashMap<String, String>,
    pub body: Option<Body>,
}

#[derive(Debug, Serialize)]
pub struct RequestOutput {
    pub status: u16,
    pub headers: HashMap<String, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<Body>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<PathBuf>,
    pub text_truncated: bool,
}

impl Tool for RequestTool {
    const NAME: &'static str = "web_request";
    type Args = RequestArgs;
    type Output = RequestOutput;
    type Error = RequestError;

    fn description(&self) -> String {
        "Perform raw HTTP(S) requests. Returns status, selected headers, and up to 4000 bytes of text with text_truncated indicating omissions. Binary responses are saved locally and returned as path, not Base64; use that path directly with pdf_view or image. HTTP error responses are included.".to_owned()
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "method": {
                    "type": "string",
                    "description": "The HTTP request method (case-insensitive): OPTIONS, GET, POST, PUT, DELETE, HEAD, TRACE, CONNECT, PATCH, or QUERY"
                },
                "url": {
                    "type": "string",
                    "description": "An absolute HTTP or HTTPS URL"
                },
                "headers": {
                    "type": "object",
                    "description": "Optional HTTP request headers",
                    "additionalProperties": { "type": "string" }
                },
                "body": {
                    "description": "Optional request body: Text contains a string; Bytes contains standard Base64-encoded binary data",
                    "oneOf": [
                        { "type": "null" },
                        {
                            "type": "object",
                            "properties": { "Text": { "type": "string" } },
                            "required": ["Text"],
                            "additionalProperties": false
                        },
                        {
                            "type": "object",
                            "properties": { "Bytes": { "type": "string" } },
                            "required": ["Bytes"],
                            "additionalProperties": false
                        }
                    ]
                }
            },
            "required": ["method", "url"],
            "additionalProperties": false
        })
    }

    #[tracing::instrument(name = "tool", skip_all, fields(tool = Self::NAME, url = %args.url, method = %args.method), err)]
    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        tracing::info!("Tool started");
        let method = match args.method.to_uppercase().as_str() {
            "OPTIONS" => Method::OPTIONS,
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "DELETE" => Method::DELETE,
            "HEAD" => Method::HEAD,
            "TRACE" => Method::TRACE,
            "CONNECT" => Method::CONNECT,
            "PATCH" => Method::PATCH,
            "QUERY" => Method::QUERY,
            _ => return Err(RequestError(String::from("Invalid request method"))),
        };

        let url =
            reqwest::Url::parse(&args.url).map_err(|e| format!("Invalid request URL: {e}"))?;
        if !matches!(url.scheme(), "http" | "https") {
            return Err("Request URL must use HTTP or HTTPS".to_owned().into());
        }

        let mut hm = HeaderMap::new();

        for (k, v) in args.headers.into_iter() {
            hm.insert(
                HeaderName::from_bytes(k.as_bytes())
                    .map_err(|e| format!("Invalid request header name {k:?}: {e}"))?,
                HeaderValue::from_str(&v)
                    .map_err(|e| format!("Invalid value for request header {k:?}: {e}"))?,
            );
        }

        let mut req = self.client.request(method, url).headers(hm);
        if let Some(body) = args.body {
            req = req.body(match body {
                Body::Text(s) => reqwest::Body::from(s),
                Body::Bytes(b64) => reqwest::Body::from(
                    STANDARD
                        .decode(b64)
                        .map_err(|e| format!("Invalid Base64 request body: {e}"))?,
                ),
            });
        }

        let res = req.send().await.map_err(|e| e.to_string())?;

        let content_type = res
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();

        let mime = content_type.split(';').next().unwrap_or("").trim();

        let is_text = mime.starts_with("text/")
            || mime == "application/json"
            || mime == "application/xml"
            || mime == "application/javascript"
            || mime.ends_with("+json")
            || mime.ends_with("+xml");

        let status = res.status().as_u16();
        let headers = res
            .headers()
            .iter()
            .filter(|(k, _)| {
                matches!(
                    k.as_str(),
                    "content-type" | "content-length" | "location" | "last-modified"
                )
            })
            .filter_map(|(k, v)| {
                v.to_str()
                    .ok()
                    .map(|v| (k.as_str().to_owned(), v.to_owned()))
            })
            .collect();
        let mut text_truncated = false;
        let (body, path) = if is_text {
            let mut text = res.text().await.map_err(|e| e.to_string())?;
            if mime == "text/html" {
                let document = scraper::Html::parse_document(&text);
                text = document
                    .tree
                    .root()
                    .descendants()
                    .filter(|node| {
                        !node.ancestors().any(|ancestor| {
                            scraper::ElementRef::wrap(ancestor).is_some_and(|element| {
                                matches!(
                                    element.value().name(),
                                    "script" | "style" | "noscript" | "template" | "head" | "svg"
                                )
                            })
                        })
                    })
                    .filter_map(|node| node.value().as_text())
                    .flat_map(|text| text.split_whitespace())
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            if text.len() > 4000 {
                let mut end = 4000;
                while !text.is_char_boundary(end) {
                    end -= 1;
                }
                text.truncate(end);
                text_truncated = true;
            }
            (Some(Body::Text(text)), None)
        } else {
            let bytes = res.bytes().await.map_err(|e| e.to_string())?;
            let mut file = tempfile::Builder::new()
                .prefix("fishstick-")
                .tempfile()
                .map_err(|e| e.to_string())?;
            file.write_all(&bytes).map_err(|e| e.to_string())?;
            let (_, path) = file.keep().map_err(|e| e.to_string())?;
            (None, Some(path))
        };

        tracing::info!(
            status,
            text_truncated,
            saved_to_file = path.is_some(),
            "Tool completed"
        );
        Ok(RequestOutput {
            status,
            headers,
            body,
            path,
            text_truncated,
        })
    }
}
