use atrium_api::types::string::Did;
use serde::Serialize;

/// Basic page metadata used in jinja templates.
#[derive(Debug, Serialize, Clone)]
pub struct PageCtx {
    pub title: String,
}

#[derive(Serialize, Debug)]
pub struct UserCtx {
    pub did: Option<Did>,
}
