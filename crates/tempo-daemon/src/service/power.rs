use std::time::Duration;

use anyhow::Result;
use tempo_core::PowerEventProvider;
use tempo_platform::provider::PlatformPowerProvider;
use tokio_util::sync::CancellationToken;

use crate::scheduler::Scheduler;

pub struct PowerService {
    provider: PlatformPowerProvider,
}

impl PowerService {
    pub fn new() -> Self {
        Self {
            provider: PlatformPowerProvider::new(),
        }
    }

    pub fn poll(&mut self) {
        while let Some(event) = self.provider.poll_event() {
            tracing::info!(?event, "power event");
        }
    }

    pub async fn run(mut self, shutdown: CancellationToken) -> Result<()> {
        tracing::info!("power service started");
        Scheduler::new(Duration::from_secs(5))
            .run(shutdown, move || {
                self.poll();
                async { Ok(()) }
            })
            .await?;
        tracing::info!("power service stopped");
        Ok(())
    }
}
