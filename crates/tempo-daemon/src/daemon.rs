use std::sync::Arc;

use anyhow::Result;
use tokio_util::sync::CancellationToken;
use tracing::info;

use crate::{
    handler::DaemonRequestHandler,
    service::{activity::ActivityService, power::PowerService, stat::StatService},
    storage::Storage,
};
use tempo_platform::ipc::PlatformIpcServer;
use tempo_core::ipc::IpcServer;

pub struct Daemon {
    shutdown: CancellationToken,
    storage: Storage,
    stat_service: StatService,
}

impl Daemon {
    pub async fn new() -> Result<Self> {
        let storage = Storage::new().await?;
        let stat_service = StatService::new(storage.clone());
        Ok(Self {
            shutdown: CancellationToken::new(),
            storage,
            stat_service,
        })
    }

    pub async fn run(self) -> Result<()> {
        info!("tempo daemon started");

        // Destructure to avoid borrow issues in async move blocks
        let shutdown = self.shutdown;
        let storage = self.storage;
        let stat_service = self.stat_service;

        // Ctrl-C handler: cancel the shutdown token so all services see it
        let shutdown_for_signal = shutdown.clone();
        tokio::spawn(async move {
            tokio::signal::ctrl_c()
                .await
                .expect("failed to listen for ctrl-c");
            info!("shutdown signal received, cancelling...");
            shutdown_for_signal.cancel();
        });

        // IPC Server — handles CLI requests via named pipe / unix socket
        let handler = Arc::new(DaemonRequestHandler::new(stat_service.clone()));
        let ipc_server = PlatformIpcServer::new(handler);
        let ipc_shutdown = shutdown.clone();
        let ipc_handle =
            tokio::spawn(async move { ipc_server.run(ipc_shutdown).await });

        // Activity Service — 1s sampling
        let activity_handle = tokio::spawn(
            ActivityService::new(storage.clone()).run(shutdown.clone()),
        );

        // Power Service — 5s polling, persists to DB
        let power_handle = tokio::spawn(PowerService::new(storage).run(shutdown.clone()));

        // Wait for ALL services to complete (they exit when cancellation token fires)
        let (ar, pr, ir) = tokio::join!(activity_handle, power_handle, ipc_handle);
        ar??;
        pr??;
        ir??;

        info!("tempo daemon stopped cleanly");
        Ok(())
    }
}
