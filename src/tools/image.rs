use rig::{
    DynModel,
    completion::{CompletionRequest, Message},
    message::{ImageMediaType, UserContent},
    operation::Completion,
    tool::{Tool, ToolContext},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::io::Cursor;
use tokio::fs;

#[derive(Clone)]
pub struct ImageTool {
    model: DynModel<Completion>,
}

impl ImageTool {
    pub fn new(model: DynModel<Completion>) -> Self {
        Self { model }
    }
}

#[derive(Debug)]
pub struct ImageError(String);

impl std::fmt::Display for ImageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for ImageError {}

impl From<String> for ImageError {
    fn from(from: String) -> Self {
        Self(from)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ImageArgs {
    pub prompt: String,
    pub image: String,
}

impl Tool for ImageTool {
    const NAME: &'static str = "image";
    type Args = ImageArgs;
    type Output = String;
    type Error = ImageError;

    fn description(&self) -> String {
        "Analyze a local PNG, JPEG, WebP, GIF, BMP, TIFF, ICO, or PNM image with the provided prompt using the configured model. Images are detected by content, not filename, and converted to PNG; for animated or multi-page files only the first frame/page is analyzed. Returns the model's analysis. Requires a model that supports image viewing.".to_owned()
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "prompt": {
                    "type": "string",
                    "description": "The instructions or question to analyze the image with"
                },
                "image": {
                    "type": "string",
                    "description": "The local path of the image to analyze"
                }
            },
            "required": ["prompt", "image"],
            "additionalProperties": false
        })
    }

    #[tracing::instrument(name = "tool", skip_all, fields(tool = Self::NAME, image = %args.image), err)]
    async fn call(
        &self,
        _context: &mut ToolContext,
        args: Self::Args,
    ) -> Result<Self::Output, Self::Error> {
        tracing::info!("Tool started");
        if !self.model.spec().is_some_and(|spec| spec.input.image) {
            return Err("The configured model does not support image viewing or its image support is unknown".to_owned().into());
        }

        let bytes = fs::read(&args.image)
            .await
            .map_err(|e| format!("Failed to read image {:?}: {e}", args.image))?;
        let bytes = tokio::task::spawn_blocking(move || normalize_image(&bytes))
            .await
            .map_err(|e| format!("Image processing task failed: {e}"))??;
        let request = CompletionRequest::new(Message::from(vec![
            UserContent::text(args.prompt),
            UserContent::image_raw(bytes, Some(ImageMediaType::PNG), None),
        ]));
        let response = self.model.call(request).await.map_err(|e| e.to_string())?;
        let text = response.text();
        if text.is_empty() {
            return Err("The model returned no image analysis".to_owned().into());
        }

        tracing::info!(output_bytes = text.len(), "Tool completed");
        Ok(text)
    }
}

fn normalize_image(bytes: &[u8]) -> Result<Vec<u8>, ImageError> {
    // Guess from file contents so extensionless temporary files work too.
    // ImageReader applies the image crate's default decoder allocation limits.
    let image = image::ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| format!("Failed to detect image format: {e}"))?
        .decode()
        .map_err(|e| format!("Failed to decode image (unsupported format or invalid data): {e}"))?;
    let mut png = Cursor::new(Vec::new());
    image
        .write_to(&mut png, image::ImageFormat::Png)
        .map_err(|e| format!("Failed to encode image as PNG: {e}"))?;
    Ok(png.into_inner())
}
