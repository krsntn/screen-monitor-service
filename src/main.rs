mod config;
mod logger;
mod detect_badge;
mod webhook;

use screenshots::Screen;
use std::time::{Duration, Instant};
use tokio::time::sleep;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    logger::log("Starting screen monitor service (Rust version)");

    let config = config::load_config()?;
    let secrets = config::load_secrets();
    let mut last_triggered_at: Option<Instant> = None;

    loop {
        if let Err(e) = monitor(&config, secrets.as_ref(), &mut last_triggered_at).await {
            logger::error("Monitor error", &e);
        }

        sleep(Duration::from_millis(config.interval_ms)).await;
    }
}

async fn monitor(
    config: &config::Config,
    secrets: Option<&config::Secrets>,
    last_triggered_at: &mut Option<Instant>,
) -> anyhow::Result<()> {
    let screens = Screen::all()?;
    let screen = screens
        .first()
        .ok_or_else(|| anyhow::anyhow!("No screens found"))?;

    // Capture the specific region
    let image = screen.capture_area(
        config.region.x,
        config.region.y,
        config.region.width,
        config.region.height,
    )?;

    let now = Instant::now();
    let cooldown_passed = last_triggered_at
        .map(|t| now.duration_since(t) > Duration::from_millis(config.cooldown_ms))
        .unwrap_or(true);

    if detect_badge::has_badge(&image) && cooldown_passed {
        logger::log("Change detected");
        webhook::trigger_webhook(&config.webhook, secrets).await;
        *last_triggered_at = Some(now);
    }

    Ok(())
}
