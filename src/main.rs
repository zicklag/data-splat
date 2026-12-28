use askama::Template;
use askama_datastar::Html;
use axum::{Router, http::StatusCode, middleware::from_fn, response::IntoResponse, routing::*};

mod assets;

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

    let router = Router::new()
        .layer(from_fn(askama_datastar::require_datastar_on_post))
        .route("/", get(index))
        .fallback(assets::serve_static_assets);

    let address = "127.0.0.1:8180";
    let listener = tokio::net::TcpListener::bind(address).await?;

    tracing::info!(address, "Listening...");
    axum::serve(listener, router).await?;

    Ok(())
}

#[derive(Template)]
#[template(path = "index.j2.html")]
struct Index {
    title: String,
}

async fn index() -> WebResult<Html> {
    let result = Html::render(&Index {
        title: "hello world".into(),
    })?;

    Ok(result)
}
