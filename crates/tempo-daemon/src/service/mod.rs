pub mod activity;
pub mod power;
pub mod stat;

pub use activity::ActivityService;


use anyhow::Result;

#[allow(dead_code)]
pub trait Service: Send {
    /// 启动服务
    fn start(&mut self) -> Result<()>;

    /// 停止服务
    fn stop(&mut self) -> Result<()>;
}
