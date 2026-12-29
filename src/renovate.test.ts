// @vitest-environment node
import { expect, test } from "vitest";
import renovate from "../renovate.json";

test("Renovate updates packages from one repository together", () => {
  expect(renovate.extends).toContain("group:monorepos");
});

test("Renovate passes the minimum release age to Cargo", () => {
  expect(renovate.cargo.minimumReleaseAgePackageManagerSync).toBe(true);
});
