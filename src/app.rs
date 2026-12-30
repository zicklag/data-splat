use async_stream::stream;
use axum::{
    Router,
    extract::{FromRef, State},
    handler::Handler,
    http::{HeaderMap, StatusCode},
    middleware::from_fn,
    response::{Html, IntoResponse, Sse},
    routing::{get, post},
};
use datastar::{axum::ReadSignals, patch_elements::PatchElements, patch_signals::PatchSignals};
use serde::{Deserialize, Serialize};
use tokio::sync::watch;
use uuid::Uuid;

use crate::{
    app::types::Page, error::WebResult, static_assets::static_asset_layer, templates::Templates,
};

pub mod types;

/// State shared by all of the web route handlers.
#[derive(Clone)]
struct AppState {
    templates: Templates,
    todos_tx: watch::Sender<Vec<Todo>>,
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

pub fn router<S>() -> Router<S> {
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

    // Fill the app state
    let state = AppState {
        templates,
        _todos_rx: todos_rx,
        todos_tx,
    };

    // Return the router
    Router::new()
        .route("/", get(index))
        .route("/todos", get(todos))
        .route("/todos/add", post(add_todo))
        .fallback(
            // Fall back to the not found route
            not_found
                // But try to serve static assets first
                .layer(from_fn(static_asset_layer)),
        )
        .with_state(state)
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

#[derive(Serialize, Debug)]
struct Todos {
    page: Page,
    todos: Vec<Todo>,
}
#[derive(Serialize, Clone, Debug)]
struct Todo {
    pub id: Uuid,
    pub title: String,
    pub complete: bool,
}
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
struct TodoSignals {
    new_todo: String,
}
async fn todos(
    State(templates): State<Templates>,
    State(todos): State<TodoSubscriber>,
) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "todos.j2",
        "main",
        Todos {
            page: Page {
                title: "TODOs Demo".into(),
            },
            todos: todos.borrow().clone(),
        },
    )?;

    Ok(Html(result))
}
async fn add_todo(
    State(templates): State<Templates>,
    State(todos): State<TodoUpdater>,
    ReadSignals(signals): ReadSignals<TodoSignals>,
) -> WebResult<impl IntoResponse> {
    // Get the current todos
    let mut updated = todos.borrow().clone();
    // Add the new TODO
    updated.push(Todo {
        id: Uuid::now_v7(),
        title: signals.new_todo,
        complete: false,
    });
    // Update the todos
    todos.send(updated.clone())?;

    // Re-render just the todos section
    let result = templates.render("todos.j2", "todos", updated)?;

    // Create an html patch
    let html_patch = PatchElements::new(result).write_as_axum_sse_event();
    
    // And a signal patch to reset the value in the new todo textbox
    let signal_patch = PatchSignals::new(serde_json::to_string(&TodoSignals {
        new_todo: "".into(),
    })?)
    .write_as_axum_sse_event();

    // Return the patches
    Ok(Sse::new(stream! {
        yield Ok::<_, anyhow::Error>(html_patch);
        yield Ok(signal_patch);
    }))
}

#[derive(Serialize, Debug)]
struct NotFound {
    page: Page,
}
pub async fn not_found(
    State(templates): State<Templates>,
    headers: HeaderMap,
) -> WebResult<impl IntoResponse> {
    if headers.contains_key("datastar-request") {
        return Ok((StatusCode::NOT_FOUND, "Datastar endpoint not found").into_response());
    }

    let result = templates.render(
        "404.j2",
        "main",
        NotFound {
            page: Page {
                title: "Page Not Found".into(),
            },
        },
    )?;

    Ok(Html(result).into_response())
}
