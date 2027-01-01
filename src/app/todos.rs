use async_stream::stream;
use axum::{
    extract::{Path, State},
    http::HeaderMap,
    response::{Html, IntoResponse, Sse, sse::KeepAlive},
};
use datastar::{axum::ReadSignals, patch_elements::PatchElements, patch_signals::PatchSignals};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    app::{
        TodoSubscriber, TodoUpdater,
        types::{PageCtx, UserCtx},
    },
    error::WebResult,
    session::AppSession,
    templates::Templates,
};

/// Context for the todos page
#[derive(Serialize, Debug)]
pub struct TodosCtx {
    page: PageCtx,
    user: UserCtx,
    todos: Vec<Todo>,
}

/// A TODO
#[derive(Serialize, Clone, Debug)]
pub struct Todo {
    pub title: String,
    pub id: Uuid,
    pub complete: bool,
}

/// Signals on the todos page
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoSignals {
    new_todo: String,
}

/// The main TODOs page
#[axum::debug_handler(state = crate::app::AppState)]
pub async fn page(
    session: AppSession,
    State(templates): State<Templates>,
    State(mut todos): State<TodoSubscriber>,
    headers: HeaderMap,
) -> WebResult<impl IntoResponse> {
    let did = session.did().await?;

    // If this is a datastar request, then we will return an SSE stream
    if headers.contains_key("datastar-request") {
        // Return the stream of updates to the page
        Ok(Sse::new(stream! {

            loop  {
                let list = todos.borrow_and_update().clone();
                // Re-render just the todos section
                let result = templates.render("todos.j2", "todos", list)?;

                // Create an html patch
                yield Ok::<_, anyhow::Error>(PatchElements::new(result).write_as_axum_sse_event());

                if todos.changed().await.is_err() {
                    break;
                }
            }
        })
        .keep_alive(KeepAlive::default())
        .into_response())

    // If this is not a datastar response we can just return a normal HTTP
    // response instead of an event stream.
    } else {
        // Render the page
        let page_render = templates.render(
            "todos.j2",
            "main",
            TodosCtx {
                page: PageCtx {
                    title: "TODOs Demo".into(),
                },
                todos: todos.borrow().clone(),
                user: UserCtx { did },
            },
        )?;

        Ok(Html(page_render).into_response())
    }
}

/// The endpoint to add a TODO
pub async fn add(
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

/// The endpoint to add a TODO
pub async fn delete(
    Path(id): Path<Uuid>,
    State(templates): State<Templates>,
    State(todos): State<TodoUpdater>,
) -> WebResult<impl IntoResponse> {
    // Get the current todos
    let mut updated = todos.borrow().clone();
    // Delete the new one
    updated.retain(|x| x.id != id);
    // Update the todos
    todos.send(updated.clone())?;

    // Re-render just the todos section
    let result = templates.render("todos.j2", "todos", updated)?;

    // Create an html patch
    let html_patch = PatchElements::new(result).write_as_axum_sse_event();

    // Return the patches
    Ok(Sse::new(stream! {
        yield Ok::<_, anyhow::Error>(html_patch);
    }))
}

/// The endpoint to add a TODO
pub async fn toggle(
    Path(id): Path<Uuid>,
    State(templates): State<Templates>,
    State(todos): State<TodoUpdater>,
) -> WebResult<impl IntoResponse> {
    // Get the current todos
    let mut updated = todos.borrow().clone();
    updated.iter_mut().for_each(|x| {
        if x.id == id {
            x.complete = !x.complete;
        }
    });
    // Update the todos
    todos.send(updated.clone())?;

    // Re-render just the todos section
    let result = templates.render("todos.j2", "todos", updated)?;

    // Create an html patch
    let html_patch = PatchElements::new(result).write_as_axum_sse_event();

    // Return the patches
    Ok(Sse::new(stream! {
        yield Ok::<_, anyhow::Error>(html_patch);
    }))
}
