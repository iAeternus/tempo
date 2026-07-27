use std::time::Duration;

pub struct Scheduler;

impl Scheduler {
    pub async fn run<F>(mut tick: F)
    where
        F: FnMut() + Send + 'static,
    {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            tick()
        }
    }
}
