use async_stream::stream;
use axum::{
    Router,
    extract::{FromRef, State},
    handler::Handler,
    http::{HeaderMap, StatusCode},
    middleware::from_fn,
    response::{Html, IntoResponse, Sse},
    routing::{delete, get, post},
};
use datastar::{axum::ReadSignals, patch_elements::PatchElements, patch_signals::PatchSignals};
use kameo::actor::{ActorRef, Spawn};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use uuid::Uuid;

use crate::{
    app::todos::Todo, error::WebResult, session::SessionManager, static_assets::static_asset_layer,
    templates::Templates,
};

pub mod types;
use types::*;

mod todos;

mod four_oh_four;

/// State shared by all of the web route handlers.
#[derive(Clone)]
struct AppState {
    templates: Templates,
    todos_tx: watch::Sender<Vec<Todo>>,
    session_manager: ActorRef<SessionManager>,
    _todos_rx: watch::Receiver<Vec<Todo>>,
}
type TodoSubscriber = watch::Receiver<Vec<Todo>>;
type TodoUpdater = watch::Sender<Vec<Todo>>;

// Allow extracting templates from the app state in handlers
impl FromRef<AppState> for Templates {
    fn from_ref(state: &AppState) -> Self {
        state.templates.clone()
    }
}
impl FromRef<AppState> for TodoUpdater {
    fn from_ref(state: &AppState) -> Self {
        state.todos_tx.clone()
    }
}
impl FromRef<AppState> for TodoSubscriber {
    fn from_ref(state: &AppState) -> Self {
        state.todos_tx.subscribe()
    }
}

/// Return the application router
pub async fn router<S>() -> anyhow::Result<Router<S>> {
    // Load the HTML templates
    let templates = Templates::load();

    let (todos_tx, todos_rx) = watch::channel(vec![
        Todo {
            id: Uuid::now_v7(),
            title: "Research Datastar".into(),
            complete: true,
        },
        Todo {
            id: Uuid::now_v7(),
            title: "Start Datasplat".into(),
            complete: true,
        },
        Todo {
            id: Uuid::now_v7(),
            title: "Make Apps".into(),
            complete: false,
        },
    ]);

    let session_manager = SessionManager::spawn(());

    // Fill the app state
    let state = AppState {
        templates,
        _todos_rx: todos_rx,
        todos_tx,
        session_manager,
    };

    // Return the router
    let router = Router::new()
        .route("/", get(index))
        .route("/todos", get(todos::page))
        .route("/todos", post(todos::page))
        .route("/todos/add", post(todos::add))
        .route("/todos/{id}", delete(todos::delete))
        .route("/todos/{id}/toggle", post(todos::toggle))
        .fallback(
            // Fall back to the not found route
            four_oh_four::not_found
                // But try to serve static assets first
                .layer(from_fn(static_asset_layer)),
        )
        .with_state(state);

    Ok(router)
}

#[derive(Serialize)]
struct Index {
    page: Page,
}
async fn index(State(templates): State<Templates>) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "index.j2",
        "main",
        Index {
            page: Page {
                title: "Datasplat Demos".into(),
            },
        },
    )?;

    Ok(Html(result))
}
