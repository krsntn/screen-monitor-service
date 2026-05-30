use crate::logger;

pub async fn trigger_webhook(url: &str) {
    let client = reqwest::Client::new();
    match client.post(url).send().await {
        Ok(resp) => {
            logger::log(&format!("Webhook triggered: {}", resp.status()));
        }
        Err(e) => {
            logger::error("Webhook failed", &e);
        }
    }
}
