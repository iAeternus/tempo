use std::{future::Future, time::Duration};

use anyhow::Result;
use tokio::time::{Interval, interval};
use tokio_util::sync::CancellationToken;

pub struct Scheduler {
    interval: Interval,
}

impl Scheduler {
    pub fn new(period: Duration) -> Self {
        Self {
            interval: interval(period),
        }
    }

    pub async fn run<F, Fut>(mut self, shutdown: CancellationToken, mut task: F) -> Result<()>
    where
        F: FnMut() -> Fut + Send,
        Fut: Future<Output = Result<()>> + Send,
    {
        loop {
            tokio::select! {
                _ = self.interval.tick() => task().await?,
                _ = shutdown.cancelled() => {
                    tracing::info!("scheduler shutdown");
                    break;
                }
            }
        }

        Ok(())
    }
}
