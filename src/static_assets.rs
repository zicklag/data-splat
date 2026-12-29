use axum::{
    http::{StatusCode, Uri, header},
    response::IntoResponse,
};
use rust_embed::Embed;

#[derive(Embed)]
#[folder = "$DATASTAR_DIR"]
struct DatastarAssets;

#[derive(Embed)]
#[folder = "$OPUI_DIR"]
#[include = "opui.css"]
struct OpuiAssets;

#[derive(Embed)]
#[folder = "assets"]
struct AppAssets;

pub struct StaticAssets;

impl Embed for StaticAssets {
    fn get(file_path: &str) -> Option<rust_embed::EmbeddedFile> {
        AppAssets::get(file_path)
            .or(DatastarAssets::get(file_path))
            .or(OpuiAssets::get(file_path))
    }

    fn iter() -> impl Iterator<Item = std::borrow::Cow<'static, str>> + 'static {
        AppAssets::iter()
            .chain(DatastarAssets::iter())
            .chain(OpuiAssets::iter())
    }
}

pub async fn serve_static_assets(uri: Uri) -> impl IntoResponse {
    let path = uri.path().trim_start_matches("/assets/");

    match StaticAssets::get(path) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();

            ([(header::CONTENT_TYPE, mime.as_ref())], content.data).into_response()
        }
        None => (StatusCode::NOT_FOUND, "Could not find requested page").into_response(),
    }
}
