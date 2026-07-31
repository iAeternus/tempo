use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use tempo_core::ipc::{IpcServer, RequestHandler};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::windows::named_pipe::ServerOptions;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

pub struct WindowsIpcServer {
    pipe_name: String,
    handler: Arc<dyn RequestHandler>,
}

impl WindowsIpcServer {
    pub fn new(handler: Arc<dyn RequestHandler>) -> Self {
        Self {
            pipe_name: r"\\.\pipe\tempo".into(),
            handler,
        }
    }
}

#[async_trait]
impl IpcServer for WindowsIpcServer {
    async fn run(&self, shutdown: CancellationToken) -> Result<()> {
        info!("IPC server listening on {}", self.pipe_name);

        loop {
            let mut server = match ServerOptions::new().create(&self.pipe_name) {
                Ok(s) => s,
                Err(e) => {
                    error!(?e, "failed to create named pipe server");
                    continue;
                }
            };

            // Wait for connection or shutdown
            tokio::select! {
                result = server.connect() => {
                    match result {
                        Ok(()) => {
                            let handler = self.handler.clone();
                            tokio::spawn(async move {
                                let mut buf = vec![0u8; 4096];
                                let n = match server.read(&mut buf).await {
                                    Ok(n) if n > 0 => n,
                                    Ok(_) => return,
                                    Err(e) => {
                                        error!(?e, "failed to read from pipe");
                                        return;
                                    }
                                };

                                let response = match serde_json::from_slice(&buf[..n]) {
                                    Ok(request) => handler.handle(request).await,
                                    Err(e) => {
                                        error!(?e, "failed to deserialize request");
                                        return;
                                    }
                                };

                                let data = match serde_json::to_vec(&response) {
                                    Ok(d) => d,
                                    Err(e) => {
                                        error!(?e, "failed to serialize response");
                                        return;
                                    }
                                };

                                if let Err(e) = server.write_all(&data).await {
                                    error!(?e, "failed to write response to pipe");
                                }
                            });
                        }
                        Err(e) => {
                            error!(?e, "failed to accept pipe connection");
                        }
                    }
                }
                _ = shutdown.cancelled() => {
                    info!("IPC server shutting down");
                    break;
                }
            }
        }

        Ok(())
    }
}
