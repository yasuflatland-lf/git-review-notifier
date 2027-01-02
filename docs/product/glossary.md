---
type: Glossary
title: Glossary
description: Terms shared by the screens, this specification, and the code.
tags: [product, ubiquitous-language]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T02:31:56Z" }
sources:
  - id: open-row-layout
    resource: Design session with the user (2027-01-02)
    title: User choice of the open row layout
  - id: issue-522
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/522
    title: "[5/6] Fade old rows in the panel"
  - id: fading
    resource: Design session with the user (2027-01-01)
    title: User decisions on fading of old rows
  - id: row-tags
    resource: Design session with the user (2027-01-01)
    title: User decisions on row tags and the short time
  - id: issue-481
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/481
    title: "[2/7] Store the dark appearance levels per account"
  - id: row-summary
    resource: Design session with the user (2027-01-01)
    title: Pull request summaries and details
  - id: issue-370
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/370
    title: Keep the viewer's answer when someone else rewrites their commits
  - id: issue-361
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/361
    title: Count only the viewer's own commits as their latest push
  - id: review-summaries
    resource: Design session with the user (2026-12-31)
    title: User decisions on review summaries, change requests and the viewer's latest push
  - id: issue-324
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/324
    title: Derive merge and close events and their notifications
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: issue-332
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/332
    title: Add the domain types, ports and panel state field for the update notice
  - id: issue-318
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/318
    title: Model review threads as a value object and store the viewer's latest review
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/322
    title: "Review follow-up, issue #322"
---

Screen copy, specification text, and code names all use the terms in these tables. The terms come from the design session.[^design-session] Add a term here before using it anywhere else. [Value objects](../domain/value-objects.md) defines the domain types, including the display tree. [Layers](../architecture/layers.md) describes the application procedure `SyncPullRequests`.

# People and places

| Term | Meaning | Code name |
|---|---|---|
| Viewer | The person logged in to the app | `Viewer` |
| Account | A host and a login name. The first version has one. | `Account` |
| Access scope | Which repositories the login can see: private ones included, or public only | `AccessScope` |
| Host | A GitHub host. The first version supports github.com only. | `Host` |
| Actor | A person or bot that did something on a pull request | `Actor` |
| Bot | An account GitHub identifies as a bot | `ActorKind::Bot` |
| Known bots | Bot logins seen during syncs and whether the viewer treats each like a human | `KnownBots` |

# Turn and category

| Term | Meaning | Code name |
|---|---|---|
| Your turn | The state of a pull request where the viewer acts next. The specification uses this term for what the design session also called "awaiting response". | `Attention` |
| Category | The kind of turn. One of the five below. | `AttentionCategory` |
| Reply or fix | The viewer's pull request has unanswered activity or a blocker before approval.[^issue-321] | `Respond` |
| Review | Someone else's pull request, with a review requested from the viewer personally | `Review` |
| Approved | The viewer's pull request has one or more approvals and no unanswered activity | `Approved` |
| Review follow-up | A reply awaits the viewer in a review thread they took part in on someone else's pull request.[^issue-322] | `ReviewFollowUp` |
| Team request | Someone else's pull request with at least one review request, no personal request for the viewer, and no review follow-up | `TeamRequest` |
| Badge count | The number on the tray icon: how many pull requests are counted | `BadgeCount` |
| Counted | Included in the badge count | The counted flag of `Attention` |
| Muted repository | A repository the viewer has switched notifications off for. Its pull requests are still shown. They are not counted. | `MutedRepositories` |
| Locale | The language tag the app uses for display | `Locale` |
| Shipped locales | The language tags available in the app | `ShippedLocales` |
| Language preference | The display language the viewer chose: match the system, or one language | `LanguagePreference` |
| Search query | The words the viewer uses to filter the panel or the Muted page | `SearchQuery` |

# Actions and merge readiness

| Term | Meaning | Code name |
|---|---|---|
| Action | What an actor did toward the viewer: requested a review, replied, requested changes, or approved | `Action` |
| Top-level comment | A comment in the pull request's conversation outside any review thread, including a review summary.[^review-summaries] | `Comment` in `top_level_comments` |
| Review summary | The text of a review submitted in the `COMMENTED` state (designer's call). | `Comment` in `top_level_comments` |
| Branch commit | A commit on a pull request, with its author and committer logins when linked, whether it was made on GitHub's site, whether it is a merge, and its commit time.[^issue-361] | `BranchCommit` |
| Viewer's latest push | The latest commit time among the viewer's own commits that count as an answer on their pull request. [Attention rules](../domain/attention.md#the-viewers-latest-push) define which commits count.[^issue-361] It never moves back while the app keeps the pull request.[^issue-370] | `latest_viewer_push` |
| Review thread | A discussion on a pull request that starts with a review comment and includes its replies.[^issue-318] | `ReviewThread` |
| Personal request | A review request addressed to the viewer by name | `ReviewRequestTarget::Me` |
| Merge readiness | Whether a pull request can be merged now: ready, blocked, or waiting | `MergeReadiness` |
| Blocker | A reason the pull request is blocked that the viewer can fix: a conflict, failed checks, or a branch behind its base | `Blocker` |
| Blocker before approval | A conflict or any failed check on a non-draft pull request without a standing approval.[^issue-321] | `early_blockers` |
| Wait reason | A reason the pull request cannot be merged that the viewer cannot fix: missing approvals, running checks, and so on | `WaitReason` |

# Fetching and notifying

| Term | Meaning | Code name |
|---|---|---|
| Discussion counts | The total comment count and the number of unresolved review threads seen during a sync (designer's call). | `DiscussionCounts` |
| Snapshot | The state of every open pull request involving the viewer, fetched at one moment | `Snapshot` |
| Departure | A pull request from the previous snapshot that was merged or closed, with the actor if known.[^issue-324] | `Departure` |
| Departure outcome | Whether a pull request was merged or closed without merging | `DepartureOutcome` |
| Ownership | Whether the viewer wrote a merged pull request, with the author when someone else wrote it | `Ownership` |
| Sync | One pass that fetches a snapshot and departures, compares the snapshots, and updates notifications and the display | `SyncPullRequests` |
| Event kind | Which action or change occurred, with its comment count, ownership, merge readiness or blocker when applicable | `EventKind` |
| Activity event | One action or state change derived from two snapshots and any departures | `ActivityEvent` |
| Update notice | The OS notification and panel banner for a newer stable version of the app.[^issue-332] | `AppVersion`, `UpdateState`, `NotificationContent::UpdateAvailable` |
| Notification | The content, icon and click target sent to the notifier | `Notification` |
| Notification content | The activity, change in merge readiness, review requests, departures, absence summary or available update to announce | `NotificationContent` |
| Notification icon | The symbol for an approval, a mergeable or merged pull request, a reply, other pull request activity or an available update | `NotificationIcon` |
| Notification target | What a click opens, either a browser destination or the panel | `NotificationTarget` |
| Open target | The URL the browser opens when the viewer clicks a notification or a row | `OpenTarget` |
| New-activity dot | A mark on a pull request that had an activity event since the viewer last closed the panel | The new-activity flag of `Row` |
| Absence summary | A notification that counts updates on open pull requests after an absence or counted pull requests on first sync | `AbsenceSummary` |

# Grouping

| Term | Meaning | Code name |
|---|---|---|
| Pattern | A rule that extracts a group key and a sequence number from a pull request title. The first version uses fill-in templates. | `PatternTemplate` |
| Group key | The name of a group, taken from the title by a pattern. Example: `PLA-482` | `GroupKey` |
| Sequence | The `2` and `3` in `2/3`. Used for ordering. | `Sequence` |
| Group | The pull requests in one section of one tab that share a group key | `Group` |
| Series progress | How many pull requests are done out of the total for the viewer's work on a [series](../domain/grouping.md#series-progress) | `SeriesProgress` |
| Progress kind | What counts as done for the viewer's own pull requests (no longer open) or for other people's (reviewed by the viewer) | `ProgressKind` |

# Panel and settings

| Term | Meaning | Code name |
|---|---|---|
| Tab | The list selected in the panel header | `PanelTab` |
| To do | The tab for counted pull requests | `DisplayTree::to_do` |
| Watching | The tab for other pull requests with a category | `DisplayTree::watching` |
| Update banner | The panel message that shows the available version and opens its release page | `PanelState.update`, `UpdateDto` |
| View | How the panel divides each tab into sections, either "For you" or "By repository" | `View` |
| Dark appearance | How light the background and the text are in dark appearance.[^issue-481] | `DarkAppearance` |
| Appearance level | A whole number from 0 to 100 for either the background or the text.[^issue-481] | `AppearanceLevel` |
| Fading | Whether old rows fade, and after how many days without activity.[^fading] | `Fading` |
| Fade days | The number of days without activity after which a row fades.[^fading] | `FadeDays` |
| Shortcut | The global key combination that opens or closes the panel | `Shortcut` |
| Collapse key | Identifies a section or a group within a section | `CollapseKey` |
| Collapse state | The sections and groups the viewer has collapsed | `CollapseState` |
| Display tree | The ordered sections for each tab, with a combined match count during search | `DisplayTree` |
| Section | A block of the panel under one heading: a category in one view, a repository in the other | `Section` |
| Section key | The category or repository that identifies a section | `SectionKey` |
| Entry | A single row or a group in a section | `Entry` |
| Row | One pull request in the panel | `Row` |
| Faded row | A row shown at lower contrast from its [fade time](../ui/panel.md#faded-rows) onward.[^issue-522] | `Row::fades_at` |
| Row summary | The action or status, any names, the time and the target for the row.[^row-summary] The time appears beside the title.[^row-tags] Only a closed row shows the tags below the title.[^open-row-layout] | `RowSummary` |
| Row signal | The action or status that supplies the summary label (designer's call). | `RowSignal` |
| Details | The reference, actor lines and any status line below the title of an open row.[^open-row-layout] | The reference, actor lines and status line of `Row` |
| Blocker mark | A red icon in the first tag when unanswered activity and blockers share a closed row.[^row-tags] | The blockers of `RowSummary` |
| Actor line | An actor and their action on a pull request | `ActorLine` |
| Status line | Merge readiness or blockers before approval, with the target of a click | `StatusLine` |
| Marked text | Text with the ranges matched by the search query | `MarkedText` |

[^issue-332]: Update notice, issue #332
[^design-session]: User decisions from the design session
[^issue-318]: Review thread and snapshot fields, issue #318
[^issue-321]: Blockers before approval, issue #321
[^issue-322]: Review follow-up, issue #322
[^issue-324]: Merge and close notifications, issue #324
[^review-summaries]: User decisions on review summaries, change requests and the viewer's latest push, 2026-12-31
[^issue-361]: Count only the viewer's own commits as their latest push, issue #361
[^issue-370]: Keep the viewer's answer when someone else rewrites their commits, issue #370

[^row-summary]: Design session with the user (2027-01-01)
[^issue-481]: Store the dark appearance levels per account, issue #481
[^row-tags]: Design session with the user (2027-01-01)
[^fading]: User decisions on fading of old rows, 2027-01-01
[^issue-522]: Fade old rows in the panel, issue #522
[^open-row-layout]: Design session with the user (2027-01-02)
