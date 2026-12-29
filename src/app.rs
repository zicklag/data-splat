use axum::{
    Router,
    extract::{FromRef, State},
    response::{Html, IntoResponse},
    routing::get,
};
use serde::Serialize;

use crate::{app::types::Page, error::WebResult, templates::Templates};

pub mod types;

/// State shared by all of the web route handlers.
#[derive(Clone)]
struct AppState {
    templates: Templates,
}

// Allow extracting templates from the app state in handlers
impl FromRef<AppState> for Templates {
    fn from_ref(state: &AppState) -> Self {
        state.templates.clone()
    }
}

pub fn router<S>() -> Router<S> {
    // Load the HTML templates
    let templates = Templates::load();

    // Fill the app state
    let state = AppState { templates };

    // Return the router
    Router::new().route("/", get(index)).with_state(state)
}

#[derive(Serialize)]
struct Index {
    page: Page,
}
async fn index(State(templates): State<Templates>) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "index.html.j2",
        "main",
        Index {
            page: Page {
                title: "Datasplat Demo".into(),
            },
        },
    )?;

    Ok(Html(result))
}
