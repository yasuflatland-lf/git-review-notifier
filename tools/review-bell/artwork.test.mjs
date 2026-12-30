import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { reviewBellSvg } from "./artwork.mjs";

const source = readFileSync(
  new URL("../../docs/ui/assets/review-bell.svg", import.meta.url),
  "utf8",
);

test("app preserves the approved source byte for byte", () => {
  assert.equal(reviewBellSvg(source, "app"), source);
});

test("mac changes only the fill and stroke colors", () => {
  const expected = source
    .replaceAll('fill="white"', 'fill="#000"')
    .replaceAll('stroke="white"', 'stroke="#000"')
    .replaceAll('fill="#101010"', 'fill="#efefef"')
    .replaceAll('stroke="#101010"', 'stroke="#efefef"');
  assert.equal(reviewBellSvg(source, "mac"), expected);
});

test("mac leaves color names in other attributes and text alone", () => {
  const annotated = source.replace("<svg ", '<svg data-fill="white" data-stroke="#101010" ');
  const svg = annotated.replace("</svg>", "<title>white #101010</title></svg>");
  assert.match(reviewBellSvg(svg, "mac"), /data-fill="white" data-stroke="#101010"/);
  assert.match(reviewBellSvg(svg, "mac"), /<title>white #101010<\/title>/);
});

test("mac-dot adds one black circle after the rotated group", () => {
  const dotted = reviewBellSvg(source, "mac-dot");
  const dot = '  <circle cx="111" cy="16" r="11" fill="#000"/>\n';
  assert.ok(dotted.endsWith(`</g>\n${dot}</svg>\n`));
  assert.equal(dotted.replace(dot, ""), reviewBellSvg(source, "mac"));
});

test("unknown variants are rejected", () => {
  assert.throws(() => reviewBellSvg(source, "unknown"), Error);
});
