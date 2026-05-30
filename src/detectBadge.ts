import sharp from "sharp";

export async function normalizeImage(buffer: Buffer): Promise<Buffer> {
  return await sharp(buffer).removeAlpha().raw().toBuffer();
}

function colorDistance(
  r1: number,
  g1: number,
  b1: number,
  r2: number,
  g2: number,
  b2: number,
) {
  return Math.sqrt((r1 - r2) ** 2 + (g1 - g2) ** 2 + (b1 - b2) ** 2);
}

export function hasBadge(buffer: Buffer): boolean {
  let matched = 0;

  const target = { r: 218, g: 59, b: 0 };

  for (let i = 0; i < buffer.length; i += 3) {
    const r = buffer[i];
    const g = buffer[i + 1];
    const b = buffer[i + 2];

    const dist = colorDistance(r, g, b, target.r, target.g, target.b);

    if (dist < 40) {
      matched++;
    }
  }

  return matched >= 20;
}
