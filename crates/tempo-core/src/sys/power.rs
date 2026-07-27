/// 系统电源事件
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerEvent {
    /// 系统进入睡眠
    ///
    /// 例如：
    /// - Windows Sleep
    /// - Linux Suspend
    Sleep,

    /// 系统从睡眠恢复
    ///
    /// 例如：
    /// - Windows Resume
    /// - Linux Resume
    Wake,
}

/// 电源事件提供者
///
/// 与 ActivityProvider 不同，电源状态属于事件模型。
/// 实现方负责监听操作系统事件，调用方负责消费事件并持久化。
pub trait PowerEventProvider: Send + Sync {
    /// 获取下一个电源事件
    ///
    /// 如果当前没有事件，则返回 None。
    fn poll_event(&mut self) -> Option<PowerEvent>;
}
