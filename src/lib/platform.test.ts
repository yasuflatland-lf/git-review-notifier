// @vitest-environment node
import { expect, test } from "vitest";
import { platformOf } from "./platform";

test.each([
  [
    "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko)",
    "macos",
  ],
  ["Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko)", "linux"],
  [
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36 Edg/131.0.0.0",
    "windows",
  ],
  ["", "windows"],
])('platformOf("%s") returns %s', (userAgent, expected) => {
  expect(platformOf(userAgent)).toBe(expected);
});
