use std::time::Duration;

use anyhow::Result;
use tempo_core::Tracker;
use tempo_platform::provider::PlatformActivityProvider;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::scheduler::Scheduler;

pub struct ActivityService {
    tracker: Tracker<PlatformActivityProvider>,
}

impl ActivityService {
    pub fn new() -> Self {
        Self {
            tracker: Tracker::new(PlatformActivityProvider::new()),
        }
    }

    pub fn tick(&mut self) {
        if let Some(record) = self.tracker.tick() {
            info!(?record, "activity changed");
        }
    }

    pub async fn run(mut self, shutdown: CancellationToken) -> Result<()> {
        tracing::info!("activity service started");
        Scheduler::new(Duration::from_secs(1))
            .run(shutdown, move || {
                self.tick();
                async { Ok(()) }
            })
            .await?;
        tracing::info!("activity service stopped");
        Ok(())
    }
}
