// @vitest-environment node
import { readdirSync, readFileSync } from "node:fs";
import { expect, test } from "vitest";
import { releaseNoteProblems } from "./check-release-notes";

const valid = `## Summary

This release adds search.

### What you can do

- **Search the panel.** Type any character to narrow the list.

### Fixes

- The panel closes when you click another window.

### Downloads

| System | File |
|---|---|
| macOS, Apple silicon | \`pr-nudger_1.2.3_aarch64.dmg\` |
| Linux, x86_64 | \`pr-nudger-1.2.3-1.x86_64.rpm\` |

### Requirements

- An account on github.com
`;
const problems = (text: string, file = "v1.2.3.md") => releaseNoteProblems(file, text);

test("accepts notes in the release format", () => {
  expect(problems(valid)).toEqual([]);
  expect(problems(valid.replaceAll("\n", "\r\n"))).toEqual([]);
});

test("the committed notes follow the format and the unedited template does not", () => {
  for (const file of readdirSync("release-notes").filter((name) => name !== "TEMPLATE.md")) {
    expect(problems(readFileSync(`release-notes/${file}`, "utf8"), file)).toEqual([]);
  }
  const template = readFileSync("release-notes/TEMPLATE.md", "utf8");
  expect(problems(template).join("\n")).toContain("placeholder");
});

test("the template passes once its placeholders are filled in", () => {
  const filled = readFileSync("release-notes/TEMPLATE.md", "utf8")
    .replace(/<!--[\s\S]*?-->\n*/g, "")
    .replaceAll("<version>", "1.2.3")
    .replace(/<[^>]+>/g, "Text");
  expect(problems(filled)).toEqual([]);
});

test.each(["1.2.3.md", "v1.2.md", "notes.md"])("rejects the file name %s", (file) => {
  expect(problems(valid, file)).toEqual([expect.stringContaining("v<version>.md")]);
});

test("still checks the versions of published installers", () => {
  const published = valid
    .replaceAll("pr-nudger", "git-review-notifier")
    .replaceAll("1.2.3", "0.7.0");
  expect(problems(published, "v0.7.0.md")).toEqual([]);
  expect(problems(published, "v0.6.0.md")).toHaveLength(2);
});

test("accepts a prerelease version", () => {
  expect(problems(valid.replaceAll("1.2.3", "1.2.3-rc.1"), "v1.2.3-rc.1.md")).toEqual([]);
});

test.each([
  ["text before Summary", `Hello\n\n${valid}`, "Start with"],
  ["an unknown section", valid.replace("### Fixes", "### Bug fixes"), '"### Bug fixes"'],
  ["a repeated section", valid.replace("### Fixes", "### What you can do"), "order"],
  ["the wrong level", valid.replace("### Fixes", "## Fixes"), '"## Fixes"'],
  ["no downloads", valid.replace(/### Downloads[\s\S]*?(?=### Req)/, ""), '"### Downloads"'],
  ["no requirements", valid.replace(/### Requirements[\s\S]*/, ""), '"### Requirements"'],
  ["no changes", valid.replace(/### What[\s\S]*?(?=### Down)/, ""), "at least one"],
  ["an empty section", valid.replace("- An account on github.com\n", ""), "empty"],
  ["an empty summary", valid.replace("This release adds search.\n", ""), "empty"],
  ["a feature with no name", valid.replace("**Search the panel.** ", ""), "bold name"],
  ["bold in another section", valid.replace("The panel", "**The panel**"), "bold"],
  ["a placeholder", valid.replace("adds search", "adds <feature>"), "placeholder"],
  ["a comment", valid.replace("### Fixes", "<!-- note -->\n\n### Fixes"), "placeholder"],
  ["another version's file", valid.replace("_1.2.3_", "_1.2.2_"), "1.2.2"],
])("rejects %s", (_, text, message) => {
  expect(problems(text).join("\n")).toContain(message);
});

test("rejects sections in the wrong order", () => {
  const [before, rest] = valid.split("### Downloads");
  const [downloads, requirements] = rest.split("### Requirements");
  const swapped = `${before}### Requirements${requirements}\n### Downloads${downloads}`;
  expect(problems(swapped).join("\n")).toContain("order");
});
