// @vitest-environment node
// biome-ignore-all lint/suspicious/noTemplateCurlyInString: GitHub Actions expressions are literal YAML values.
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { basename, dirname, join } from "node:path";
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

type Workflow = {
  permissions: Record<string, string>;
  jobs: Record<
    string,
    {
      needs?: string[];
      outputs?: Record<string, string>;
      strategy?: { matrix: { include: Record<string, string>[] } };
      permissions?: string | Record<string, string>;
      uses?: string;
      steps?: Step[];
    }
  >;
};

const directory = ".github/workflows";
const workflows: Record<string, Workflow> = Object.fromEntries(
  readdirSync(directory)
    .filter((file) => file.endsWith(".yml"))
    .map((file) => [basename(file, ".yml"), parse(readFileSync(join(directory, file), "utf8"))]),
);
const setup = parse(readFileSync(".github/actions/setup-build/action.yml", "utf8"));
const { draft, release, upload } = workflows.release.jobs as Record<
  "draft" | "release" | "upload",
  { steps: Step[] }
>;
const archive = step(release.steps, "archive");

test("only coverage uploads, Pages deploy and release publishers have write permissions", () => {
  const writers: string[] = [];
  for (const [name, workflow] of Object.entries(workflows)) {
    expect(workflow.permissions, name).toEqual({ contents: "read" });
    for (const [id, job] of Object.entries(workflow.jobs)) {
      if (
        job.permissions === "write-all" ||
        Object.values(job.permissions ?? {}).includes("write")
      ) {
        writers.push(`${name}/${id}`);
      }
    }
  }
  expect(writers.sort()).toEqual([
    "check/codecov",
    "check/sonarqube",
    "pages/deploy",
    "release/draft",
    "release/upload",
  ]);
  for (const job of ["codecov", "sonarqube"]) {
    expect(workflows.check.jobs[job].permissions).toEqual({
      contents: "read",
      "id-token": "write",
    });
  }
  expect(workflows.release.jobs.draft.permissions).toEqual({ contents: "write" });
  expect(workflows.release.jobs.upload.permissions).toEqual({ contents: "write" });
  expect(workflows.pages.jobs.deploy.permissions).toEqual({
    pages: "write",
    "id-token": "write",
  });
});

test("Codecov uses OIDC on main and same-repository pull requests without a stored token", () => {
  const { typescript, codecov } = workflows.check.jobs;
  expect(typescript.outputs?.use_oidc).toBe(
    "${{ github.event_name == 'push' || github.event.pull_request.head.repo.full_name == github.repository }}",
  );
  const upload = step(codecov.steps ?? [], "codecov/codecov-action");
  expect(upload.if).toBeUndefined();
  expect(upload.with?.use_oidc).toBe("${{ needs.typescript.outputs.use_oidc }}");
  expect(JSON.stringify(workflows.check)).not.toContain("CODECOV_TOKEN");
  expect(upload.with).not.toHaveProperty("token");
});

test("Codecov uploads each LCOV artifact with its own flag", () => {
  const { codecov } = workflows.check.jobs;
  expect(codecov.needs).toEqual(["typescript", "rust"]);
  expect(codecov.strategy?.matrix.include).toEqual([
    { artifact: "typescript-lcov", flag: "frontend" },
    { artifact: "rust-lcov", flag: "rust" },
  ]);
  const steps = codecov.steps ?? [];
  expect(step(steps, "actions/download-artifact").with).toEqual({
    name: "${{ matrix.artifact }}",
    path: "coverage",
  });
  expect(step(steps, "codecov/codecov-action").with).toMatchObject({
    files: "coverage/lcov.info",
    flags: "${{ matrix.flag }}",
    disable_search: true,
  });
});

test("only the scanner receives the short-lived SonarQube token", () => {
  const steps = workflows.check.jobs.sonarqube.steps ?? [];
  const auth = step(steps, "SonarSource/sonarqube-auth-action");
  const scan = step(steps, "SonarSource/sonarqube-scan-action");
  expect(auth.with?.["export-env"]).toBe(false);
  expect(scan.env?.SONAR_TOKEN).toBe("${{ steps.sonar.outputs.sonar-token }}");
  expect(auth.id).toBe("sonar");
  expect(steps.filter((s) => s.env?.SONAR_TOKEN)).toEqual([scan]);
});

test("release builds receive no GitHub token", () => {
  for (const s of release.steps) {
    expect(s.env ?? {}).not.toHaveProperty("GITHUB_TOKEN");
    expect(s.env ?? {}).not.toHaveProperty("GH_TOKEN");
  }
});

test("release runs restore no cache", () => {
  expect(step(release.steps, "Set up the build").with?.cache).toBe("false");
  for (const job of Object.values(workflows.release.jobs)) {
    for (const s of job.steps ?? []) {
      expect(s.uses ?? "").not.toMatch(/^(actions\/cache|Swatinem\/rust-cache)[/@]/i);
    }
  }
  expect(step(setup.runs.steps, "Swatinem/rust-cache").if).toBe("inputs.cache == 'true'");
  expect(step(setup.runs.steps, "actions/setup-node").with?.cache).toBe(
    "${{ inputs.cache == 'true' && 'pnpm' || '' }}",
  );
});

test("every action is pinned to a commit SHA", () => {
  const actions: { uses?: string }[] = [...setup.runs.steps];
  for (const workflow of Object.values(workflows)) {
    for (const job of Object.values(workflow.jobs)) {
      actions.push(job, ...(job.steps ?? []));
    }
  }
  for (const { uses } of actions) {
    if (uses !== undefined) expect(uses).toMatch(/^\.\/|@[0-9a-f]{40}$/);
  }
});

const tag = "v1.2.3";
const endpoint = "repos/owner/repo/releases";
let cwd: string;

beforeEach(() => {
  cwd = mkdtempSync(join(tmpdir(), "pr-nudger-workflow-"));
  writeFileSync(join(cwd, "output"), "");
  writeFileSync(join(cwd, "calls"), "");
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

describe.skipIf(process.platform === "win32")("release scripts", () => {
  const notes = `release-notes/${tag}.md`;
  const notesStep = step(draft.steps, "Require release notes");
  const draftStep = step(draft.steps, "release");
  const uploadStep = step(upload.steps, "Upload bundles to the draft release");

  beforeEach(() => {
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
  const rawApp = "bundles/darwin-aarch64-app/pr-nudger.app/Contents/MacOS/pr-nudger";

  test("uploads the archive and single-file bundles without the raw app", () => {
    file(rawApp);
    const files = [
      file("bundles/darwin-aarch64-app-tar/pr-nudger_1.2.3_aarch64.app.tar.gz"),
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
    file(`${dir}/pr-nudger.app.tar.gz`);
    const result = run(archive, null, { TARGET: target, VERSION: "1.2.3" });
    const path = `${dir}/pr-nudger_1.2.3_${arch}.app.tar.gz`;
    expect(result.status, result.log).toBe(0);
    expect(result.output).toBe(`arch=${arch}\npath=${path}\n`);
    expect(readFileSync(join(cwd, path), "utf8")).toBe("bundle");
  });
});

describe.skipIf(process.platform === "win32")("build change detection", () => {
  const { changes, result } = workflows.build.jobs;

  function detect(changed: string, event = "pull_request") {
    writeFileSync(
      join(cwd, "git"),
      `#!/bin/bash
set -e
jq -cn --args -- '$ARGS.positional' "$@" >> calls
printf '%s\\n' "$CHANGED"
`,
      { mode: 0o755 },
    );
    return run(step(changes?.steps ?? [], "detect"), null, { EVENT_NAME: event, CHANGED: changed });
  }

  test.each([
    "src-tauri/src/lib.rs",
    "src-tauri/crates/desktop/src/browser.rs",
    "src-tauri/crates/shell/src/panel_window.rs",
    "src-tauri/crates/infrastructure/src/credential_store.rs",
    "src-tauri/capabilities/default.json",
    "src-tauri/icons/icon.ico",
    "locales/en.json",
    ".github/workflows/build.yml",
    ".github/workflows/release.yml",
    ".github/actions/setup-build/action.yml",
    ".github/workflows/check.yml.orig",
    "src-tauri/Cargo.toml",
    "src-tauri/Cargo.lock",
    "src-tauri/.cargo/config.toml",
    "src-tauri/tauri.conf.json",
    "src-tauri/build.rs",
    "package.json",
    "pnpm-lock.yaml",
    "rust-toolchain.toml",
  ])("builds for a change to %s", (path) => {
    const detected = detect(path);
    expect(detected.status, detected.log).toBe(0);
    expect(detected.output).toBe("build=true\n");
    expect(detected.log).toContain(path);
  });

  test.each([
    ".github/workflows/check.yml",
    ".github/workflows/pages.yml",
    ".github/workflows/check.yml\n.github/workflows/pages.yml",
    "docs/engineering/ci.md",
    "src/main.tsx",
    "src-tauri/crates/domain/src/lib.rs",
    "src-tauri/crates/application/src/sync.rs",
    "src-tauri/crates/domain/Cargo.toml",
    "docs/package.json",
    "src-tauri/Cargo.toml.orig",
  ])("skips the build for a change to %s", (path) => {
    const detected = detect(path);
    expect(detected.status, detected.log).toBe(0);
    expect(detected.output).toBe("build=false\n");
  });

  test.each([
    "docs/index.md\nsrc-tauri/icons/32x32.png",
    ".github/workflows/check.yml\nsrc-tauri/icons/32x32.png",
    "src-tauri/icons/32x32.png\n.github/workflows/pages.yml",
  ])("builds when one of several changed files is OS-dependent: %s", (paths) => {
    const detected = detect(paths);
    expect(detected.status, detected.log).toBe(0);
    expect(detected.output).toBe("build=true\n");
  });

  test("asks git for both sides of a moved file", () => {
    expect(detect("src/main.tsx").calls).toEqual([
      ["diff", "--name-only", "--no-renames", "HEAD^1", "HEAD"],
    ]);
  });

  test("always builds on the schedule", () => {
    const detected = detect("", "schedule");
    expect(detected.status, detected.log).toBe(0);
    expect(detected.output).toBe("build=true\n");
    expect(detected.calls).toEqual([]);
  });

  test.each([
    ["success", "true", "success", 0],
    ["success", "false", "skipped", 0],
    ["success", "true", "failure", 1],
    ["success", "true", "cancelled", 1],
    ["success", "true", "skipped", 1],
    ["failure", "", "skipped", 1],
    ["cancelled", "", "skipped", 1],
  ])("reports the build result", (changesResult, wanted, buildResult, status) => {
    const report = run(step(result?.steps ?? [], "Report the build result"), null, {
      CHANGES_RESULT: changesResult,
      BUILD_WANTED: wanted,
      BUILD_RESULT: buildResult,
    });
    expect(report.status, report.log).toBe(status);
    if (status === 1) expect(report.log).toContain("::error::");
  });
});
