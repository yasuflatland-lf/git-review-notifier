import { fireEvent, render, screen, within } from "@testing-library/react";

import { expect, test, vi } from "vitest";
import type { PatternPreviewDto } from "@/ipc/generated/PatternPreviewDto";
import { PatternPreview } from "./PatternPreview";

test("groups show labels, tinted title ranges and an unmatched count", () => {
  const onOpen = vi.fn();
  const preview: PatternPreviewDto = {
    slots: [],
    outcome: {
      kind: "result",
      unmatched: 1,
      groups: [
        {
          key: "internal",
          label: "OPS",
          count: 2,
          repository: { owner: "org", name: "repo" },
          members: [
            {
              pullRequest: {
                host: "github.com",
                repository: { owner: "org", name: "repo" },
                number: 1,
              },
              title: { text: "OPS-1 Fix tests", ranges: [{ start: 0, end: 5 }] },
              reference: {
                repository: {
                  owner: { text: "org/", ranges: [] },
                  name: { text: "repo", ranges: [] },
                },
                number: { text: "#1", ranges: [] },
              },
              newActivity: false,
              muted: false,
              url: "https://github.com/org/repo/pull/1",
              viewerAuthored: false,
              sequence: null,
              actorLines: [],
              statusLine: null,
              summary: null,
              fadesAt: null,
              showReference: false,
              detailsMatched: false,
            },
          ],
        },
      ],
    },
  };
  const { container, rerender } = render(
    <PatternPreview onOpen={onOpen} preview={preview} dimmed={false} />,
  );
  const header = screen.getByRole("button", { name: "2 pull requests group under OPS org/repo" });
  expect(within(header).queryByRole("img")).toBeNull();
  expect(header.querySelector('[data-slot="tag"]')).toBeNull();
  const match = screen.getByText("OPS-1");
  expect(match.tagName).toBe("MARK");
  expect(match.parentElement?.textContent).toBe("OPS-1 Fix tests");
  screen.getByText("org/repo #1");
  expect(screen.queryByRole("button", { name: /^Details of/ })).toBeNull();
  fireEvent.pointerMove(header);
  expect(header.hasAttribute("data-selected")).toBe(true);
  fireEvent.pointerMove(match);
  expect(match.closest("[data-selected=true]")).toBeTruthy();
  expect(header.hasAttribute("data-selected")).toBe(false);
  fireEvent.click(match);
  expect(onOpen).toHaveBeenCalledWith("https://github.com/org/repo/pull/1");
  fireEvent.click(header);
  expect(screen.queryByText("OPS-1")).toBeNull();
  fireEvent.click(header);
  screen.getByText("1 pull request did not match");
  if (preview.outcome.kind !== "result") throw new Error("Expected preview groups");
  const group = preview.outcome.groups[0];
  group.repository = null;
  rerender(<PatternPreview onOpen={onOpen} preview={preview} dimmed={false} />);
  screen.getByRole("button", { name: "2 pull requests group under OPS" });
  group.count = 1;
  group.repository = group.members[0].pullRequest.repository;
  rerender(<PatternPreview onOpen={onOpen} preview={preview} dimmed />);
  screen.getByRole("button", { name: "1 pull request groups under OPS org/repo" });
  expect(container.firstElementChild?.getAttribute("data-dimmed")).toBe("true");
  screen.getByText("OPS-1");
});
test("empty results still count unmatched requests, rejected previews draw nothing", () => {
  const { container, rerender } = render(
    <PatternPreview
      onOpen={vi.fn()}
      preview={{ slots: [], outcome: { kind: "result", groups: [], unmatched: 3 } }}
      dimmed={false}
    />,
  );
  screen.getByText("No pull requests are grouped.");
  screen.getByText("3 pull requests did not match");
  rerender(
    <PatternPreview
      onOpen={vi.fn()}
      preview={{ slots: [], outcome: { kind: "rejected", error: { kind: "missingId" } } }}
      dimmed
    />,
  );
  expect(container.textContent).toBe("");
});
