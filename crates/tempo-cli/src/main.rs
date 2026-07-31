use anyhow::Result;
use clap::{Parser, Subcommand};
use tempo_core::ipc::IpcClient;
use tempo_core::protocol::{Request, Response, ResponseData};
use tempo_platform::ipc::PlatformIpcClient;

#[derive(Parser)]
#[command(name = "tempo", about = "跨平台电脑使用时间统计工具")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 查看今日使用统计
    Today,
    /// 查看最近7天使用趋势
    Last7Days,
    /// 查看守护进程状态
    Status,
    /// 检查守护进程是否运行
    Ping,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let client = PlatformIpcClient::new();

    let request = match cli.command {
        Commands::Today => Request::Today,
        Commands::Last7Days => Request::Last7Days,
        Commands::Status => Request::Status,
        Commands::Ping => Request::Ping,
    };

    match client.send(request).await {
        Ok(Response::Ok(data)) => display(data),
        Ok(Response::Err(msg)) => eprintln!("Error: {}", msg),
        Err(e) => eprintln!(
            "Failed to communicate with daemon: {}\nIs tempo-daemon running?",
            e
        ),
    }

    Ok(())
}

fn display(data: ResponseData) {
    match data {
        ResponseData::Today(stat) => {
            println!("\n📊  {}  今日使用统计", stat.date);
            println!("══════════════════════════════════");
            println!("  总时长: {} 分钟", stat.total_seconds / 60);
            if !stat.apps.is_empty() {
                println!("\n  应用排行:");
                for (i, app) in stat.apps.iter().enumerate() {
                    let hours = app.seconds / 3600;
                    let mins = (app.seconds % 3600) / 60;
                    let time_str = if hours > 0 {
                        format!("{}h {}m", hours, mins)
                    } else {
                        format!("{}m", mins)
                    };
                    println!("    {}. {:<20} {}", i + 1, app.name, time_str);
                }
            } else {
                println!("\n  暂无活动记录");
            }
        }

        ResponseData::Last7Days(stats) => {
            println!("\n📈  最近7天使用趋势");
            println!("══════════════════════════════════");
            let mut total = 0i64;
            for stat in &stats {
                let hours = stat.total_seconds / 3600;
                let mins = (stat.total_seconds % 3600) / 60;
                let bar = "█".repeat((stat.total_seconds / 600).min(30) as usize);
                println!("  {}  {:>3}h {:>2}m  {}", stat.date, hours, mins, bar);
                total += stat.total_seconds;
            }
            let avg = total / stats.len() as i64;
            println!(
                "──────────────────────────────────\n  日均: {} 分钟",
                avg / 60
            );
        }

        ResponseData::Status(s) => {
            println!("\n📋  守护进程状态");
            println!("══════════════════════════════════");
            let uptime_h = s.daemon_uptime_seconds / 3600;
            let uptime_m = (s.daemon_uptime_seconds % 3600) / 60;
            let uptime_s = s.daemon_uptime_seconds % 60;
            println!("  运行时间: {}h {}m {}s", uptime_h, uptime_m, uptime_s);
            if let Some(app) = &s.current_app {
                println!("  当前应用: {}", app);
            }
        }

        ResponseData::Pong => {
            println!("tempo-daemon 运行中 ✓");
        }
    }
}
