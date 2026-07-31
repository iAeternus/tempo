use anyhow::Result;
use tokio::task::JoinHandle;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::{
    service::{ActivityService, power::PowerService},
    storage::Storage,
};

pub struct Daemon {
    shutdown: CancellationToken,
    storage: Storage,
}

impl Daemon {
    pub async fn new() -> Result<Self> {
        Ok(Self {
            shutdown: CancellationToken::new(),
            storage: Storage::new().await?,
        })
    }

    pub async fn run(self) -> Result<()> {
        info!("tempo daemon started");
        let shutdown = self.shutdown.clone();

        // Ctrl-C监听
        let signal_task: JoinHandle<()> = tokio::spawn(async move {
            tokio::signal::ctrl_c().await.expect("failed ctrl-c");
            info!("shutdown signal received");
            shutdown.cancel();
        });

        let activity_storage = self.storage.clone();

        // 启动服务
        let activity_task =
            tokio::spawn(ActivityService::new(activity_storage).run(self.shutdown.clone()));
        let power_task = tokio::spawn(PowerService::new().run(self.shutdown.clone()));

        // 等待退出
        tokio::select! {
            _ = activity_task => {},
            _ = power_task => {},
            _ = signal_task => {},
        }

        // 通知所有service停止
        self.shutdown.cancel();

        info!("waiting services shutdown");
        info!("tempo daemon stopped");
        Ok(())
    }
}
