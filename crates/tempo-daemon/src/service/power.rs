use std::time::Duration;

use anyhow::Result;
use tempo_core::PowerEventProvider;
use tempo_platform::provider::PlatformPowerProvider;
use tokio_util::sync::CancellationToken;

use crate::{scheduler::Scheduler, storage::Storage};

pub struct PowerService {
    provider: PlatformPowerProvider,
    storage: Storage,
}

impl PowerService {
    pub fn new(storage: Storage) -> Self {
        Self {
            provider: PlatformPowerProvider::new(),
            storage,
        }
    }

    pub fn poll(&mut self) {
        while let Some(event) = self.provider.poll_event() {
            tracing::info!(?event, "power event");
            let storage = self.storage.clone();
            tokio::spawn(async move {
                if let Err(e) = storage.save_power_event(event).await {
                    tracing::error!(?e, "failed to persist power event");
                }
            });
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
