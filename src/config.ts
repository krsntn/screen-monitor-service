import fs from "fs";
import path from "path";

export interface Config {
  region: {
    x: number;
    y: number;
    width: number;
    height: number;
  };
  intervalMs: number;
  cooldownMs: number;
  webhook: string;
}

const configPath = path.resolve(process.cwd(), "config.json");

export function loadConfig(): Config {
  const raw = fs.readFileSync(configPath, "utf-8");
  const config: Config = JSON.parse(raw);

  if (config.region.width <= 0 || config.region.height <= 0) {
    throw new Error(
      "Config error: region width and height must be greater than 0",
    );
  }

  if (config.intervalMs < 100) {
    throw new Error("Config error: intervalMs must be at least 100ms");
  }

  return config;
}
