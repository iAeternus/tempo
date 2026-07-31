mod daemon;
mod scheduler;
mod service;
mod storage;

use anyhow::Result;

use crate::daemon::Daemon;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();
    Daemon::new().await?.run().await?;
    Ok(())
}
