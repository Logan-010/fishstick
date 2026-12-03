use rig::tool::{Tool, ToolContext, ToolExecutionError};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{fs, io, io::Write, path::PathBuf};

#[derive(Clone)]
pub struct ReportTool {
    out: PathBuf,
}

impl ReportTool {
    pub fn new(out: PathBuf) -> Self {
        Self { out }
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Finding {
    pub text: String,
    pub sources: Vec<usize>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    pub title: String,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub title: String,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReportArgs {
    pub title: String,
    pub summary: Vec<Finding>,
    pub sections: Vec<Section>,
    pub sources: Vec<Source>,
}

#[derive(Debug, Serialize)]
pub struct ReportOutput {
    pub path: PathBuf,
    pub message: String,
}

impl Tool for ReportTool {
    const NAME: &'static str = "report";
    type Args = ReportArgs;
    type Output = ReportOutput;
    type Error = io::Error;

    fn description(&self) -> String {
        "Finalize research as a Markdown report in the CLI-configured output directory. Generates a summary, linked table of contents, and source footnotes. Every summary item and finding must cite one or more sources by their 1-based position in sources. Call only after gathering the user's requirements and completing research; this must be your last tool call, not an interim update. Returns the actual saved path and a message to relay to the user.".to_owned()
    }

    fn parameters(&self) -> Value {
        let finding = json!({
            "type": "object",
            "properties": {
                "text": {
                    "type": "string",
                    "minLength": 1,
                    "description": "One finding or summary point in Markdown. Separate unrelated claims into separate findings; clearly label inferences and uncertainty."
                },
                "sources": {
                    "type": "array",
                    "minItems": 1,
                    "items": { "type": "integer", "minimum": 1 },
                    "description": "1-based positions of the sources supporting this specific finding, from the report's sources array."
                }
            },
            "required": ["text", "sources"],
            "additionalProperties": false
        });

        json!({
            "type": "object",
            "properties": {
                "title": { "type": "string", "minLength": 1 },
                "summary": {
                    "type": "array",
                    "minItems": 1,
                    "items": finding.clone(),
                    "description": "Concise, cited summary points placed at the top of the report."
                },
                "sections": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": { "type": "string", "minLength": 1 },
                            "findings": { "type": "array", "minItems": 1, "items": finding }
                        },
                        "required": ["title", "findings"],
                        "additionalProperties": false
                    }
                },
                "sources": {
                    "type": "array",
                    "minItems": 1,
                    "items": {
                        "type": "object",
                        "properties": {
                            "title": {
                                "type": "string",
                                "minLength": 1,
                                "description": "Accurate source title, including relevant dates, sections or PDF page numbers. For user-provided information, identify the conversation message and what the user supplied."
                            },
                            "url": {
                                "type": ["string", "null"],
                                "description": "Original HTTP(S) source URL. Omit or use null only for information explicitly supplied by the user in the conversation; never invent a URL."
                            }
                        },
                        "required": ["title"],
                        "additionalProperties": false
                    }
                }
            },
            "required": ["title", "summary", "sections", "sources"],
            "additionalProperties": false
        })
    }

    fn map_error(&self, error: Self::Error) -> ToolExecutionError {
        if error.kind() == io::ErrorKind::InvalidInput {
            ToolExecutionError::invalid_args(error.to_string()).with_source(error)
        } else {
            ToolExecutionError::other(format!("Failed to generate report: {error}"))
                .with_source(error)
        }
    }

    #[tracing::instrument(name = "tool", skip_all, fields(tool = Self::NAME, sections = args.sections.len(), sources = args.sources.len()), err)]
    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        tracing::info!("Tool started");
        // Validate before creating any files. Persist only a fully written report.
        let markdown = render(&args)?;
        let out = self.out.clone();
        let path = tokio::task::spawn_blocking(move || -> io::Result<PathBuf> {
            fs::create_dir_all(&out)?;
            let out = fs::canonicalize(out)?;
            let mut file = tempfile::Builder::new()
                .prefix("report-")
                .suffix(".md")
                .tempfile_in(out)?;
            file.write_all(markdown.as_bytes())?;
            file.flush()?;
            let (_, path) = file.keep().map_err(|error| error.error)?;
            Ok(path)
        })
        .await
        .map_err(io::Error::other)??;

        tracing::info!(path = %path.display(), "Tool completed");
        Ok(ReportOutput {
            message: format!("Report was generated at {}", path.display()),
            path,
        })
    }
}

fn invalid(message: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message)
}

fn validate_title(title: &str) -> io::Result<()> {
    if title.trim().is_empty() || title.chars().any(char::is_control) {
        return Err(invalid(
            "Report, section, and source titles must be non-empty single lines",
        ));
    }
    Ok(())
}

fn validate_findings(findings: &[Finding], sources: usize) -> io::Result<()> {
    if findings.is_empty() {
        return Err(invalid(
            "The summary and every section must contain findings",
        ));
    }
    for finding in findings {
        if finding.text.trim().is_empty() {
            return Err(invalid("Findings must not be empty"));
        }
        if finding.sources.is_empty() {
            return Err(invalid(
                "Every finding and summary point must cite at least one source",
            ));
        }
        if finding
            .sources
            .iter()
            .any(|&source| source == 0 || source > sources)
        {
            return Err(invalid(
                "Source references must be valid 1-based positions in sources",
            ));
        }
    }
    Ok(())
}

fn escape_label(text: &str) -> String {
    let mut escaped = String::new();
    for ch in text.trim().chars() {
        if "\\`*_{}[]<>()!#".contains(ch) {
            escaped.push('\\');
        }
        escaped.push(ch);
    }
    escaped
}

fn append_findings(markdown: &mut String, findings: &[Finding]) {
    for finding in findings {
        markdown.push_str("- ");
        markdown.push_str(&finding.text.trim().replace('\n', "\n  "));
        markdown.push(' ');
        for source in &finding.sources {
            markdown.push_str(&format!("[^{source}]"));
        }
        markdown.push_str("\n\n");
    }
}

fn render(args: &ReportArgs) -> io::Result<String> {
    validate_title(&args.title)?;
    if args.sources.is_empty() || args.sections.is_empty() {
        return Err(invalid(
            "A report must contain sources and at least one section",
        ));
    }
    validate_findings(&args.summary, args.sources.len())?;
    for section in &args.sections {
        validate_title(&section.title)?;
        validate_findings(&section.findings, args.sources.len())?;
    }
    for source in &args.sources {
        validate_title(&source.title)?;
        if let Some(url) = &source.url {
            let url = reqwest::Url::parse(url)
                .map_err(|_| invalid("Source URLs must be absolute HTTP(S) URLs"))?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                return Err(invalid("Source URLs must be absolute HTTP(S) URLs"));
            }
        }
    }

    let mut markdown = format!("# {}\n\n## Summary\n\n", escape_label(&args.title));
    append_findings(&mut markdown, &args.summary);
    markdown.push_str("## Table of Contents\n\n- [Summary](#summary)\n");
    for (index, section) in args.sections.iter().enumerate() {
        markdown.push_str(&format!(
            "- [{}](#section-{})\n",
            escape_label(&section.title),
            index + 1
        ));
    }
    markdown.push_str("- [Sources](#sources)\n\n");

    for (index, section) in args.sections.iter().enumerate() {
        markdown.push_str(&format!(
            "<a id=\"section-{}\"></a>\n\n## {}\n\n",
            index + 1,
            escape_label(&section.title)
        ));
        append_findings(&mut markdown, &section.findings);
    }
    markdown.push_str("## Sources\n\n");
    for (index, source) in args.sources.iter().enumerate() {
        let title = escape_label(&source.title);
        let citation = match &source.url {
            Some(url) => {
                let url = reqwest::Url::parse(url).expect("source URL already validated");
                format!(
                    "[{title}](<{}>)",
                    url.as_str().replace('<', "%3C").replace('>', "%3E")
                )
            }
            None => title,
        };
        markdown.push_str(&format!("[^{}]: {citation}\n", index + 1));
    }
    Ok(markdown)
}
