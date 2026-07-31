use anyhow::Result;
use async_trait::async_trait;
use tempo_core::ipc::IpcClient;
use tempo_core::protocol::{Request, Response};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::windows::named_pipe::ClientOptions,
};

pub struct WindowsIpcClient {
    pipe: String,
}

impl WindowsIpcClient {
    pub fn new() -> Self {
        Self {
            pipe: r"\\.\pipe\tempo".into(),
        }
    }
}

impl Default for WindowsIpcClient {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl IpcClient for WindowsIpcClient {
    async fn send(&self, request: Request) -> Result<Response> {
        let mut pipe = ClientOptions::new().open(&self.pipe)?;
        let data = serde_json::to_vec(&request)?;
        pipe.write_all(&data).await?;
        pipe.flush().await?;
        let mut buf = vec![0u8; 4096];
        let n = pipe.read(&mut buf).await?;
        let response = serde_json::from_slice(&buf[..n])?;
        Ok(response)
    }
}
