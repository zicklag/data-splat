use atrium_api::types::string::Did;
use axum::{
    Extension,
    extract::FromRequestParts,
    response::{IntoResponse, Response},
};
use tower_sessions::Session;

use crate::session::SessionManager;

/// Helper for manaing the
pub struct AppSession {
    manager: SessionManager,
    session: Session,
}

impl AppSession {
    pub async fn did(&self) -> anyhow::Result<Option<Did>> {
        Ok(self.session.get("did").await?)
    }

    pub async fn is_authenticated(&self) -> anyhow::Result<bool> {
        Ok(self.did().await?.is_some())
    }
}

impl<S: Send + Sync> FromRequestParts<S> for AppSession {
    type Rejection = Response;
    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        state: &S,
    ) -> Result<Self, Self::Rejection> {
        let Extension(manager) = Extension::<SessionManager>::from_request_parts(parts, state)
            .await
            .map_err(|e| e.into_response())?;
        let session = Session::from_request_parts(parts, state)
            .await
            .map_err(|e| e.into_response())?;

        Ok(Self { manager, session })
    }
}
