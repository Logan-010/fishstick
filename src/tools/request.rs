use base64::{Engine, engine::general_purpose::STANDARD};
use reqwest::{
    Method,
    header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue},
};
use rig::tool::{Tool, ToolContext};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{collections::HashMap, time::Duration};

#[derive(Clone)]
pub struct RequestTool {
    client: reqwest::Client,
}

impl RequestTool {
    pub fn new() -> color_eyre::Result<Self> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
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
    pub body: Body,
}

impl Tool for RequestTool {
    const NAME: &'static str = "web_request";
    type Args = RequestArgs;
    type Output = RequestOutput;
    type Error = RequestError;

    fn description(&self) -> String {
        "Perform raw HTTP(S) requests. Returns status, headers, and a text or Base64-encoded body, including for HTTP error responses.".to_owned()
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

    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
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
            .filter_map(|(k, v)| {
                v.to_str()
                    .ok()
                    .map(|v| (k.as_str().to_owned(), v.to_owned()))
            })
            .collect();
        let body = if is_text {
            Body::Text(res.text().await.map_err(|e| e.to_string())?)
        } else {
            Body::Bytes(STANDARD.encode(res.bytes().await.map_err(|e| e.to_string())?))
        };

        Ok(RequestOutput {
            status,
            headers,
            body,
        })
    }
}
