import { execFile } from "child_process";
import { promisify } from "util";
import fs from "fs/promises";
import path from "path";
import os from "os";

const execFileAsync = promisify(execFile);

const SCREENCAPTURE_PATH = "/usr/sbin/screencapture";

export async function captureRegion(region: {
  x: number;
  y: number;
  width: number;
  height: number;
}): Promise<Buffer> {
  const rect = `${region.x},${region.y},${region.width},${region.height}`;
  const tempPath = path.join(
    os.tmpdir(),
    `screenshot-${process.pid}-${Date.now()}.png`,
  );

  try {
    const { stderr } = await execFileAsync(SCREENCAPTURE_PATH, [
      "-R",
      rect,
      "-x",
      "-t",
      "png",
      tempPath,
    ]);

    const data = await fs.readFile(tempPath);
    await fs.unlink(tempPath);

    if (data.length === 0) {
      const stderrString = stderr.toString();
      throw new Error(
        `Screen capture failed: No data received.${
          stderrString ? ` Stderr: ${stderrString}` : ""
        }`,
      );
    }

    return data;
  } catch (err) {
    // Attempt cleanup if the file was created
    try {
      await fs.unlink(tempPath);
    } catch {
      // Ignore error if file doesn't exist
    }
    throw err;
  }
}
