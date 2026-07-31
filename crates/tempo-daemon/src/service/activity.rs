use std::{sync::Arc, time::Duration};

use anyhow::Result;
use tempo_core::Tracker;
use tempo_platform::provider::PlatformActivityProvider;
use tokio::sync::Mutex;
use tokio_util::sync::CancellationToken;

use crate::{scheduler::Scheduler, storage::Storage};

pub struct ActivityService {
    tracker: Arc<Mutex<Tracker<PlatformActivityProvider>>>,
    storage: Storage,
}

impl ActivityService {
    pub fn new(storage: Storage) -> Self {
        Self {
            tracker: Arc::new(Mutex::new(Tracker::new(PlatformActivityProvider::new()))),
            storage,
        }
    }

    pub async fn tick(&self) -> Result<()> {
        let record = {
            let mut tracker = self.tracker.lock().await;
            tracker.tick()
        };

        if let Some(record) = record {
            tracing::info!(?record, "activity changed");
            self.storage.save_activity(&record).await?;
        }

        Ok(())
    }

    pub async fn run(self, shutdown: CancellationToken) -> Result<()> {
        tracing::info!("activity service started");
        let service = Arc::new(self);
        Scheduler::new(Duration::from_secs(1))
            .run(shutdown, {
                let service = service.clone();
                move || {
                    let service = service.clone();
                    async move { service.tick().await }
                }
            })
            .await?;

        Ok(())
    }
}
