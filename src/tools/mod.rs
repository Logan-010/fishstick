mod b64;
mod request;
mod search;

pub fn build(
    api_key: Option<String>,
) -> color_eyre::Result<(search::SearchTool, request::RequestTool, b64::Base64Tool)> {
    let search = search::SearchTool::new(api_key)?;
    let request = request::RequestTool::new()?;
    let b64 = b64::Base64Tool::new();

    Ok((search, request, b64))
}
