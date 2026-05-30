import fetch from "node-fetch";
import { log, error } from "./logger.js";

export async function triggerWebhook(webhook: string) {
  try {
    const response = await fetch(webhook, {
      method: "POST",
      headers: {
        "Content-Type": "application/json",
      },
    });

    log("Webhook triggered", response.status);
  } catch (err) {
    error("Webhook failed", err);
  }
}
