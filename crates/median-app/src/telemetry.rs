use crate::paths::AppPaths;
use anyhow::Result;
use median_protocol::replay::{ReplayEnvelope, ReplayEvent};
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::mpsc::{self, SyncSender};
use std::thread;
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use tracing_subscriber::{EnvFilter, fmt};

pub struct TelemetryGuard {
    _log_guard: WorkerGuard,
}

#[derive(Clone)]
pub struct ReplayRecorder {
    tx: SyncSender<ReplayEnvelope>,
    started_at: Instant,
}

impl ReplayRecorder {
    pub fn record(&self, event: ReplayEvent) {
        let envelope = ReplayEnvelope {
            ts_ms: self.started_at.elapsed().as_millis() as u64,
            event,
        };
        let _ = self.tx.try_send(envelope);
    }
}

pub fn init(paths: &AppPaths, revision: &str) -> Result<(TelemetryGuard, ReplayRecorder)> {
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

    let session_ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let replay_path = paths.replays.join(format!("session_{session_ts}.jsonl"));
    let replay_file = File::create(replay_path)?;

    let (tx, rx) = mpsc::sync_channel::<ReplayEnvelope>(2048);

    thread::Builder::new()
        .name("median-replay-writer".into())
        .spawn(move || {
            let mut writer = BufWriter::new(replay_file);
            while let Ok(envelope) = rx.recv() {
                if serde_json::to_writer(&mut writer, &envelope).is_ok() {
                    let _ = writer.write_all(b"\n");
                    let _ = writer.flush();
                }
            }
        })?;

    let recorder = ReplayRecorder {
        tx,
        started_at: Instant::now(),
    };
    recorder.record(ReplayEvent::SessionStarted {
        revision: revision.to_string(),
    });

    Ok((
        TelemetryGuard {
            _log_guard: log_guard,
        },
        recorder,
    ))
}
