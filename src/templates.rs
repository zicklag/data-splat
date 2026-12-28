use std::{
    env,
    path::{Path, PathBuf},
    sync::{Arc, LazyLock},
};

use minijinja::{Environment, value::Serde};
use serde::Serialize;

#[derive(Clone)]
pub struct Templates {
    env: Arc<Environment<'static>>,
}

/// The path to the templates dir
pub static TEMPLATES_PATH: LazyLock<PathBuf> = LazyLock::new(|| {
    let base_path = env::var("CARGO_MANIFEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| env::current_dir().unwrap());
    Path::new(&base_path).join("templates")
});

impl Templates {
    /// Load templates and set up template watching in debug builds.
    pub fn load() -> Self {
        let mut env = Environment::new();

        env.add_global("hot_reload", cfg!(feature = "hot-reload-templates"));

        // Load templates embedded in build.rs during release
        #[cfg(feature = "embed-templates")]
        minijinja_embed::load_templates!(&mut env);

        #[cfg(not(feature = "embed-templates"))]
        {
            env.set_loader(minijinja::path_loader(&*TEMPLATES_PATH));
            env.set_auto_reload(true);
        }

        Self { env: Arc::new(env) }
    }

    pub fn render(&self, name: &str, ctx: impl Serialize) -> anyhow::Result<String> {
        let template = self.env.get_template(name)?;
        Ok(template.render(Serde(ctx))?)
    }
}
