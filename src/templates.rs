use async_channel::Receiver;
use notify::Watcher;
use std::path::Path;
use std::sync::Arc;

use minijinja::Environment;

pub type Templates = Arc<Environment<'static>>;
pub type TemplateUpdates = Receiver<notify::Result<notify::Event>>;

pub fn load_template() -> (Templates, TemplateUpdates, Option<Box<dyn Watcher>>) {
    let mut env = Environment::new();

    env.add_global("debug", cfg!(debug_assertions));

    // Load templates embedded in build.rs during release
    #[cfg(not(debug_assertions))]
    minijinja_embed::load_templates!(&mut env);

    #[allow(unused)]
    let templates_path = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");

    // Load templates with hot reload from filesystem during dev
    #[cfg(debug_assertions)]
    {
        env.set_loader(minijinja::path_loader(&templates_path));
        env.set_auto_reload(true);
    }

    #[allow(unused)]
    let (tx, rx) = async_channel::bounded(10);

    #[cfg(debug_assertions)]
    let watcher = {
        use notify::{RecursiveMode, Watcher as _};

        let mut watcher = notify::recommended_watcher(move |event| {
            tx.send_blocking(event).unwrap();
        })
        .unwrap();
        watcher
            .watch(&templates_path, RecursiveMode::NonRecursive)
            .unwrap();

        Some(Box::new(watcher) as Box<dyn Watcher>)
    };

    #[cfg(not(debug_assertions))]
    let watcher = None;

    (Arc::new(env), rx, watcher)
}
