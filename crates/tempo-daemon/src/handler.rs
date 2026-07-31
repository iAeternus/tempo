use std::time::Instant;

use async_trait::async_trait;
use tempo_core::ipc::RequestHandler;
use tempo_core::protocol::{DailyStatDto, Request, Response, ResponseData, StatusDto};

use crate::service::stat::StatService;

pub struct DaemonRequestHandler {
    stat_service: StatService,
    start_time: Instant,
}

impl DaemonRequestHandler {
    pub fn new(stat_service: StatService) -> Self {
        Self {
            stat_service,
            start_time: Instant::now(),
        }
    }
}

#[async_trait]
impl RequestHandler for DaemonRequestHandler {
    async fn handle(&self, request: Request) -> Response {
        match request {
            Request::Ping => Response::Ok(ResponseData::Pong),

            Request::Today => match self.stat_service.today().await {
                Ok(stat) => Response::Ok(ResponseData::Today(stat.into())),
                Err(e) => Response::Err(e.to_string()),
            },

            Request::Last7Days => match self.stat_service.last_7_days().await {
                Ok(stats) => {
                    let dtos: Vec<DailyStatDto> = stats.into_iter().map(Into::into).collect();
                    Response::Ok(ResponseData::Last7Days(dtos))
                }
                Err(e) => Response::Err(e.to_string()),
            },

            Request::Status => {
                let status = StatusDto {
                    daemon_uptime_seconds: self.start_time.elapsed().as_secs() as i64,
                    current_app: None,         // TODO: expose from ActivityService
                    total_activities_today: 0, // TODO: expose from StatService
                };
                Response::Ok(ResponseData::Status(status))
            }
        }
    }
}
