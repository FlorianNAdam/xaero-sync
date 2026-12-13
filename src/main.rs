mod common;
mod config;
mod sync;
mod xaero;

use anyhow::Context;
use clap::Parser;
use config::{Config, Instances};
use log::error;
use std::{
    fs,
    path::{Path, PathBuf},
};

type Result<T> = anyhow::Result<T>;

#[derive(Parser)]
#[command(
    version,
    about = "Synchronize Xaero waypoints and world maps between Minecraft instances",
    after_help = "Use RUST_LOG=debug for per-file messages (default: info)."
)]
struct Args {
    /// Path to the JSON configuration file.
    #[arg(long)]
    config: PathBuf,
    /// JSON ID-to-path registry that replaces configured instance paths.
    #[arg(long)]
    instances: Option<PathBuf>,
}

fn run() -> Result<()> {
    let args = Args::parse();
    let mut config: Config = serde_json::from_slice(
        &fs::read(&args.config)
            .with_context(|| format!("failed to read config {}", args.config.display()))?,
    )
    .with_context(|| format!("failed to parse config {}", args.config.display()))?;
    if let Some(path) = args.instances {
        config.instances = serde_json::from_slice::<Instances>(
            &fs::read(&path)
                .with_context(|| format!("failed to read instances {}", path.display()))?,
        )
        .with_context(|| format!("failed to parse instances {}", path.display()))?;
    }
    sync::run(&config, Path::new("/proc"))
}

fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    if let Err(error) = run() {
        error!("{error:#}");
        std::process::exit(1);
    }
}
