import { loadConfig } from "./config.js";
import { captureRegion } from "./capture.js";
import { triggerWebhook } from "./webhook.js";
import { log, error } from "./logger.js";
import { normalizeImage, hasBadge } from "./detectBadge.js";

const config = loadConfig();

let lastTriggeredAt = 0;

async function monitor() {
  try {
    const screenshot = await captureRegion(config.region);
    const normalized = await normalizeImage(screenshot);

    const now = Date.now();

    const cooldownPassed = now - lastTriggeredAt > config.cooldownMs;

    if (hasBadge(normalized) && cooldownPassed) {
      log("Change detected");

      await triggerWebhook(config.webhook);
      lastTriggeredAt = now;
    }
  } catch (err) {
    error("Monitor error", err);
  }
}

async function start() {
  log("Starting screen monitor service");

  while (true) {
    await monitor();

    await new Promise((resolve) => setTimeout(resolve, config.intervalMs));
  }
}

start();
