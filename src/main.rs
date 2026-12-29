use std::sync::LazyLock;

use axum::Router;

use crate::cli::ARGS;

mod app;
mod cli;
mod error;
mod hot_reload_templates;
mod static_assets;
mod templates;

/// Set a custom global allocator to improve performance with multithreaded
/// tokio: https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    // Parse the CLI arguments
    LazyLock::force(&ARGS);

    // Create the web router
    let router = Router::new()
        .merge(app::router())
        .merge(hot_reload_templates::router())
        .fallback(static_assets::serve_static_assets);

    // Bind the port
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", ARGS.port)).await?;

    tracing::info!(port = ARGS.port, "Listening...");

    // Start the web server
    axum::serve(listener, router).await?;

    Ok(())
}
