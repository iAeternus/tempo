use anyhow::Result;
use async_trait::async_trait;
use tempo_protocol::{Request, Response};

#[async_trait]
pub trait IpcClient: Send + Sync {
    async fn send(&self, request: Request) -> Result<Response>;
}

#[async_trait]
pub trait IpcServer: Send + Sync {
    async fn run(&self) -> Result<()>;
}
