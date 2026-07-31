use std::path::PathBuf;
use std::sync::Arc;

use anyhow::Result;
use async_trait::async_trait;
use tempo_core::ipc::{IpcServer, RequestHandler};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixListener;
use tokio_util::sync::CancellationToken;
use tracing::{error, info};

pub struct LinuxIpcServer {
    socket_path: PathBuf,
    handler: Arc<dyn RequestHandler>,
}

impl LinuxIpcServer {
    pub fn new(handler: Arc<dyn RequestHandler>) -> Self {
        Self {
            socket_path: socket_path(),
            handler,
        }
    }
}

#[async_trait]
impl IpcServer for LinuxIpcServer {
    async fn run(&self, shutdown: CancellationToken) -> Result<()> {
        // Remove old socket file if it exists
        if self.socket_path.exists() {
            std::fs::remove_file(&self.socket_path)?;
        }

        // Ensure parent directory exists
        if let Some(parent) = self.socket_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let listener = UnixListener::bind(&self.socket_path)?;
        info!("IPC server listening on {}", self.socket_path.display());

        loop {
            tokio::select! {
                result = listener.accept() => {
                    match result {
                        Ok((mut stream, _)) => {
                            let handler = self.handler.clone();
                            tokio::spawn(async move {
                                let mut buf = vec![0u8; 4096];
                                let n = match stream.read(&mut buf).await {
                                    Ok(n) if n > 0 => n,
                                    Ok(_) => return,
                                    Err(e) => {
                                        error!(?e, "failed to read from socket");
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

                                if let Err(e) = stream.write_all(&data).await {
                                    error!(?e, "failed to write response to socket");
                                }
                            });
                        }
                        Err(e) => {
                            error!(?e, "failed to accept connection");
                        }
                    }
                }
                _ = shutdown.cancelled() => {
                    info!("IPC server shutting down");
                    break;
                }
            }
        }

        // Clean up socket file on shutdown
        let _ = std::fs::remove_file(&self.socket_path);

        Ok(())
    }
}

fn socket_path() -> PathBuf {
    let dirs = directories::ProjectDirs::from("com.github.iAeternus", "Tempo", "Tempo")
        .expect("cannot determine system data directory (HOME not set?)");
    dirs.data_dir().join("tempo.sock")
}
