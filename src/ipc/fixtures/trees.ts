import type { ActorLineDto } from "../generated/ActorLineDto";
import type { AttentionCategoryDto } from "../generated/AttentionCategoryDto";
import type { DisplayTreeDto } from "../generated/DisplayTreeDto";
import type { EntryDto } from "../generated/EntryDto";
import type { MarkedTextDto } from "../generated/MarkedTextDto";
import type { RepositoryNameDto } from "../generated/RepositoryNameDto";
import type { RowDto } from "../generated/RowDto";
import type { SectionDto } from "../generated/SectionDto";
import type { SeriesProgressDto } from "../generated/SeriesProgressDto";
import type { ViewDto } from "../generated/ViewDto";

export const api = { owner: "acme", name: "api" };
export const platform = { owner: "acme", name: "platform" };
export const web = { owner: "acme", name: "web" };
export const legacy = { owner: "acme", name: "legacy-billing" };

export function marked(text: string, start?: number, end?: number): MarkedTextDto {
  return { text, ranges: start !== undefined && end !== undefined ? [{ start, end }] : [] };
}

function row(repository: RepositoryNameDto, number: number, title: string): RowDto {
  return {
    pullRequest: { host: "github.com", repository, number },
    title: marked(title),
    reference: {
      repository: { owner: marked(`${repository.owner}/`), name: marked(repository.name) },
      number: marked(`#${number}`),
    },
    newActivity: false,
    muted: false,
    viewerAuthored: [1412, 1415, 1398, 882, 1410].includes(number),
    url: `https://github.com/acme/${repository.name}/pull/${number}`,
    sequence: null,
    actorLines: [],
    statusLine: null,
    summary: null,
    fadesAt: null,
    showReference: false,
    detailsMatched: false,
  };
}

function single(row: RowDto): EntryDto {
  return { kind: "row", row };
}

function short(row: RowDto): RowDto {
  return { ...row, muted: false, reference: { repository: null, number: row.reference.number } };
}

function group(
  key: string,
  repository: RepositoryNameDto,
  count: number,
  rows: RowDto[],
  progress: SeriesProgressDto | null = null,
): EntryDto {
  return {
    kind: "group",
    group: { key, label: key, repository, count, rows, collapsed: false, progress },
  };
}

function category(
  category: AttentionCategoryDto,
  count: number,
  ...entries: EntryDto[]
): SectionDto {
  return { key: { kind: "category", category }, count, entries, collapsed: false, muted: false };
}

function repo(
  repository: RepositoryNameDto,
  count: number,
  muted: boolean,
  ...entries: EntryDto[]
): SectionDto {
  return { key: { kind: "repository", repository }, count, entries, collapsed: false, muted };
}

export function createTrees(now: number) {
  function actor(login: string) {
    return { login, avatarUrl: `https://github.com/${login}.png`, name: marked(login) };
  }
  function line(url: string, minutes: number, activity: ActorLineDto["activity"]): ActorLineDto {
    return { url, time: now - minutes * 60000, activity };
  }
  const fix = row(api, 1412, "Fix token refresh race");
  fix.newActivity = true;
  fix.actorLines = [
    line(`${fix.url}#pullrequestreview-2201`, 5, { kind: "changesRequested", by: actor("mika") }),
    line(`${fix.url}#discussion_r7741`, 18, {
      kind: "replied",
      by: actor("ken"),
      unansweredComments: 2,
      excerpt: '"Can this return null here?"',
    }),
  ];
  fix.summary = {
    blockers: [],
    signal: { kind: "changesRequested" },
    lead: marked("mika"),
    others: 1,
    time: fix.actorLines[0].time,
    url: fix.actorLines[0].url,
  };

  const failing = row(api, 1415, "Handle expired sessions");
  failing.statusLine = {
    url: `${failing.url}/checks?check_run=integration`,
    readiness: {
      kind: "blocked",
      blockers: [{ kind: "failedChecks", names: ["integration"], more: 0 }],
    },
  };
  failing.summary = {
    blockers: [],
    signal: { kind: "status", readiness: failing.statusLine.readiness },
    lead: null,
    others: 0,
    time: now - 20 * 60000,
    url: failing.statusLine.url,
  };

  function review(
    pr: RowDto,
    minutes: number,
    login: string,
    position: number,
    length: number | null,
  ) {
    pr.sequence = { position, length };
    pr.actorLines = [
      line(pr.url, minutes, { kind: "reviewRequested", by: actor(login), from: "me" }),
    ];
    pr.statusLine = {
      url: pr.url,
      readiness: { kind: "waiting", reasons: [{ kind: "moreApprovalsNeeded" }] },
    };
    pr.summary = {
      blockers: [],
      signal: { kind: "reviewRequested", from: "me" },
      lead: marked(login),
      others: 0,
      time: pr.actorLines[0].time,
      url: pr.url,
    };
    return pr;
  }
  const wire = review(row(platform, 903, "Wire retry into webhook sender"), 62, "sora", 3, 3);
  const policy = review(row(platform, 902, "Add retry policy type"), 63, "sora", 2, 3);
  const extract = review(row(platform, 901, "Extract backoff helper"), 64, "sora", 1, 3);
  const rotate = review(row(web, 77, "Rotate signing keys"), 300, "rin", 2, null);
  const registry = review(row(web, 76, "Add key registry"), 302, "rin", 1, null);
  for (const pr of [rotate, registry]) {
    pr.muted = true;
  }

  const ready = row(api, 1398, "Bump retry default to 3");
  ready.actorLines = [
    line(ready.url, 120, { kind: "approved", by: [actor("mika"), actor("ken")] }),
  ];
  ready.statusLine = {
    url: ready.url,
    readiness: { kind: "ready", nonRequiredCheckFailed: false },
  };
  ready.summary = {
    blockers: [],
    signal: { kind: "status", readiness: ready.statusLine.readiness },
    lead: marked("mika"),
    others: 1,
    time: ready.actorLines[0].time,
    url: ready.statusLine.url,
  };

  const blocked = row(platform, 882, "Add audit log export");
  blocked.actorLines = [line(blocked.url, 25, { kind: "approved", by: [actor("sora")] })];
  blocked.statusLine = {
    url: `${blocked.url}/checks?check_run=unit-test`,
    readiness: {
      kind: "blocked",
      blockers: [{ kind: "failedChecks", names: ["unit-test", "lint"], more: 0 }],
    },
  };
  blocked.summary = {
    blockers: [],
    signal: { kind: "status", readiness: blocked.statusLine.readiness },
    lead: null,
    others: 0,
    time: now - 20 * 60000,
    url: blocked.statusLine.url,
  };

  const waiting = row(api, 1410, "Tighten rate limit");
  const minutesPerDay = 24 * 60;
  waiting.actorLines = [
    line(waiting.url, 40 * minutesPerDay, { kind: "approved", by: [actor("mika")] }),
  ];
  waiting.fadesAt = now - 10 * minutesPerDay * 60000;
  waiting.statusLine = {
    url: waiting.url,
    readiness: { kind: "waiting", reasons: [{ kind: "moreApprovalsNeeded" }] },
  };
  waiting.summary = {
    blockers: [],
    signal: { kind: "status", readiness: waiting.statusLine.readiness },
    lead: null,
    others: 0,
    time: waiting.actorLines[0].time,
    url: waiting.statusLine.url,
  };

  const followUp = row(api, 1421, "Validate session tokens");
  followUp.newActivity = true;
  followUp.actorLines = [
    line(`${followUp.url}#discussion_r7750`, 15, {
      kind: "replied",
      by: actor("ken"),
      unansweredComments: 1,
      excerpt: '"Fixed. I added a test for expired tokens."',
    }),
  ];
  followUp.summary = {
    blockers: [],
    signal: { kind: "replied", unansweredComments: 1 },
    lead: marked("ken"),
    others: 0,
    time: followUp.actorLines[0].time,
    url: followUp.actorLines[0].url,
  };

  const team = row(api, 1420, "Update retry pipeline");
  team.newActivity = true;
  team.actorLines = [
    line(team.url, 200, { kind: "reviewRequested", by: actor("yuto"), from: "team" }),
  ];
  team.statusLine = { url: team.url, readiness: { kind: "ready", nonRequiredCheckFailed: false } };
  team.summary = {
    blockers: [],
    signal: { kind: "reviewRequested", from: "team" },
    lead: marked("yuto"),
    others: 0,
    time: team.actorLines[0].time,
    url: team.actorLines[0].url,
  };

  const plaProgress: SeriesProgressDto = { kind: "reviewed", done: 0, total: 3 };
  const opsProgress: SeriesProgressDto = { kind: "reviewed", done: 1, total: 3 };
  const trees: Record<ViewDto, DisplayTreeDto> = {
    forYou: {
      matchCount: null,
      watchingHasNewActivity: true,
      toDo: [
        category("respond", 2, single(fix), single(failing)),
        category("review", 3, group("PLA-482", platform, 3, [wire, policy, extract], plaProgress)),
        category("approved", 2, single(blocked), single(ready)),
      ],
      watching: [
        category("review", 2, group("OPS-17", web, 2, [rotate, registry], opsProgress)),
        category("approved", 1, single(waiting)),
        category("reviewFollowUp", 1, single(followUp)),
        category("teamRequest", 1, single(team)),
      ],
    },
    byRepository: {
      matchCount: null,
      watchingHasNewActivity: true,
      toDo: [
        repo(
          platform,
          4,
          false,
          single(short(blocked)),
          group("PLA-482", platform, 3, [short(wire), short(policy), short(extract)], plaProgress),
        ),
        repo(api, 3, false, single(short(fix)), single(short(failing)), single(short(ready))),
      ],
      watching: [
        repo(api, 3, false, single(short(followUp)), single(short(team)), single(short(waiting))),
        repo(web, 2, true, group("OPS-17", web, 2, [short(rotate), short(registry)], opsProgress)),
      ],
    },
  };
  const wireHit = { ...wire, title: marked(wire.title.text, 5, 10) };
  const policyHit = { ...policy, title: marked(policy.title.text, 4, 9) };
  const readyHit = { ...ready, title: marked(ready.title.text, 5, 10) };
  const teamHit = { ...team, title: marked(team.title.text, 7, 12) };
  const retry: Record<ViewDto, DisplayTreeDto> = {
    forYou: {
      matchCount: 4,
      watchingHasNewActivity: true,
      toDo: [
        category("review", 2, group("PLA-482", platform, 2, [wireHit, policyHit], plaProgress)),
        category("approved", 1, single(readyHit)),
      ],
      watching: [category("teamRequest", 1, single(teamHit))],
    },
    byRepository: {
      matchCount: 4,
      watchingHasNewActivity: true,
      toDo: [
        repo(
          platform,
          2,
          false,
          group("PLA-482", platform, 2, [short(wireHit), short(policyHit)], plaProgress),
        ),
        repo(api, 1, false, single(short(readyHit))),
      ],
      watching: [repo(api, 1, false, single(short(teamHit)))],
    },
  };
  const preview = { actorLines: [], statusLine: null, summary: null };
  return {
    trees,
    retry,
    pla: [
      { ...wire, ...preview, title: marked("PLA-482 3/3 Wire retry into webhook sender", 0, 11) },
      { ...policy, ...preview, title: marked("PLA-482 2/3 Add retry policy type", 0, 11) },
      { ...extract, ...preview, title: marked("PLA-482 1/3 Extract backoff helper", 0, 11) },
    ],
    ops: [
      { ...rotate, ...preview, title: marked("OPS-17 part 2 Rotate signing keys", 0, 13) },
      { ...registry, ...preview, title: marked("OPS-17 part 1 Add key registry", 0, 13) },
    ],
  };
}
