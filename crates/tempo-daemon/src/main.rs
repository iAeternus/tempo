mod daemon;
mod handler;
mod scheduler;
mod service;
mod storage;
mod utils;

use anyhow::Result;

use crate::daemon::Daemon;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();
    Daemon::new().await?.run().await?;
    Ok(())
}
