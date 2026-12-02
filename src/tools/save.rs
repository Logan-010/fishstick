use base64::{Engine, engine::general_purpose::STANDARD};
use std::{io::Write, path::PathBuf};

#[rig::rig_tool(
    name = "save",
    description = "Decode a standard padded Base64 string into binary data and save it to a unique temporary file. Returns the saved file's path. The file remains available after the tool returns.",
    params(data = "The standard padded Base64-encoded data to save")
)]
pub fn save_tool(data: String) -> Result<PathBuf, std::io::Error> {
    let bytes = STANDARD
        .decode(data)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidInput, error))?;
    let mut file = tempfile::Builder::new().prefix("fishstick-").tempfile()?;
    file.write_all(&bytes)?;
    let (_, path) = file.keep().map_err(|error| error.error)?;
    Ok(path)
}

impl SaveTool {
    pub fn new() -> Self {
        Self
    }
}
