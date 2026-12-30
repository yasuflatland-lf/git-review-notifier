// Lucide git-pull-request, ISC license, Copyright (c) Lucide Contributors.
// https://github.com/lucide-icons/lucide/blob/main/icons/git-pull-request.svg
import { execFileSync } from "node:child_process";
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";
import { reviewBellSvg } from "../review-bell/artwork.mjs";

const directory = new URL("../../src-tauri/icons/tray/", import.meta.url);
mkdirSync(directory, { recursive: true });

function renderMac() {
  const tauri = createRequire(import.meta.url).resolve("@tauri-apps/cli/tauri.js");
  const cwd = new URL("../../", import.meta.url);
  const source = readFileSync(new URL("docs/ui/assets/review-bell.svg", cwd), "utf8");
  const temp = mkdtempSync(join(tmpdir(), "tray-icons-"));
  try {
    for (const [name, svg] of [
      ["template", reviewBellSvg(source, "mac")],
      ["template-dot", reviewBellSvg(source, "mac-dot")],
    ]) {
      const input = join(temp, `${name}.svg`);
      const output = join(temp, name);
      writeFileSync(input, svg);
      execFileSync(process.execPath, [tauri, "icon", input, "-o", output, "--png", "44"], { cwd });
      copyFileSync(join(output, "44x44.png"), new URL(`${name}.png`, directory));
    }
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

function png(size, rows) {
  return Buffer.concat([
    Buffer.from("89504e470d0a1a0a", "hex"),
    chunk("IHDR", Buffer.concat([uint(size), uint(size), Buffer.from([8, 6, 0, 0, 0])])),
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

function render(name, dot) {
  const size = 32;
  const stride = 1 + 4 * size;
  const rows = Buffer.alloc(stride * size);
  const scale = 8;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const sum = [0, 0, 0];
      let alpha = 0;
      for (let j = 0; j < scale; j++) {
        for (let i = 0; i < scale; i++) {
          const color = sample(name, dot, x + (i + 0.5) / scale, y + (j + 0.5) / scale);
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
  writeFileSync(new URL(`${name}${dot ? "-dot" : ""}.png`, directory), png(size, rows));
}

renderMac();
for (const name of [...Array.from({ length: 100 }, (_, i) => String(i)), "99+"]) {
  render(name, false);
  render(name, true);
}
render("!", false);
