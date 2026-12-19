// Compare deux captures PNG (8 bits, sans entrelacement) pixel par pixel.
import { inflateSync } from "node:zlib";

const decode = (file) => {
  let offset = 8, width, height, channels;
  const data = [];
  while (offset < file.length) {
    const length = file.readUInt32BE(offset), type = file.toString("latin1", offset + 4, offset + 8);
    const chunk = file.subarray(offset + 8, offset + 8 + length);
    if (type === "IHDR") { width = chunk.readUInt32BE(0); height = chunk.readUInt32BE(4); channels = chunk[9] === 6 ? 4 : 3; }
    if (type === "IDAT") data.push(chunk);
    offset += 12 + length;
  }
  const raw = inflateSync(Buffer.concat(data)), row = width * channels, pixels = Buffer.alloc(height * row);
  for (let y = 0; y < height; y++) {
    const filter = raw[y * (row + 1)];
    for (let x = 0; x < row; x++) {
      const left = x >= channels ? pixels[y * row + x - channels] : 0, up = y ? pixels[(y - 1) * row + x] : 0;
      const corner = x >= channels && y ? pixels[(y - 1) * row + x - channels] : 0;
      let guess = 0;
      if (filter === 1) guess = left;
      else if (filter === 2) guess = up;
      else if (filter === 3) guess = (left + up) >> 1;
      else if (filter === 4) {
        const p = left + up - corner, a = Math.abs(p - left), b = Math.abs(p - up), c = Math.abs(p - corner);
        guess = a <= b && a <= c ? left : b <= c ? up : corner;
      }
      pixels[y * row + x] = raw[y * (row + 1) + 1 + x] + guess;
    }
  }
  return { width, height, channels, pixels };
};

/** Nombre de pixels differents et plus grand ecart d'une couleur, de 0 a 255. */
export function difference(a, b) {
  const [p, q] = [decode(a), decode(b)];
  if (p.width !== q.width || p.height !== q.height) return { count: Infinity, max: 255 };
  let count = 0, max = 0, left = Infinity, right = -1;
  for (let i = 0; i < p.width * p.height; i++) {
    let d = 0;
    for (let k = 0; k < 3; k++) d = Math.max(d, Math.abs(p.pixels[i * p.channels + k] - q.pixels[i * q.channels + k]));
    if (d) { count++; max = Math.max(max, d); left = Math.min(left, i % p.width); right = Math.max(right, i % p.width); }
  }
  return { count, max, width: count ? right - left + 1 : 0 };
}
