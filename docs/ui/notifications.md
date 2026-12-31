---
type: UI Spec
title: Notifications
description: OS notification text, batching, and what a click does.
tags: [ui, notification, interaction]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T07:49:25Z" }
sources:
  - id: issue-324
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/324
    title: Derive merge and close events and their notifications
  - id: merge-notifications
    resource: Design session with the user (2026-12-31)
    title: User decisions on merge notifications
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: issue-332
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/332
    title: Add the domain types, ports and panel state field for the update notice
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/322
    title: "Review follow-up, issue #322"
  - id: review-follow-up
    resource: Design session with the user (2026-12-31)
    title: User decisions on review follow-up
---

Pull request notifications report [Activity events](../domain/activity-events.md) through the OS. They exist so that the viewer notices replies, change requests, approvals, and a mergeable state without opening the site.[^design-session]

Activity in either "To do" or "Watching" can trigger a notification. A new reply in "Replies to your review" triggers a notification.[^review-follow-up] It uses the same "Replied" text as a comment on the viewer's own pull request. The number counts new replies in this sync.[^issue-322]

The app announces merges on the viewer's own pull requests, even those without a row, and on other people's pull requests listed under "Review" or "Review follow-up". A merged pull request has no row.[^merge-notifications] A close without a merge triggers a notification only for the viewer's own pull request (designer's call).

# Text

Every notification has two lines. For a single pull request, the first names the action or state change. The second gives the title, followed by the repository and pull request number for a merge or close. For other activity, it may add the repository, comment count or merge readiness.

Batched review requests name the requester and then give the count and scope. More departures and absence summaries give a count and invite the viewer to open the list. The [update check](../architecture/update-check.md) announces the new version on the first line and prompts the viewer to open the download page on the second.[^issue-332]

| Event | First line | Second line |
|---|---|---|
| Review requested | sora requested your review | Extract backoff helper · acme/platform |
| Replied | ken replied | Fix token refresh race · 2 comments |
| Changes requested | mika requested changes | Fix token refresh race · 8 comments |
| Approved, ready | mika approved | Bump retry default to 3 · Ready to merge |
| Approved, blocked | sora approved | Add audit log export · Checks failed: unit-test, lint |
| Approved, waiting | mika approved | Tighten rate limit · Needs more approvals |
| Became mergeable | Ready to merge | Add audit log export |
| Became blocked before approval[^issue-321] | Checks failed | Add audit log export · Checks failed: unit-test, lint |
| Became blocked before approval | Conflicts | Rename billing module · Conflicts |
| Became blocked in "Approved" | No longer mergeable | Rename billing module · Conflicts |
| Merged by a person | mika merged your pull request | Bump retry default to 3 · acme/api #1398 |
| Merged by a bot or unknown actor | Your pull request was merged | Bump retry default to 3 · acme/api #1398 |
| Another person's pull request merged | ken's pull request was merged | Rotate signing keys · acme/infra #77 |
| Closed by a person | ken closed your pull request | Rename billing module · acme/api #1377 |
| Closed by a bot or unknown actor | Your pull request was closed | Rename billing module · acme/api #1377 |
| More departures | 3 more pull requests were merged or closed | Click to open the list |
| Absence summary | 6 updates while you were away | Click to open the list |
| Update available | Version 0.3.0 is available | Click to open the download page |

For a merge on another person's pull request, the first line names the author. Individual merge and close notifications include the repository and pull request number so the viewer can identify the pull request after its row disappears (designer's call).

An approval notification is sent for each approval.[^design-session] Its second line carries the [Merge readiness](../domain/merge-readiness.md) text, so the notification alone tells the viewer whether they can merge.

# Icon

The icon tells the kind of notification before the text is read.[^design-session]

| Notification | Icon |
|---|---|
| Approved | The check circle on green. The user supplied the drawing, kept as [check-circle.svg](assets/check-circle.svg). |
| Became mergeable | The pull request mark on green |
| Merged | The pull request mark on green (designer's call) |
| Replied | The reply arrow on blue. The user supplied the drawing, kept as [reply.svg](assets/reply.svg). |
| Update available, review requested, changes requested, became blocked, closed, more departures or absence summary | The pull request mark on blue |

The user chose all three. An approval is green whatever the merge readiness, and the second line of the notification says when something still blocks the merge. A notification that batches several events takes the icon of the heaviest one, in the order given under "Batching".

Whether each OS lets one notification carry its own icon is unconfirmed. [Open questions](../product/open-questions.md) tracks it.

# Batching

Events from one sync are combined into one notification per pull request. A burst of notifications for the same pull request is what makes people switch notifications off. Review requests are also combined per person, so a bot that opens many pull requests at once produces one notification.

| Case | Notification |
|---|---|
| One event on a pull request | As in the table above |
| Several events from one person on a pull request | Pick the heaviest. From heaviest: changes requested, approved, replied. |
| Events from several people on a pull request | The first line lists them: "mika requested changes, ken replied". With three or more people it reads "mika and 2 others". |
| Review requested by one person on several pull requests at once | One notification. The first line is "sora requested your review". The second line is "3 pull requests in PLA-482 · acme/platform" when all of them are in one group, "4 pull requests · acme/platform" when they share a repository, and "4 pull requests in 2 repositories" otherwise.[^design-session] |
| Merge or close | Replaces every other notification for that pull request.[^issue-324] |
| Absence summary | Sent first when the count is positive. Merges and closes stay separate and do not count toward the summary (designer's call). |
| Update available | Sent alone. Muted repositories, bot settings and the absence summary have no effect on it. |

The app drops muted repositories first. In each sync it sends up to five individual merge and close notifications in the order supplied, newest first. One more notification gives the number left over. The same limit applies after an absence (designer's call).

A review request ranks below a reply (designer's call). Actions are listed heaviest first, and equal ones by event time, earliest first, then by input order (designer's call). The second line follows the heaviest action (designer's call). When that action is an approval, the first approval in this order supplies the merge readiness (designer's call). When it is a reply or a change request, the comment count is the total over the people whose heaviest action is that one (designer's call).

A state change on a pull request where someone also acted adds nothing to the first line, but it still counts for the order of notifications and for what a click opens (designer's call). When there are only state changes, a new mergeable state is reported as such, and several new blockers are reduced to the first one in [merge readiness](../domain/merge-readiness.md) order (designer's call).

# What a click opens

| Notification | Opens |
|---|---|
| One event | That event's open target[^design-session] |
| Several events on one pull request | The target of the earliest event that points at a comment or a review, and the pull request when none does |
| Review requests on several pull requests | The panel |
| Merge or close | The pull request page |
| More departures or absence summary | The panel |
| Update available | The release page for that version on github.com |

For a "Replied" event, the open target is the review when the commenter's oldest new comment is a review summary (designer's call).

Whether a click on a notification can be detected has to be confirmed with a prototype on each OS. Where it cannot, the notification only informs and the viewer opens things from the panel. [Open questions](../product/open-questions.md) tracks this.

# What stays silent

- Bot comments, unless the viewer has switched the bot on.[^design-session]
- Team review requests.[^design-session]
- Events in muted repositories.[^design-session] Any remaining row in the panel still gets its new-activity dot. An absence summary leaves these events out of its number.
- The viewer's own actions.

# OS settings

Do Not Disturb and Focus modes follow the OS. The app has no quiet hours of its own, and it uses the default OS notification sound.

How long a notification stays on screen and whether it remains in the notification center are left to the OS. The app does not withdraw notifications.

[^issue-332]: Update notice, issue #332
[^design-session]: User decisions from the design session
[^issue-321]: Blockers before approval, issue #321
[^issue-322]: Review follow-up, issue #322
[^review-follow-up]: User decisions on review follow-up
[^issue-324]: Merge and close notifications, issue #324
[^merge-notifications]: User decisions on merge notifications
