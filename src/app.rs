use axum::{
    Router,
    extract::{FromRef, State},
    handler::Handler,
    middleware::from_fn,
    response::{Html, IntoResponse},
    routing::get,
};
use serde::Serialize;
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
    todos: watch::Sender<Vec<Todo>>,
}
type TodoState = watch::Receiver<Vec<Todo>>;

// Allow extracting templates from the app state in handlers
impl FromRef<AppState> for Templates {
    fn from_ref(state: &AppState) -> Self {
        state.templates.clone()
    }
}
impl FromRef<AppState> for TodoState {
    fn from_ref(state: &AppState) -> Self {
        state.todos.subscribe()
    }
}

pub fn router<S>() -> Router<S> {
    // Load the HTML templates
    let templates = Templates::load();

    // Fill the app state
    let state = AppState {
        templates,
        todos: watch::Sender::new(vec![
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
        ]),
    };

    // Return the router
    Router::new()
        .route("/", get(index))
        .route("/todos", get(todos))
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
async fn todos(
    State(templates): State<Templates>,
    State(todos): State<TodoState>,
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

#[derive(Serialize, Debug)]
struct NotFound {
    page: Page,
}
pub async fn not_found(State(templates): State<Templates>) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "404.j2",
        "main",
        NotFound {
            page: Page {
                title: "Page Not Found".into(),
            },
        },
    )?;

    Ok(Html(result))
}
