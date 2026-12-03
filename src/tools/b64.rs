use base64::{Engine, engine::general_purpose::STANDARD};
use rig::schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
#[schemars(crate = "rig::schemars")]
#[serde(rename_all = "lowercase")]
pub enum Operation {
    Encode,
    Decode,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema, PartialEq, Eq)]
#[schemars(crate = "rig::schemars")]
#[serde(untagged)]
pub enum Blob {
    Text(String),
    Bytes(Vec<u8>),
}

#[rig::rig_tool(
    name = "base64",
    description = "Encode or decode data using standard padded Base64. Encoding accepts UTF-8 text or a byte array and returns a Base64 string. Decoding accepts a Base64 string or its ASCII bytes and returns a lossless byte array, including for non-UTF-8 data.",
    params(
        operation = "The operation: encode or decode",
        data = "Data to process: a string or an array of bytes (integers from 0 to 255)"
    )
)]
#[tracing::instrument(name = "tool", skip_all, fields(tool = "base64", operation = ?operation), err)]
pub fn base64_tool(operation: Operation, data: Blob) -> Result<Blob, base64::DecodeError> {
    tracing::info!("Tool started");
    let bytes = match data {
        Blob::Text(text) => text.into_bytes(),
        Blob::Bytes(bytes) => bytes,
    };

    let output = match operation {
        Operation::Encode => Ok(Blob::Text(STANDARD.encode(bytes))),
        Operation::Decode => STANDARD.decode(bytes).map(Blob::Bytes),
    }?;
    tracing::info!("Tool completed");
    Ok(output)
}

impl Base64Tool {
    pub fn new() -> Self {
        Self
    }
}
