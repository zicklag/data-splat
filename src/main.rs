use axum::{
    Router,
    extract::{FromRef, State},
    response::{Html, IntoResponse},
    routing::get,
};

use crate::{error::WebResult, templates::Templates};

mod hot_reload_templates;
mod error;
mod static_assets;
mod templates;

#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[derive(Clone)]
struct AppState {
    templates: Templates,
}

impl FromRef<AppState> for Templates {
    fn from_ref(state: &AppState) -> Self {
        state.templates.clone()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let templates = Templates::load();
    let state = AppState { templates };

    let router = Router::new()
        .route("/", get(index))
        .merge(hot_reload_templates::router())
        .fallback(static_assets::serve_static_assets)
        .with_state(state);

    let address = "127.0.0.1:8180";
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!(address, "Listening...");
    axum::serve(listener, router).await?;

    Ok(())
}

#[derive(serde::Serialize)]
struct Index {
    title: String,
}

async fn index(State(templates): State<Templates>) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "index.j2.html",
        Index {
            title: "Hello Datasplat".into(),
        },
    )?;

    Ok(Html(result))
}
