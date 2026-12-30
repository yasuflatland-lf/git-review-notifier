import assert from "node:assert/strict";
import { execFile } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test, { type TestContext } from "node:test";
import { promisify } from "node:util";
import { fetchRelease } from "../src/fetch-release.ts";
import release from "./fixtures/release.json" with { type: "json" };

const newer: typeof release = {
  ...JSON.parse(JSON.stringify(release).replaceAll("1.2.3", "1.10.0")),
  id: 789,
};
const event = { ...release, assets: [] };

function files(t: TestContext) {
  const dir = mkdtempSync(join(tmpdir(), "pages-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const file = join(dir, "latest.json");
  const output = join(dir, "output");
  writeFileSync(output, "");
  return { file, output };
}

function lookup(t: TestContext, responses: unknown[], expected: typeof release = event) {
  const { file, output } = files(t);
  const waits: number[] = [];
  let count = 0;
  const result = fetchRelease({
    expected,
    file,
    output,
    async request() {
      const next = responses[count++];
      assert.ok(next, "Unexpected request");
      if (next instanceof Error) throw next;
      return typeof next === "number" ? new Response(null, { status: next }) : Response.json(next);
    },
    async sleep(ms) {
      waits.push(ms);
    },
  });
  return {
    async published() {
      await result;
      assert.equal(readFileSync(output, "utf8"), "publish=true\n");
      assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), release);
      assert.equal(count, responses.length);
    },
    async stopped(error?: RegExp) {
      if (error) await assert.rejects(result, error);
      else await result;
      assert.equal(existsSync(file), false);
      assert.equal(readFileSync(output, "utf8"), error ? "" : "publish=false\n");
      assert.equal(count, responses.length);
    },
    waits,
  };
}

test("publishes the latest response even when the matching event has no assets", async (t) => {
  const run = lookup(t, [release]);
  await run.published();
  assert.deepEqual(run.waits, []);
});

test("waits through a 404 and an older release until the ID matches", async (t) => {
  const run = lookup(t, [404, { ...release, tag_name: "v1.2.2", id: 42 }, release]);
  await run.published();
  assert.deepEqual(run.waits, [15000, 15000]);
});

test("names both releases after six attempts", async (t) => {
  const run = lookup(t, Array(6).fill(release), newer);
  await run.stopped(/v1\.10\.0.*789.*v1\.2\.3.*123456/);
  assert.deepEqual(run.waits, Array(5).fill(15000));
});

test("skips a rerun superseded by a higher minor version", async (t) => {
  const run = lookup(t, [newer]);
  await run.stopped();
  assert.deepEqual(run.waits, []);
});

test("keeps superseded release details on one log line", async (t) => {
  const log = t.mock.method(console, "log", () => {});
  await lookup(t, [{ ...newer, id: "789\r\nextra" }]).stopped();
  assert.equal(log.mock.callCount(), 1);
  assert.doesNotMatch(log.mock.calls[0].arguments[0], /[\r\n]/);
});

for (const flag of ["draft", "prerelease"]) {
  test(`skips a ${flag} without contacting GitHub`, async (t) => {
    await lookup(t, [], { ...event, [flag]: true }).stopped();
  });
}

test("fails immediately on HTTP and network errors", async (t) => {
  for (const error of [503, new Error("offline")]) {
    const run = lookup(t, [error]);
    await run.stopped(/503|offline/);
    assert.deepEqual(run.waits, []);
  }
});

test("rejects a matching release with a missing installer", async (t) => {
  await lookup(t, [{ ...release, assets: release.assets.slice(1) }]).stopped(/silicon.*missing/);
});

test("CLI requires SITE_RELEASE_FILE even when given a path argument", async (t) => {
  const { file } = files(t);
  await assert.rejects(
    promisify(execFile)(
      process.execPath,
      [join(import.meta.dirname, "../src/fetch-release.ts"), file],
      {
        env: {},
      },
    ),
    /Missing SITE_RELEASE_FILE/,
  );
  assert.equal(existsSync(file), false);
});

test("CLI uses the repository, API, token and event only when applicable", async (t) => {
  const requests: unknown[] = [];
  let status = 200;
  const server = createServer((req, res) => {
    requests.push([req.url, req.headers.authorization]);
    res.writeHead(status).end(JSON.stringify(release));
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  t.after(() => {
    server.close();
  });
  const address = server.address();
  assert.ok(address && typeof address !== "string");
  for (const [name, code, payloadRelease] of [
    ["release", 200, event],
    ["release", 200, { ...event, prerelease: true }],
    ["push", 200],
    ["workflow_dispatch", 404],
  ] as const) {
    status = code;
    const { file, output } = files(t);
    const payload = `${file}.event`;
    if (payloadRelease) writeFileSync(payload, JSON.stringify({ release: payloadRelease }));
    const run = promisify(execFile)(
      process.execPath,
      [join(import.meta.dirname, "../src/fetch-release.ts")],
      {
        env: {
          GITHUB_REPOSITORY: "owner/project",
          GITHUB_API_URL: `http://127.0.0.1:${address.port}`,
          GH_TOKEN: "local-test",
          GITHUB_EVENT_NAME: name,
          GITHUB_EVENT_PATH: payload,
          GITHUB_OUTPUT: output,
          TMPDIR: tmpdir(),
          TEMP: tmpdir(),
          SITE_RELEASE_FILE: file,
        },
      },
    );
    if (payloadRelease?.prerelease) {
      await run;
      assert.equal(readFileSync(output, "utf8"), "publish=false\n");
      assert.equal(existsSync(file), false);
    } else if (status === 200) {
      await run;
      assert.equal(readFileSync(output, "utf8"), "publish=true\n");
      assert.deepEqual(JSON.parse(readFileSync(file, "utf8")), release);
    } else {
      await assert.rejects(run, /HTTP 404/);
      assert.equal(existsSync(file), false);
      assert.equal(readFileSync(output, "utf8"), "");
    }
  }
  assert.deepEqual(
    requests,
    Array(3).fill(["/repos/owner/project/releases/latest", "Bearer local-test"]),
  );
});
