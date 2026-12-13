use crate::paths::AppPaths;
use anyhow::Result;
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

pub struct TelemetryGuard {
    _log_guard: WorkerGuard,
}

pub fn init(paths: &AppPaths) -> Result<TelemetryGuard> {
    let file_appender = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("median")
        .filename_suffix("log")
        .max_log_files(7)
        .build(&paths.logs)?;

    let (non_blocking, log_guard) = tracing_appender::non_blocking(file_appender);

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,median_engine=debug,median_ocr=debug"));

    tracing_subscriber::registry()
        .with(env_filter)
        .with(
            fmt::layer()
                .with_writer(non_blocking)
                .with_ansi(false)
                .with_target(true)
                .with_thread_ids(true),
        )
        .with(fmt::layer().with_writer(std::io::stdout))
        .init();

    std::panic::set_hook(Box::new(tracing_panic::panic_hook));

    Ok(TelemetryGuard {
        _log_guard: log_guard,
    })
}
