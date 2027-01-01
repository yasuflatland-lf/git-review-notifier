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

test("the square and pull request mark use the Download button purple", () => {
  assert.match(source, /<rect [^>]*fill="#4b1e78"/);
  assert.match(source, /<g fill="#4b1e78">[\s\S]*?stroke="#4b1e78"/);
});

test("mac is a black bell with the mark cut out and no square", () => {
  const svg = reviewBellSvg(source, "mac");
  assert.doesNotMatch(svg, /<rect|(?:fill|stroke)="#/);
  assert.match(svg, /viewBox="2\.42 5\.07 118\.36 118\.36"/);
  const [, mask] = svg.match(/<mask id="mark"[^>]*>([\s\S]*?)<\/mask>/);
  assert.equal(mask.match(/<circle /g).length, 2);
  assert.match(svg, /<path mask="url\(#mark\)" d="M64 21/);
  // White belongs only to the mask, where it means "keep".
  assert.doesNotMatch(svg.replace(mask, ""), /white/);
});

test("mac keeps the outlines of the source", () => {
  const paths = (svg) => svg.match(/\sd="[^"]*"/g);
  const drawn = paths(reviewBellSvg(source, "mac"));
  for (const path of paths(source)) assert.ok(drawn.includes(path), path);
});

test("mac rejects a drawing whose parts it cannot find", () => {
  for (const part of ["<rect ", '<g fill="', '<path d="M64 21', 'viewBox="0 0 128 128"'])
    assert.throws(
      () => reviewBellSvg(source.replace(part, "<x "), "mac"),
      /review-bell\.svg/,
      part,
    );
});

test("unknown variants are rejected", () => {
  assert.throws(() => reviewBellSvg(source, "unknown"), Error);
});
