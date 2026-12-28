use axum::{http::StatusCode, response::IntoResponse};

pub type WebResult<T> = Result<T, WebError>;

pub struct WebError(anyhow::Error);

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
