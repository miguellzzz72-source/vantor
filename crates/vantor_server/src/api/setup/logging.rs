use anyhow::{Context, Result};
use tracing_subscriber::{EnvFilter, fmt, fmt::time::UtcTime, prelude::*};

fn build_filter(log_level: &str) -> EnvFilter {
    EnvFilter::try_new(format!(
        "{log_level},delta_kernel=warn,deltalake=warn,object_store=warn,buoyant_kernel=warn"
    ))
    .unwrap_or_else(|_| {
        EnvFilter::new(
            "info,delta_kernel=warn,deltalake=warn,object_store=warn,buoyant_kernel=warn",
        )
    })
}

pub(super) fn initialize() -> Result<()> {
    let level = std::env::var("LOG_LEVEL").unwrap_or_else(|_| "info".into());
    let json = std::env::var("LOG_JSON")
        .unwrap_or_else(|_| "false".into())
        .parse::<bool>()
        .context("LOG_JSON must be true or false")?;
    let timer = UtcTime::new(time::format_description::parse(
        "[year]-[month]-[day]T[hour repr:24]:[minute]:[second]::[subsecond digits:4]",
    )?);
    let registry = tracing_subscriber::registry().with(build_filter(&level));
    let layer = fmt::layer()
        .with_target(false)
        .with_thread_ids(true)
        .with_timer(timer);
    // Embedded applications may already own the global subscriber.
    if json {
        let _ = registry.with(layer.json().flatten_event(true)).try_init();
    } else {
        let _ = registry.with(layer).try_init();
    }
    Ok(())
}
