use crate::model::AppRecord;

pub trait ActivityProvider {
    /// 获取当前活动窗口
    fn current_application(&self) -> Option<AppRecord>;

    /// 用户空闲秒数
    fn idle_seconds(&self) -> u64;

    /// 是否睡眠
    fn is_sleeping(&self) -> bool;
}
