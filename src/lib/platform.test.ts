// @vitest-environment node
import * as fc from "fast-check";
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
])('platformOf("%s") returns %s', (userAgent, expected) => {
  expect(platformOf(userAgent)).toBe(expected);
});

test("the first marker found decides the platform", () => {
  const plain = fc.string().filter((text) => !/Macintosh|Mac OS X|Linux/.test(text));
  return fc.assert(
    fc.property(plain, plain, (a, b) => {
      for (const marker of ["Macintosh", "Mac OS X"]) {
        expect(platformOf(`${a}${marker}${b}`)).toBe("macos");
        expect(platformOf(`${a}${marker}Linux${b}`)).toBe("macos");
      }
      expect(platformOf(`${a}Linux${b}`)).toBe("linux");
      expect(platformOf(a)).toBe("windows");
    }),
  );
});
