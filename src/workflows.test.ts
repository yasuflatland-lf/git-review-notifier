// @vitest-environment node
// biome-ignore-all lint/suspicious/noTemplateCurlyInString: GitHub Actions expressions are literal YAML values.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { afterEach, beforeEach, describe, expect, test } from "vitest";
import { parse } from "yaml";

type Step = {
  id?: string;
  name: string;
  uses?: string;
  env?: Record<string, string>;
  with?: Record<string, unknown>;
  run?: string;
  if?: string;
};

function step(steps: Step[], name: string) {
  const found = steps.find(
    (s) => s.id === name || s.name === name || s.uses?.startsWith(`${name}@`),
  );
  if (!found) throw new Error(`Missing step ${name}`);
  return found;
}

const workflow = parse(readFileSync(".github/workflows/release.yml", "utf8"));
const setup = parse(readFileSync(".github/actions/setup-build/action.yml", "utf8"));
const { draft, release, upload } = workflow.jobs;
const archive = step(release.steps, "archive");

test("only newer runs of the same event and ref cancel an active run", () => {
  expect(workflow.concurrency).toEqual({
    group: "release-${{ github.event_name }}-${{ github.ref }}",
    "cancel-in-progress": true,
  });
});

test("only draft and upload can write to the repository", () => {
  expect(workflow.permissions).toEqual({ contents: "read" });
  const jobs: Record<string, { permissions?: { contents?: string } }> = workflow.jobs;
  expect(
    Object.keys(jobs)
      .filter((key) => jobs[key].permissions?.contents === "write")
      .sort(),
  ).toEqual(["draft", "upload"]);
  expect(release.needs).toBe("draft");
  for (const s of release.steps) {
    expect(s.env ?? {}).not.toHaveProperty("GITHUB_TOKEN");
    expect(s.env ?? {}).not.toHaveProperty("GH_TOKEN");
  }
  expect(upload.needs).toEqual(["draft", "release"]);
  expect(upload.if).toBe("github.event_name == 'push'");
  expect(upload.steps.map((s: Step) => s.uses?.split("@")[0])).toEqual([
    "actions/download-artifact",
    undefined,
  ]);
  expect(upload.steps[0].with).toEqual({ path: "bundles" });
});

test("builds save workflow artifacts and use the Tauri version for macOS archives", () => {
  const build = step(release.steps, "tauri-apps/tauri-action");
  expect(build.with).not.toHaveProperty("releaseId");
  expect(build.with).not.toHaveProperty("tagName");
  expect(build.with).toMatchObject({ uploadWorkflowArtifacts: true, uploadUpdaterJson: false });
  expect(build.id).toBe("build");
  expect(archive.env).toEqual({
    TARGET: "${{ matrix.target }}",
    VERSION: "${{ steps.build.outputs.appVersion }}",
  });
  expect(archive.if).toBe("runner.os == 'macOS'");
  const save = step(release.steps, "actions/upload-artifact");
  expect(save.if).toBe(archive.if);
  expect(save.with).toEqual({
    name: "darwin-${{ steps.archive.outputs.arch }}-app-tar",
    path: "${{ steps.archive.outputs.path }}",
    "if-no-files-found": "error",
  });
});

test("builds cache dependencies and Rust output by default", () => {
  const { build } = parse(readFileSync(".github/workflows/build.yml", "utf8")).jobs;
  expect(setup.inputs.cache.default).toBe("true");
  expect([undefined, "true"]).toContain(step(build.steps, "Set up the build").with?.cache);
  const cache = step(setup.runs.steps, "Swatinem/rust-cache");
  expect(cache.if).toBe("inputs.cache == 'true'");
  expect(cache.with?.["shared-key"]).toBe("${{ inputs.target }}");
  expect(cache.with).not.toHaveProperty("key");
  expect(step(setup.runs.steps, "actions/setup-node").with?.cache).toBe(
    "${{ inputs.cache == 'true' && 'pnpm' || '' }}",
  );
});

test("release runs restore no cache", () => {
  expect(step(release.steps, "Set up the build").with?.cache).toBe("false");
  const jobs: Record<string, { steps: Step[] }> = workflow.jobs;
  for (const job of Object.values(jobs)) {
    for (const s of job.steps) {
      expect(s.uses ?? "").not.toMatch(/^(actions\/cache|Swatinem\/rust-cache)[/@]/i);
    }
  }
});

describe.skipIf(process.platform === "win32")("release scripts", () => {
  const tag = "v1.2.3";
  const endpoint = "repos/owner/repo/releases";
  const notes = `release-notes/${tag}.md`;
  const notesStep = step(draft.steps, "Require release notes");
  const draftStep = step(draft.steps, "release");
  const uploadStep = step(upload.steps, "Upload bundles to the draft release");
  let cwd: string;

  beforeEach(() => {
    cwd = mkdtempSync(join(tmpdir(), "grn-release-"));
    writeFileSync(join(cwd, "output"), "");
    writeFileSync(join(cwd, "calls"), "");
    writeFileSync(
      join(cwd, "gh"),
      `#!/bin/bash
set -e
jq -cn --args -- '$ARGS.positional' "$@" >> calls
case "$1 $2" in
  "api $ENDPOINT") echo 42 ;;
  "api --paginate"|"api $ENDPOINT/42") echo "$RESPONSE" ;;
  "release upload") ;;
  *) exit 1 ;;
esac
`,
      { mode: 0o755 },
    );
  });

  afterEach(() => rmSync(cwd, { recursive: true, force: true }));

  function run(s: Step, response: unknown, env = {}) {
    if (!s.run) throw new Error(`Missing script for ${s.name}`);
    writeFileSync(join(cwd, "step.sh"), s.run);
    const result = spawnSync("bash", ["--noprofile", "--norc", "-eo", "pipefail", "step.sh"], {
      cwd,
      encoding: "utf8",
      env: {
        PATH: `${cwd}:${process.env.PATH}`,
        TAG: tag,
        GITHUB_REPOSITORY: "owner/repo",
        GITHUB_OUTPUT: join(cwd, "output"),
        RELEASE_ID: "42",
        ENDPOINT: endpoint,
        RESPONSE: JSON.stringify(response),
        ...env,
      },
    });
    if (result.error) throw result.error;
    const calls: string[][] = readFileSync(join(cwd, "calls"), "utf8")
      .split("\n")
      .filter(Boolean)
      .map((line) => JSON.parse(line));
    return {
      status: result.status,
      log: result.stdout + result.stderr,
      calls,
      output: readFileSync(join(cwd, "output"), "utf8"),
    };
  }

  const existing = { tag_name: tag, id: 42, draft: true };
  const lookup = ["api", "--paginate", "--slurp", `${endpoint}?per_page=100`];

  test("stops before the lookup if the tag has no release notes", () => {
    const result = run(notesStep, null);
    expect(result.status).toBe(1);
    expect(result.log).toContain(`::error::${notes} is missing`);
    expect(result.calls).toEqual([]);
    expect(draft.steps.indexOf(notesStep)).toBeLessThan(draft.steps.indexOf(draftStep));
  });

  test("continues if the tag has release notes", () => {
    file(notes);
    const result = run(notesStep, null);
    expect(result.status, result.log).toBe(0);
  });

  test("reuses a draft on a later page", () => {
    const result = run(draftStep, [[{ ...existing, tag_name: "v0", draft: false }], [existing]]);
    expect(result.status, result.log).toBe(0);
    expect(result.output).toBe("id=42\n");
    expect(result.calls).toEqual([lookup]);
  });

  test("creates a draft if the tag has no release", () => {
    const result = run(draftStep, [[]]);
    expect(result.status, result.log).toBe(0);
    expect(result.output).toBe("id=42\n");
    expect(result.calls).toEqual([
      lookup,
      [
        "api",
        endpoint,
        "-f",
        `tag_name=${tag}`,
        "-f",
        `name=${tag}`,
        "-F",
        "draft=true",
        "-F",
        `body=@${notes}`,
        "-F",
        "generate_release_notes=true",
        "--jq",
        ".id",
      ],
    ]);
  });

  test("rejects a published tag before building", () => {
    const result = run(draftStep, [[{ ...existing, draft: false }]]);
    expect(result.status).not.toBe(0);
    expect(result.log).toContain(`Release ${tag} is already published; use a new tag`);
    expect(result.calls).toEqual([lookup]);
  });

  test("reports both draft IDs in one annotation", () => {
    const result = run(draftStep, [[existing, { ...existing, id: 73 }]]);
    expect(result.status).toBe(1);
    expect(result.log).toMatch(/::error::.*v1\.2\.3.*42.*73.*Delete the extra drafts/);
    expect(result.output).toBe("");
  });

  function file(path: string) {
    mkdirSync(join(cwd, dirname(path)), { recursive: true });
    writeFileSync(join(cwd, path), "bundle");
    return path;
  }

  const readRelease = ["api", `${endpoint}/42`];
  const clean = { draft: true, assets: [] };
  const deb = "bundles/linux-amd64-deb/app.deb";
  const rawApp =
    "bundles/darwin-aarch64-app/git-review-notifier.app/Contents/MacOS/git-review-notifier";

  test("uploads the archive and single-file bundles without the raw app", () => {
    file(rawApp);
    const files = [
      file("bundles/darwin-aarch64-app-tar/git-review-notifier_1.2.3_aarch64.app.tar.gz"),
      file("bundles/darwin-aarch64-dmg/app.dmg"),
      file(deb),
      file("bundles/windows-x64-nsis/app setup.exe"),
    ];
    const result = run(uploadStep, clean);
    expect(result.status, result.log).toBe(0);
    expect(result.calls).toEqual([readRelease, ["release", "upload", tag, ...files, "--clobber"]]);
  });

  test("stops if the draft was published during the build", () => {
    file(deb);
    const result = run(uploadStep, { ...clean, draft: false });
    expect(result.status).toBe(1);
    expect(result.log).toContain(`::error::Release for ${tag} is already published; use a new tag`);
    expect(result.calls).toEqual([readRelease]);
  });

  test("names stale assets without changing the draft", () => {
    file(deb);
    const result = run(uploadStep, {
      draft: true,
      assets: [{ name: "old.deb" }, { name: "old.dmg" }],
    });
    expect(result.status).toBe(1);
    expect(result.log).toMatch(/::error::.*old\.deb.*old\.dmg.*Delete.*re-run the failed job/);
    expect(result.calls).toEqual([readRelease]);
  });

  test("replaces a previously uploaded bundle of the same name", () => {
    file(deb);
    const result = run(uploadStep, { draft: true, assets: [{ name: "app.deb" }] });
    expect(result.status, result.log).toBe(0);
    expect(result.calls).toEqual([readRelease, ["release", "upload", tag, deb, "--clobber"]]);
  });

  test("fails before contacting GitHub when there are no bundles", () => {
    file(rawApp);
    const result = run(uploadStep, clean);
    expect(result.status).toBe(1);
    expect(result.log).toContain("::error::No bundles");
    expect(result.calls).toEqual([]);
  });

  test.each([
    ["aarch64-apple-darwin", "aarch64"],
    ["x86_64-apple-darwin", "x64"],
  ])("renames the app archive for %s", (target, arch) => {
    const dir = `src-tauri/target/${target}/release/bundle/macos`;
    file(`${dir}/git-review-notifier.app.tar.gz`);
    const result = run(archive, null, { TARGET: target, VERSION: "1.2.3" });
    const path = `${dir}/git-review-notifier_1.2.3_${arch}.app.tar.gz`;
    expect(result.status, result.log).toBe(0);
    expect(result.output).toBe(`arch=${arch}\npath=${path}\n`);
    expect(readFileSync(join(cwd, path), "utf8")).toBe("bundle");
  });
});
