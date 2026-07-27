use std::time::Duration;

use anyhow::Result;
use tracing::info;

use crate::service::{ActivityService, power::PowerService};

pub struct Daemon {
    activity: ActivityService,
    power: PowerService,
}

impl Daemon {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            activity: ActivityService::new(),
            power: PowerService::new(),
        })
    }

    pub async fn run(mut self) -> Result<()> {
        info!("tempo daemon started");
        let mut interval = tokio::time::interval(std::time::Duration::from_secs(1));
        loop {
            tokio::select! {
                _ = interval.tick() => {
                    self.activity.tick();
                    self.power.poll();
                }
                _ = tokio::signal::ctrl_c() => {
                    info!("shutdown");
                    break;
                }
            }
        }

        Ok(())
    }
}
