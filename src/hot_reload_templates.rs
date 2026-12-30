use axum::Router;

/// Routes owned by dev reload. Empty in release builds.
pub fn router<S>() -> Router<S> {
    // In debug we expose a dev-reload route
    #[cfg(feature = "hot-reload-templates")]
    {
        // Make sure that embeded templates aren't also enabled
        #[cfg(feature = "embed-templates")]
        compile_error!("You cannot hot reload templates when embed-templates is enabled.");

        Router::new()
            .route(
                "/hot-reload-templates",
                axum::routing::post(enabled::dev_reload_sse),
            )
            .with_state(enabled::DevReloadState::init().unwrap())
    }

    // On release builds the router is a no-op
    #[cfg(not(feature = "hot-reload-templates"))]
    {
        Router::new().with_state(())
    }
}

#[cfg(feature = "hot-reload-templates")]
mod enabled {
    use std::{convert::Infallible, sync::Arc};

    use axum::{
        extract::State,
        http::HeaderMap,
        response::sse::{Event, KeepAlive, Sse},
    };
    use datastar::prelude::ExecuteScript;
    use futures_util::Stream;
    use notify::{RecursiveMode, Watcher as _};
    use tokio::sync::watch;

    use crate::{PROJECT_PATH, templates::TEMPLATES_PATH};

    #[derive(Clone)]
    pub struct DevReloadState {
        updates: tokio::sync::watch::Sender<()>,
        // The watcher is kept in state because it will stop watching once dropped.
        _watcher: std::sync::Arc<dyn notify::Watcher + Sync + Send>,
    }

    impl DevReloadState {
        pub fn init() -> anyhow::Result<Self> {
            let (tx, _rx) = watch::channel(());

            let callback_tx = tx.clone();
            let mut watcher = notify::recommended_watcher(
                move |event: notify::Result<notify::Event>| match event {
                    Ok(event) if !event.kind.is_access() => {
                        tracing::debug!(?event, "template changed, triggering dev reload");
                        callback_tx.send_modify(|_| {});
                    }
                    Ok(_) => {}
                    Err(err) => tracing::warn!(?err, "template watcher error"),
                },
            )?;
            watcher.watch(&TEMPLATES_PATH, RecursiveMode::Recursive)?;
            watcher.watch(&PROJECT_PATH.join("assets"), RecursiveMode::Recursive)?;

            Ok(DevReloadState {
                updates: tx,
                _watcher: Arc::new(watcher),
            })
        }

        fn subscribe(&self) -> watch::Receiver<()> {
            self.updates.subscribe()
        }
    }

    pub async fn dev_reload_sse(
        headers: HeaderMap,
        State(dev_reload): State<DevReloadState>,
    ) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
        let is_reconnect = headers.contains_key("Last-Event-ID");
        let mut updates = dev_reload.subscribe();

        let stream = async_stream::stream! {
            if is_reconnect {
                yield Ok(ExecuteScript::new("window.location.reload()").write_as_axum_sse_event());
            } else {
                // Datastar only sends `Last-Event-ID` on reconnect after the server has sent an
                // SSE `id:` field. Emit one on every connection so the next connection can be
                // identified as a reconnect.
                yield Ok(Event::default().id("dev-reload"));
            }

            while updates.changed().await.is_ok() {
                yield Ok(ExecuteScript::new("window.location.reload()").write_as_axum_sse_event());
            }
        };

        Sse::new(stream).keep_alive(KeepAlive::default())
    }
}
