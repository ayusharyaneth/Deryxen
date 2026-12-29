// Generates crates/deryxen/assets/deryxen.ico
// Rounded gradient tile with a white lightning bolt, multi-size BMP-in-ICO.
import { writeFileSync, mkdirSync } from "node:fs";
import { dirname } from "node:path";

const lerp = (a, b, t) => a + (b - a) * t;

const TOP = [0x4f, 0x8e, 0xf7];
const BOT = [0x7c, 0x5c, 0xfa];

// Bolt polygon in normalized [0,1] coords.
const BOLT = [
  [0.555, 0.085],
  [0.285, 0.545],
  [0.465, 0.545],
  [0.425, 0.915],
  [0.725, 0.445],
  [0.525, 0.445],
];

function roundedRect(x, y, n, r) {
  if (x < 0 || y < 0 || x > n || y > n) return false;
  const cx = Math.min(Math.max(x, r), n - r);
  const cy = Math.min(Math.max(y, r), n - r);
  const dx = x - cx;
  const dy = y - cy;
  return dx * dx + dy * dy <= r * r;
}

function inPoly(x, y, n) {
  let inside = false;
  for (let i = 0, j = BOLT.length - 1; i < BOLT.length; j = i++) {
    const xi = BOLT[i][0] * n;
    const yi = BOLT[i][1] * n;
    const xj = BOLT[j][0] * n;
    const yj = BOLT[j][1] * n;
    if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) {
      inside = !inside;
    }
  }
  return inside;
}

// Supersampled RGBA render.
function render(n) {
  const r = 0.225 * n;
  const SS = 4;
  const tot = SS * SS;
  const buf = Buffer.alloc(n * n * 4);

  for (let y = 0; y < n; y++) {
    for (let x = 0; x < n; x++) {
      let tiles = 0;
      let bolts = 0;
      let sr = 0;
      let sg = 0;
      let sb = 0;

      for (let sy = 0; sy < SS; sy++) {
        for (let sx = 0; sx < SS; sx++) {
          const fx = x + (sx + 0.5) / SS;
          const fy = y + (sy + 0.5) / SS;
          if (!roundedRect(fx, fy, n, r)) continue;
          tiles++;
          const t = fy / n;
          sr += lerp(TOP[0], BOT[0], t);
          sg += lerp(TOP[1], BOT[1], t);
          sb += lerp(TOP[2], BOT[2], t);
          if (inPoly(fx, fy, n)) bolts++;
        }
      }

      if (tiles === 0) continue;

      const cover = tiles / tot;
      const boltMix = bolts / tiles;
      const R = lerp(sr / tiles, 255, boltMix);
      const G = lerp(sg / tiles, 255, boltMix);
      const B = lerp(sb / tiles, 255, boltMix);

      const o = (y * n + x) * 4;
      buf[o + 0] = Math.round(R);
      buf[o + 1] = Math.round(G);
      buf[o + 2] = Math.round(B);
      buf[o + 3] = Math.round(cover * 255);
    }
  }
  return buf;
}

// BITMAPINFOHEADER + bottom-up BGRA rows + AND mask.
function dib(n, rgba) {
  const stride = (((n + 31) >> 5) << 2);
  const header = Buffer.alloc(40);
  header.writeUInt32LE(40, 0);
  header.writeInt32LE(n, 4);
  header.writeInt32LE(n * 2, 8);
  header.writeUInt16LE(1, 12);
  header.writeUInt16LE(32, 14);
  // rest zero (BI_RGB, no compression, no clr used/important)

  const xor = Buffer.alloc(n * n * 4);
  for (let y = 0; y < n; y++) {
    const srcRow = (n - 1 - y) * n * 4;
    const dstRow = y * n * 4;
    for (let x = 0; x < n; x++) {
      const s = srcRow + x * 4;
      const d = dstRow + x * 4;
      xor[d + 0] = rgba[s + 2]; // B
      xor[d + 1] = rgba[s + 1]; // G
      xor[d + 2] = rgba[s + 0]; // R
      xor[d + 3] = rgba[s + 3]; // A
    }
  }
  const and = Buffer.alloc(stride * n); // fully opaque; alpha channel carries it
  return Buffer.concat([header, xor, and]);
}

const sizes = [16, 32, 48, 64, 256];
const images = sizes.map((n) => ({ n, data: dib(n, render(n)) }));

const headerSize = 6 + 16 * images.length;
const out = Buffer.alloc(headerSize);
out.writeUInt16LE(0, 0); // reserved
out.writeUInt16LE(1, 2); // type: icon
out.writeUInt16LE(images.length, 4);

let offset = headerSize;
images.forEach((img, i) => {
  const e = 6 + i * 16;
  out.writeUInt8(img.n >= 256 ? 0 : img.n, e + 0); // width
  out.writeUInt8(img.n >= 256 ? 0 : img.n, e + 1); // height
  out.writeUInt8(0, e + 2); // palette
  out.writeUInt8(0, e + 3); // reserved
  out.writeUInt16LE(1, e + 4); // planes
  out.writeUInt16LE(32, e + 6); // bpp
  out.writeUInt32LE(img.data.length, e + 8);
  out.writeUInt32LE(offset, e + 12);
  offset += img.data.length;
});

const path = "crates/deryxen/assets/deryxen.ico";
mkdirSync(dirname(path), { recursive: true });
writeFileSync(path, Buffer.concat([out, ...images.map((i) => i.data)]));
console.log(`wrote ${path} (${offset} bytes, sizes ${sizes.join("/")})`);
