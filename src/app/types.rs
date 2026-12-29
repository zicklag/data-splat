use serde::Serialize;

/// Basic page metadata used in jinja templates.
#[derive(Debug, Serialize, Clone)]
pub struct Page {
    pub title: String,
}
