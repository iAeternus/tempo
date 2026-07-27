mod daemon;
mod service;
mod scheduler;

use anyhow::Result;

use crate::daemon::Daemon;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt().init();

    let daemon = Daemon::new().await?;
    daemon.run().await?;

    Ok(())
}
