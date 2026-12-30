// Lucide git-pull-request, ISC license, Copyright (c) Lucide Contributors.
// https://github.com/lucide-icons/lucide/blob/main/icons/git-pull-request.svg
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, deflateSync, inflateSync } from "node:zlib";
import { reviewBellSvg } from "../review-bell/artwork.mjs";

const directory = new URL("../../src-tauri/icons/tray/", import.meta.url);
mkdirSync(directory, { recursive: true });

function renderMac() {
  const tauri = createRequire(import.meta.url).resolve("@tauri-apps/cli/tauri.js");
  const cwd = new URL("../../", import.meta.url);
  const source = readFileSync(new URL("docs/ui/assets/review-bell.svg", cwd), "utf8");
  const temp = mkdtempSync(join(tmpdir(), "tray-icons-"));
  try {
    const input = join(temp, "template.svg");
    const output = join(temp, "template");
    writeFileSync(input, reviewBellSvg(source, "mac"));
    execFileSync(process.execPath, [tauri, "icon", input, "-o", output, "--png", "44"], { cwd });
    const bell = new URL("template.png", directory);
    copyFileSync(join(output, "44x44.png"), bell);
    return decodeBell(readFileSync(bell));
  } finally {
    rmSync(temp, { recursive: true, force: true });
  }
}

function uint(value) {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32BE(value);
  return bytes;
}

function chunk(type, bytes) {
  const data = Buffer.concat([Buffer.from(type), bytes]);
  return Buffer.concat([uint(bytes.length), data, uint(crc32(data))]);
}

const signature = Buffer.from("89504e470d0a1a0a", "hex");
const rgba = Buffer.from([8, 6, 0, 0, 0]);

function paeth(left, above, diagonal) {
  const prediction = left + above - diagonal;
  const a = Math.abs(prediction - left);
  const b = Math.abs(prediction - above);
  const c = Math.abs(prediction - diagonal);
  if (a <= b && a <= c) return left;
  return b <= c ? above : diagonal;
}

// The pinned CLI emits a non-interlaced 44 by 44 RGBA image.
function decodeBell(bytes) {
  if (
    !bytes.subarray(0, 8).equals(signature) ||
    bytes.readUInt32BE(8) !== 13 ||
    bytes.toString("ascii", 12, 16) !== "IHDR" ||
    bytes.readUInt32BE(16) !== 44 ||
    bytes.readUInt32BE(20) !== 44 ||
    !bytes.subarray(24, 29).equals(rgba)
  )
    throw new Error("Expected a 44 by 44 non-interlaced 8-bit RGBA PNG");

  const chunks = [];
  for (let pos = 8; pos < bytes.length; ) {
    const length = bytes.readUInt32BE(pos);
    if (bytes.toString("ascii", pos + 4, pos + 8) === "IDAT")
      chunks.push(bytes.subarray(pos + 8, pos + 8 + length));
    pos += length + 12;
  }
  const data = inflateSync(Buffer.concat(chunks));
  const stride = 44 * 4;
  if (data.length !== 44 * (stride + 1)) throw new Error("Unexpected PNG data length");
  const pixels = Buffer.alloc(44 * stride);
  let offset = 0;
  for (let row = 0; row < pixels.length; row += stride) {
    const filter = data[offset++];
    if (filter > 4) throw new Error(`Unknown PNG filter ${filter}`);
    for (let i = row; i < row + stride; i++) {
      const left = i >= row + 4 ? pixels[i - 4] : 0;
      const above = pixels[i - stride] ?? 0;
      const diagonal = i >= row + 4 ? (pixels[i - stride - 4] ?? 0) : 0;
      const predictors = [
        0,
        left,
        above,
        Math.floor((left + above) / 2),
        paeth(left, above, diagonal),
      ];
      pixels[i] = data[offset++] + predictors[filter];
    }
  }
  return pixels;
}

function png(width, height, rows) {
  return Buffer.concat([
    signature,
    chunk("IHDR", Buffer.concat([uint(width), uint(height), rgba])),
    chunk("IDAT", deflateSync(rows, { level: 9 })),
    chunk("IEND", Buffer.alloc(0)),
  ]);
}

// Distance to the centerlines in the 24 by 24 viewBox. Round strokes have radius 1.
function glyph(x, y) {
  const ring = (c) => Math.abs(Math.hypot(x - c, y - c) - 3) <= 1;
  return (
    ring(6) ||
    ring(18) ||
    Math.hypot(x - 6, Math.max(9 - y, 0, y - 21)) <= 1 ||
    Math.hypot(Math.max(13 - x, 0, x - 16), y - 6) <= 1 ||
    (x >= 16 && y <= 8 && Math.abs(Math.hypot(x - 16, y - 8) - 2) <= 1) ||
    Math.hypot(x - 18, Math.max(8 - y, 0, y - 15)) <= 1
  );
}

const font = {
  0: "111101101101111",
  1: "010110010010111",
  2: "111001111100111",
  3: "111001111001111",
  4: "101101111001001",
  5: "111100111001111",
  6: "111100111101111",
  7: "111001010010010",
  8: "111101111101111",
  9: "111101111001111",
  "+": "000010111010000",
  "!": "010010010000010",
};

function label(text, x, y, dot) {
  const width = text.length === 3 ? 2.6 : 4;
  const col = Math.floor((x - 16) / width + (text.length * 4 - 1) / 2);
  const row = Math.floor((y - (dot ? 10 : 6)) / 4);
  return col >= 0 && col % 4 < 3 && font[text[Math.floor(col / 4)]]?.[row * 3 + (col % 4)] === "1";
}

const slate = [51, 65, 85],
  white = [255, 255, 255],
  amber = [255, 194, 51];
function sample(name, dot, x, y) {
  if (dot && Math.hypot(x - 27, y - 5) <= 4) return amber;
  if (Math.hypot(Math.max(0, Math.abs(x - 16) - 9), Math.max(0, Math.abs(y - 16) - 9)) > 7)
    return null;
  const ink = name === "0" ? glyph(x - 4, y - 4) : label(name, x, y, dot);
  return ink ? white : slate;
}

function rasterize(width, height, colorAt, start = 0) {
  const stride = 1 + 4 * width;
  const rows = Buffer.alloc(stride * height);
  const scale = 8;
  for (let y = 0; y < height; y++) {
    for (let x = start; x < width; x++) {
      const sum = [0, 0, 0];
      let alpha = 0;
      for (let j = 0; j < scale; j++) {
        for (let i = 0; i < scale; i++) {
          const color = colorAt(x + (i + 0.5) / scale, y + (j + 0.5) / scale);
          if (!color) continue;
          for (let c = 0; c < 3; c++) sum[c] += color[c];
          alpha++;
        }
      }
      if (alpha)
        rows.set(
          [...sum.map((v) => Math.round(v / alpha)), Math.round((255 * alpha) / (scale * scale))],
          y * stride + 1 + x * 4,
        );
    }
  }
  return rows;
}

function render(name, dot) {
  const rows = rasterize(32, 32, (x, y) => sample(name, dot, x, y));
  writeFileSync(new URL(`${name}${dot ? "-dot" : ""}.png`, directory), png(32, 32, rows));
}

// Each centerline sits in a 10 by 18 box. Clamping to each segment gives
// the 3 px strokes round caps and round joins.
function stroke(...points) {
  const segments = [];
  for (let i = 2; i < points.length; i += 2) {
    const x = points[i - 2];
    const y = points[i - 1];
    const dx = points[i] - x;
    const dy = points[i + 1] - y;
    const lengthSquared = dx * dx + dy * dy;
    segments.push((u, v) => {
      const t = Math.max(0, Math.min(1, ((u - x) * dx + (v - y) * dy) / lengthSquared));
      return (u - x - t * dx) ** 2 + (v - y - t * dy) ** 2 <= 1.5 ** 2;
    });
  }
  return (x, y) => segments.some((segment) => segment(x, y));
}

function loop(center) {
  return (x, y) => Math.abs(Math.hypot(x - 5, y - center) - 3.5) <= 1.5;
}

const six = stroke(7.5, 1.5, 5.5, 2.5, 3.5, 4.5, 2, 7.5, 1.5, 10, 1.5, 13);
const badgeFont = {
  0: [(x, y) => Math.abs(Math.hypot(x - 5, Math.max(5 - y, 0, y - 13)) - 3.5) <= 1.5],
  1: [stroke(2, 4.5, 5.5, 1.5, 5.5, 16.5), stroke(2, 16.5, 8.5, 16.5)],
  2: [stroke(1.5, 4, 2.5, 2.4, 4.5, 1.5, 6.5, 1.8, 8, 3.3, 8.5, 5, 8, 7, 1.5, 16.5, 8.5, 16.5)],
  3: [
    stroke(1.5, 2.8, 3, 1.8, 5, 1.5, 7, 2, 8.3, 3.7, 8.3, 5.8, 7.2, 7.6, 5, 9, 4, 9),
    stroke(5, 9, 7.2, 10, 8.5, 12, 8.3, 14.3, 7, 16, 5, 16.5, 3, 16.2, 1.5, 15),
  ],
  4: [stroke(7, 16.5, 7, 1.5, 1.5, 11.5, 8.5, 11.5)],
  5: [
    stroke(
      8,
      1.5,
      2,
      1.5,
      1.5,
      8.5,
      4,
      7.5,
      6,
      7.6,
      8,
      9.2,
      8.5,
      12,
      8,
      14.5,
      6.5,
      16,
      4.5,
      16.5,
      2.7,
      16.1,
      1.5,
      15,
    ),
  ],
  6: [six, loop(13)],
  7: [stroke(1.5, 1.5, 8.5, 1.5, 3, 16.5)],
  8: [loop(5), loop(13)],
  9: [loop(5), (x, y) => six(10 - x, 18 - y)],
  "+": [stroke(1.5, 9, 8.5, 9), stroke(5, 5, 5, 13)],
};

function renderBadge(bell, text) {
  const textWidth = text.length * 12 - 2;
  const badgeWidth = Math.max(34, textWidth + 18);
  const width = 48 + badgeWidth;
  const black = [0, 0, 0];
  const outline = [239, 239, 239];
  const rows = rasterize(
    width,
    44,
    (x, y) => {
      const radius = Math.hypot(Math.max(65 - x, 0, x - (width - 17)), y - 22);
      if (radius > 17) return null;
      if (radius > 15) return outline;
      const u = x - 48 - (badgeWidth - textWidth) / 2;
      const character = text[Math.floor(u / 12)];
      if (character && badgeFont[character].some((ink) => ink(u % 12, y - 13))) return white;
      return black;
    },
    48,
  );
  for (let y = 0; y < 44; y++) {
    bell.copy(rows, y * (width * 4 + 1) + 1, y * 176, (y + 1) * 176);
  }
  writeFileSync(new URL(`macos-badge-${text}.png`, directory), png(width, 44, rows));
}

const bell = renderMac();
for (const name of [...Array.from({ length: 100 }, (_, i) => String(i)), "99+"]) {
  if (name !== "0") renderBadge(bell, name);
  render(name, false);
  render(name, true);
}
render("!", false);
