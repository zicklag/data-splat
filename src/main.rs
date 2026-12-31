use std::{env, path::PathBuf, sync::LazyLock};

use axum::Router;

use crate::cli::ARGS;

mod app;
mod cli;
mod error;
mod hot_reload_templates;
mod session;
mod static_assets;
mod templates;

/// Set a custom global allocator to improve performance with multithreaded
/// tokio: https://dial9-rs.github.io/blog/allocator-contention-in-a-tokio-service/
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

static PROJECT_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::current_dir().unwrap())
});

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();

    // Parse the CLI arguments
    LazyLock::force(&ARGS);

    // Make sure the data dir exists
    std::fs::create_dir_all(&ARGS.data_dir)?;

    // Create the web router
    let router = Router::new()
        .merge(app::router().await?)
        .merge(hot_reload_templates::router());

    // Bind the port
    let listener = tokio::net::TcpListener::bind(("0.0.0.0", ARGS.port)).await?;

    tracing::info!(port = ARGS.port, "Listening...");

    // Start the web server
    axum::serve(listener, router).await?;

    Ok(())
}
