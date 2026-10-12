use crate::config::Secrets;
use crate::logger;
use std::time::Duration;
use tokio::time::sleep;

const MAX_ATTEMPTS: u32 = 3;
const RETRY_DELAY: Duration = Duration::from_secs(2);

pub async fn trigger_webhook(url: &str, telegram: Option<&Secrets>) {
    let client = reqwest::Client::new();
    let mut last_error: Option<String> = None;

    for attempt in 1..=MAX_ATTEMPTS {
        match client.post(url).send().await {
            Ok(resp) => {
                logger::log(&format!("Webhook triggered: {}", resp.status()));
                return;
            }
            Err(e) => {
                logger::error(&format!("Webhook failed (attempt {}/{})", attempt, MAX_ATTEMPTS), &e);
                last_error = Some(e.to_string());
                if attempt < MAX_ATTEMPTS {
                    sleep(RETRY_DELAY).await;
                }
            }
        }
    }

    // Every attempt failed, so the alert never reached Home Assistant. Report it
    // out-of-band instead of letting it disappear into the log.
    if let Some(secrets) = telegram {
        let detail = last_error.unwrap_or_else(|| "unknown error".to_string());
        let message = format!(
            "\u{1F534} Screen monitor: webhook failed after {} attempts\n\nURL: {}\nError: {}",
            MAX_ATTEMPTS, url, detail
        );
        send_telegram(secrets, &message).await;
    }
}

async fn send_telegram(secrets: &Secrets, text: &str) {
    let api_url = format!(
        "https://api.telegram.org/bot{}/sendMessage",
        secrets.telegram_bot_token
    );
    let client = reqwest::Client::new();

    let payload = serde_json::json!({
        "chat_id": secrets.telegram_chat_id,
        "text": text,
    });

    match client.post(&api_url).json(&payload).send().await {
        Ok(resp) if resp.status().is_success() => {
            logger::log("Telegram alert sent");
        }
        // Only the status is logged: Telegram echoes the request URL (with the
        // bot token in it) in some error bodies.
        Ok(resp) => {
            logger::log(&format!("Telegram alert rejected: {}", resp.status()));
        }
        Err(e) => {
            logger::error("Telegram alert failed", &e);
        }
    }
}
