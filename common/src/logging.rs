use tracing_subscriber::EnvFilter;

/// Initialize tracing subscriber for CLI runs.
///
/// Uses `RUST_LOG` if set; otherwise defaults to `debug` when `debug` is true,
/// or `info` when false. Safe to call multiple times.
pub fn init_logging(debug: bool) {
    let default_level = if debug { "debug" } else { "info" };
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new(default_level));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .without_time()
        .with_target(false)
        .try_init()
        .ok();
}

/// Initialize tracing subscriber for unit tests.
///
/// Uses `with_test_writer()` so logs are captured by `cargo test` (hidden on
/// passing tests, automatically printed on failing tests or with `--nocapture`).
/// Defaults to `debug` unless `RUST_LOG` is set. Safe to call from multiple tests.
pub fn init_test_logging() {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("debug"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .without_time()
        .with_target(false)
        .with_test_writer()
        .try_init()
        .ok();
}
