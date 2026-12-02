mod b64;
mod request;
mod save;
mod search;

pub fn build(
    api_key: Option<String>,
) -> color_eyre::Result<(
    search::SearchTool,
    request::RequestTool,
    b64::Base64Tool,
    save::SaveTool,
)> {
    let search = search::SearchTool::new(api_key)?;
    let request = request::RequestTool::new()?;
    let b64 = b64::Base64Tool::new();
    let save = save::SaveTool::new();

    Ok((search, request, b64, save))
}
