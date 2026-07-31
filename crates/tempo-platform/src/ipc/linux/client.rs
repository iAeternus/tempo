use std::path::PathBuf;

use anyhow::Result;
use async_trait::async_trait;
use tempo_core::ipc::IpcClient;
use tempo_core::protocol::{Request, Response};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

pub struct LinuxIpcClient {
    socket_path: PathBuf,
}

impl LinuxIpcClient {
    pub fn new() -> Self {
        Self {
            socket_path: socket_path(),
        }
    }
}

#[async_trait]
impl IpcClient for LinuxIpcClient {
    async fn send(&self, request: Request) -> Result<Response> {
        let mut stream = UnixStream::connect(&self.socket_path).await?;
        let data = serde_json::to_vec(&request)?;
        stream.write_all(&data).await?;
        stream.flush().await?;
        let mut buf = vec![0u8; 4096];
        let n = stream.read(&mut buf).await?;
        let response = serde_json::from_slice(&buf[..n])?;
        Ok(response)
    }
}

fn socket_path() -> PathBuf {
    let dirs = directories::ProjectDirs::from("com.github.iAeternus", "Tempo", "Tempo")
        .expect("cannot determine system data directory (HOME not set?)");
    dirs.data_dir().join("tempo.sock")
}
