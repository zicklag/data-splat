use super::*;

#[derive(Serialize, Debug)]
struct NotFound {
    page: PageCtx,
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
            page: PageCtx {
                title: "Page Not Found".into(),
            },
        },
    )?;

    Ok(Html(result).into_response())
}
