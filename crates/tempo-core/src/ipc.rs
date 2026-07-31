use anyhow::Result;
use async_trait::async_trait;

use crate::protocol::{Request, Response};

/// IPC 客户端接口
///
/// 由平台层（tempo-platform）提供具体实现：
/// - Windows: 命名管道 `\\.\pipe\tempo`
/// - Linux: Unix Domain Socket
#[async_trait]
pub trait IpcClient: Send + Sync {
    async fn send(&self, request: Request) -> Result<Response>;
}

/// IPC 服务端接口
///
/// 由平台层（tempo-platform）提供具体实现。
/// Daemon 启动时创建并运行，监听来自 CLI 的请求。
#[async_trait]
pub trait IpcServer: Send + Sync {
    async fn run(&self, shutdown: tokio_util::sync::CancellationToken) -> Result<()>;
}

/// 请求处理器接口
///
/// 由 daemon 层实现，负责根据 Request 生成 Response。
#[async_trait]
pub trait RequestHandler: Send + Sync {
    async fn handle(&self, request: Request) -> Response;
}
