use crate::model::AppRecord;

pub trait ActivityProvider: Send + Sync {
    /// 获取当前活动窗口
    fn current_application(&self) -> Option<AppRecord>;

    /// 获取用户多久没有操作
    fn idle_seconds(&self) -> u64;
}
