import { render, screen } from "@testing-library/react";
import { expect, test, vi } from "vitest";
import { createTranslator } from "@/i18n";
import type { MergeReadinessDto } from "@/ipc/generated/MergeReadinessDto";
import { StatusLine } from "./StatusLine";

const t = createTranslator("en");

test.each<[string, MergeReadinessDto, string]>([
  ["blockers", { kind: "blocked", blockers: [] }, ""],
  ["reasons", { kind: "waiting", reasons: [] }, ""],
  [
    "check names",
    { kind: "blocked", blockers: [{ kind: "failedChecks", names: [], more: 0 }] },
    t("status.blocker.failed_checks", { names: "" }),
  ],
])("keeps the status button with no %s", (_, readiness, expected) => {
  render(<StatusLine status={{ readiness, url: "checks" }} selected={false} onOpen={vi.fn()} />);
  const button = screen.getByRole("button");
  expect(button.hasAttribute("data-selected")).toBe(false);
  expect(button.textContent).toBe(expected);
});
