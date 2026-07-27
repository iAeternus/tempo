use chrono::{DateTime, Local};

use crate::{ActivityProvider, ActivityRecord, AppRecord};

struct RunningActivity {
    app: AppRecord,
    start: DateTime<Local>,
}

impl RunningActivity {
    pub fn new(app: AppRecord, start: DateTime<Local>) -> Self {
        Self { app, start }
    }
}

pub struct Tracker<P>
where
    P: ActivityProvider,
{
    provider: P,
    current: Option<RunningActivity>,
}

impl<P> Tracker<P>
where
    P: ActivityProvider,
{
    pub fn new(provider: P) -> Self {
        Self {
            provider,
            current: None,
        }
    }

    /// 采样，生成活动记录
    ///
    /// # Returns
    /// - `Some(ActivityRecord)`：检测到应用切换时，返回已完成的活动记录
    /// - `None`：首次采样、应用未变化或无法获取当前应用
    pub fn tick(&mut self) -> Option<ActivityRecord> {
        let now = Local::now();
        let app = self.provider.current_application()?;

        match &self.current {
            None => {
                self.current = Some(RunningActivity::new(app, now));
                None
            }
            Some(old) if old.app.name == app.name => None,
            Some(_) => {
                let old = self.current.take()?;
                let record = ActivityRecord::new(old.app, old.start, now);
                self.current = Some(RunningActivity::new(app, now));
                Some(record)
            }
        }
    }
}
