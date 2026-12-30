import { readdirSync, readFileSync } from "node:fs";

const features = "### What you can do";
const changes = [features, "### Fixes", "### What works differently"];
const required = ["## Summary", "### Downloads", "### Requirements"];
const order = ["## Summary", ...changes, "### Before you update", ...required.slice(1)];

export function releaseNoteProblems(file: string, text: string): string[] {
  const version = file.match(/^v(\d+\.\d+\.\d+(?:-[\w.-]+)?)\.md$/)?.[1];
  if (!version) return ["Name the file v<version>.md, after the release tag."];

  const problems: string[] = [];
  const sections: { heading: string; body: string[] }[] = [];
  for (const line of text.split(/\r?\n/)) {
    if (/^#+ /.test(line)) sections.push({ heading: line.trimEnd(), body: [] });
    else if (sections.length > 0) sections[sections.length - 1].body.push(line);
  }
  if (!/^\s*#/.test(text)) problems.push('Start with "## Summary".');

  const headings = sections.map(({ heading }) => heading);
  for (const heading of headings) {
    if (!order.includes(heading)) problems.push(`"${heading}" is not a release note section.`);
  }
  for (const heading of required) {
    if (!headings.includes(heading)) problems.push(`Add the section "${heading}".`);
  }
  if (!changes.some((heading) => headings.includes(heading))) {
    problems.push(`Add at least one of ${changes.map((heading) => `"${heading}"`).join(", ")}.`);
  }
  const places = headings.map((heading) => order.indexOf(heading)).filter((place) => place >= 0);
  if (places.some((place, index) => index > 0 && place <= places[index - 1])) {
    problems.push(`Use each section once, in this order: ${order.join(", ")}.`);
  }

  for (const { heading, body } of sections) {
    if (!body.some((line) => line.trim())) problems.push(`"${heading}" is empty.`);
    if (heading === features) {
      for (const line of body) {
        if (/^[-*] /.test(line) && !/^[-*] \*\*[^*]+\.\*\* \S/.test(line)) {
          problems.push(`Start each feature with a bold name and a period: ${line}`);
        }
      }
    } else if (body.some((line) => line.includes("**"))) {
      problems.push(`Use bold only for feature names, not in "${heading}".`);
    }
  }

  for (const [placeholder] of text.matchAll(/<!--|<(?!https?:)[^<>\n]+>/g)) {
    problems.push(`Replace or delete the placeholder or comment ${placeholder}`);
  }
  for (const [name] of text.matchAll(/git-review-notifier[_-]\d[^`\s|]*/g)) {
    const rest = name.slice("git-review-notifier_".length);
    if (!rest.startsWith(version) || !/^[_-]/.test(rest.slice(version.length))) {
      problems.push(`${name} is not a file of version ${version}.`);
    }
  }
  return problems;
}

if (import.meta.main) {
  for (const file of readdirSync("release-notes")) {
    if (file === "TEMPLATE.md") continue;
    for (const problem of releaseNoteProblems(
      file,
      readFileSync(`release-notes/${file}`, "utf8"),
    )) {
      console.error(`release-notes/${file}: ${problem}`);
      process.exitCode = 1;
    }
  }
}
