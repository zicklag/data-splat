use std::convert::Infallible;

use axum::{
    Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::{
        Html, IntoResponse, Sse,
        sse::{Event, KeepAlive},
    },
    routing::*,
};
use datastar::prelude::ExecuteScript;
use futures_util::{Stream, StreamExt};
use minijinja::value::Serde;

use crate::templates::{TemplateUpdates, Templates, load_template};

mod static_assets;
mod templates;

#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

type WebResult<T> = Result<T, WebError>;
struct WebError(anyhow::Error);
impl<E: Into<anyhow::Error>> From<E> for WebError {
    fn from(value: E) -> Self {
        Self(value.into())
    }
}
impl IntoResponse for WebError {
    fn into_response(self) -> axum::response::Response {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            format!("Internal server error: {}", self.0),
        )
            .into_response()
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    let (templates, template_updates, watcher) = load_template();

    let router = Router::new()
        .route("/", get(index))
        .route("/dev-reload", get(dev_reload).with_state(template_updates))
        .fallback(static_assets::serve_static_assets)
        .with_state(templates);

    let address = "127.0.0.1:8180";
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!(address, "Listening...");
    axum::serve(listener, router).await?;

    let _watcher = watcher;

    Ok(())
}

#[derive(serde::Serialize)]
struct Index {
    title: String,
}

async fn index(State(templates): State<Templates>) -> WebResult<impl IntoResponse> {
    let template = templates.get_template("index.j2.html")?;

    let result = template.render(Serde(Index {
        title: "Hello Datasplat".into(),
    }))?;

    Ok(Html(result))
}

async fn dev_reload(
    headers: HeaderMap,
    State(template_updates): State<TemplateUpdates>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    let is_reconnect = headers.contains_key("Last-Event-ID");

    let stream = async_stream::stream! {
        let mut rx = std::pin::pin!(template_updates);

        // Immediately reload the page if we are reconnecting to the server after a disconnect.
        if is_reconnect {
            yield Ok(ExecuteScript::new("window.location.reload()").write_as_axum_sse_event());
        } else {
            // Datastar only sends `Last-Event-ID` on reconnect after the server has sent an SSE
            // `id:` field. Emit one on every connection so the next connection can be identified
            // as a reconnect.
            yield Ok(Event::default().id("dev-reload"));
        }

        while let Some(_event) = rx.next().await {
            yield Ok(ExecuteScript::new("window.location.reload()").write_as_axum_sse_event());
        }
    };

    Sse::new(stream).keep_alive(KeepAlive::default())
}
