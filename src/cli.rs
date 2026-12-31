use clap::Parser;

use std::{path::PathBuf, sync::LazyLock};

/// The global commandline arguments.
pub static ARGS: LazyLock<Args> = LazyLock::new(Args::parse);

/// Data-splat demo server.
#[derive(clap::Parser)]
pub struct Args {
    /// The port to host the web interface on.
    #[arg(short, long, default_value = "8185")]
    pub port: u16,

    /// The directory to store persistent data in.
    #[arg(short, long, default_value = "./data", env = "DATA_DIR")]
    pub data_dir: PathBuf,
}
