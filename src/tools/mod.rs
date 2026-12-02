mod b64;
mod datetime;
mod image;
mod pdf;
mod report;
mod request;
mod save;
mod search;

use rig::{DynModel, operation::Completion};
use std::path::PathBuf;

pub type ResearchTools = (
    search::SearchTool,
    request::RequestTool,
    b64::Base64Tool,
    save::SaveTool,
    image::ImageTool,
    pdf::PdfTool,
    datetime::DateTimeTool,
    report::ReportTool,
);

pub fn build(
    api_key: Option<String>,
    model: DynModel<Completion>,
    out: PathBuf,
) -> color_eyre::Result<ResearchTools> {
    let search = search::SearchTool::new(api_key)?;
    let request = request::RequestTool::new()?;
    let b64 = b64::Base64Tool::new();
    let save = save::SaveTool::new();
    let image = image::ImageTool::new(model.clone());
    let pdf = pdf::PdfTool::new(model);
    let datetime = datetime::DateTimeTool::new();
    let report = report::ReportTool::new(out);

    Ok((search, request, b64, save, image, pdf, datetime, report))
}
