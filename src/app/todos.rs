use axum::extract::Path;

use super::*;

/// Context for the todos page
#[derive(Serialize, Debug)]
pub struct TodosCtx {
    page: Page,
    todos: Vec<Todo>,
}

/// A TODO
#[derive(Serialize, Clone, Debug)]
pub struct Todo {
    pub id: Uuid,
    pub title: String,
    pub complete: bool,
}

/// Signals on the todos page
#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TodoSignals {
    new_todo: String,
}

/// The main TODOs page
pub async fn page(
    State(templates): State<Templates>,
    State(todos): State<TodoSubscriber>,
) -> WebResult<impl IntoResponse> {
    let result = templates.render(
        "todos.j2",
        "main",
        TodosCtx {
            page: Page {
                title: "TODOs Demo".into(),
            },
            todos: todos.borrow().clone(),
        },
    )?;

    Ok(Html(result))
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
