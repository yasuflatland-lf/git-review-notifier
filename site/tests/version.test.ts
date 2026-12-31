import assert from "node:assert/strict";
import test from "node:test";
import { isHigherVersion, stableVersion } from "../src/version.ts";

test("strips the leading v from stable release tags", () => {
  assert.equal(stableVersion("v0.2.0"), "0.2.0");
  assert.equal(stableVersion("v10.0.3"), "10.0.3");
});

test("rejects invalid tags and non-string values", () => {
  for (const tag of ["v01.2.3", "v1.2", "v1.2.3-rc.1", "1.2.3", ["v1.2.3"]]) {
    assert.equal(stableVersion(tag), undefined);
  }
});

test("compares version numbers from major to patch without losing precision", () => {
  assert.equal(isHigherVersion("0.10.0", "0.9.9"), true);
  assert.equal(isHigherVersion("0.10.0", "0.10.0"), false);
  assert.equal(isHigherVersion("1.9.9", "2.0.0"), false);
  assert.equal(isHigherVersion("1.0.9007199254740993", "1.0.9007199254740992"), true);
});
