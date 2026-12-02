mod b64;
mod datetime;
mod image;
mod pdf;
mod request;
mod save;
mod search;

use rig::{DynModel, operation::Completion};

pub fn build(
    api_key: Option<String>,
    model: DynModel<Completion>,
) -> color_eyre::Result<(
    search::SearchTool,
    request::RequestTool,
    b64::Base64Tool,
    save::SaveTool,
    image::ImageTool,
    pdf::PdfTool,
    datetime::DateTimeTool,
)> {
    let search = search::SearchTool::new(api_key)?;
    let request = request::RequestTool::new()?;
    let b64 = b64::Base64Tool::new();
    let save = save::SaveTool::new();
    let image = image::ImageTool::new(model.clone());
    let pdf = pdf::PdfTool::new(model);
    let datetime = datetime::DateTimeTool::new();

    Ok((search, request, b64, save, image, pdf, datetime))
}
