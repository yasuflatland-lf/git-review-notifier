---
type: UI Spec
title: Panel
description: The list that opens from the tray icon, with its two tabs, row layout, interactions, and states.
tags: [ui, panel, interaction]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T02:34:13Z" }
sources:
  - id: open-row-layout
    resource: Design session with the user (2027-01-02)
    title: User choice of the open row layout
  - id: issue-522
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/522
    title: "[5/6] Fade old rows in the panel"
  - id: updating-text
    resource: Design session with the user (2027-01-01)
    title: User decision on the updating text in the footer
  - id: sequence-alignment
    resource: Design session with the user (2027-01-01)
    title: Sequence alignment on the first title line
  - id: group-heading
    resource: Design session with the user (2027-01-01)
    title: Progress pie and count tag on group headings
  - id: row-tags
    resource: Design session with the user (2027-01-01)
    title: User decisions on row tags and the short time
  - id: row-summary
    resource: Design session with the user (2027-01-01)
    title: What a row summarizes and where it opens
  - id: issue-323
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/323
    title: Fetch the open pull requests the viewer reviewed
  - id: issue-321
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/321
    title: Show failed checks and conflicts on the viewer's pull requests before approval
  - id: panel-tabs
    resource: Design session with the user (2026-12-31)
    title: User decisions on panel tabs and the count
  - id: issue-337
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/337
    title: Show the update banner in the panel
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: issue-322
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/322
    title: "Review follow-up, issue #322"
  - id: review-follow-up
    resource: Design session with the user (2026-12-31)
    title: User decisions on review follow-up
---

The panel is a small list that opens when the viewer clicks the [Tray icon](tray-icon.md). The viewer reads who did what to them and opens the matching place in the browser. The panel makes no decisions. It draws the display tree it receives from the application layer. [Shared components](components.md) defines the parts.

# Layout

```
+------------------------------------------+
| [ To do 6 ] [ Watching • ]           (Q) |  tabs and search button
+------------------------------------------+
| Version 0.3.0 is available.   [Download] |  banner, when present
+------------------------------------------+
| v Reply or fix                         2 |
|  > Handle expired sessions          * 2m |  closed row
|    (x) (Replied 2) (ken)                 |  blocker first
|  v Fix token refresh race             5m |  open row
|    acme/api #1412 · yours                |  reference
|                                          |  8px gap
|    (KN) ken   Replied 2 "Can..."      5m |  newest actor line
|    (MK) mika  Changes requested      18m |
|    (x)  Checks failed: lint              |  status line
+------------------------------------------+
| v Review                               3 |
|  v (pie) PLA-482 (3 PRs)   acme/platform |  group heading
|    > 3/3 Add retry policy             1h |
|      (Review requested) (sora)           |
|      acme/platform #903                  |  same title
|    > 2/3 Add retry policy             1h |
|      (Review requested) (sora)           |
|      acme/platform #902                  |
|    v 1/3 Extract backoff helper       1h |
|      acme/platform #901                  |
|                                          |
|      (SO) sora  Review requested      1h |
|      (o)  Checks running                 |  review status
+------------------------------------------+
| v Approved                             1 |
|  v Bump retry default to 3            2h |
|    acme/api #1398 · yours                |
|                                          |
|    (MK)(KN) mika, ken  Approved       2h |
|    (v)  Ready to merge                   |  status line
+------------------------------------------+
| Updated 1m ago   Refresh ^R  Settings ^, |  footer
+------------------------------------------+
```

The panel is 377px wide. Its height follows the content up to 610px, and anything beyond that scrolls. [Visual style](visual-style.md) gives every size, the type scale, and how much emphasis each element gets.

The header holds the two tabs and the search button. The footer shows the update time, "Refresh" and "Settings".[^panel-tabs] The shortcuts read "⌘R" and "⌘," on macOS and "Ctrl+R" and "Ctrl+," elsewhere (designer's call).

# Tabs

The [attention rules](../domain/attention.md) decide which tab holds each pull request.[^panel-tabs]

- "To do" holds every counted pull request. The tab shows the badge count when it is above zero (designer's call).
- "Watching" holds every other pull request with a category. Each review follow-up has a row.[^review-follow-up] These rows appear under "Replies to your review". It also includes team requests, approved pull requests that are waiting, and pull requests in muted repositories. The tab shows a new-activity dot if any of its rows has one, even inside a collapsed section or group (designer's call).

A row moves between tabs when its counted flag changes. For example, an approved pull request waiting for its final approval moves to "To do" when it becomes ready to merge, unless its repository is muted.

The panel selects "To do" each time the window gains focus. It never saves the selected tab (designer's call).

# Sections

The viewer chooses "For you" or "By repository" under "Panel sections" in [General settings](settings.md). The app saves the view and applies it to each tab independently.

| | For you | By repository |
|---|---|---|
| Section | A category | A repository |
| Section order | Reply or fix, Review, Approved, Replies to your review, Team requests (designer's call) | Most rows first. Ties go to the most recent activity, then to the repository name in alphabetical order (designer's call). |
| Count in the heading | Pull requests in the category | Pull requests in the repository on this tab |
| Repository name on the row | Shown | Hidden, because the heading has it |

A section with no pull requests is not shown. Clicking a section heading collapses the section, and the collapsed state is saved. Sections with the same key share that state across tabs. Groups share it when both the section key and group key match.

Rows inside a section are ordered by most recent activity, newest at the top. The rule is the same in every section and in both views.[^design-session] Merge readiness does not change the order.

A group heading shows the chevron, the progress pie when available, the group key and a count tag such as "3 PRs". The pie is green for merged pull requests and blue for reviewed pull requests.[^group-heading] [Series progress](../domain/grouping.md#series-progress) defines when the pie appears and what it counts. The pie belongs to the heading button and has no separate click target or keyboard stop. The repository name appears at the right end of the heading only when all members share one. In the "For you" view a group can span repositories, and each row shows its own repository name either way.

A row's activity time is the latest time on its actor lines. If the row has no actor lines, use the pull request's last update (designer's call).

# Search

The header row ends with a search button, a magnifier icon. A click on it opens the search field, and the viewer narrows the list by typing. The user asked for search by text, for the field to stay out of sight until it is wanted, and approved the motion that opens it.[^design-session]

The field opens and closes like this.

- It opens in place. It grows leftward from the button until it fills the header row, and the tabs give way to it. The header keeps its height.
- Typing any character also opens the field, with that character already in it. So does Ctrl or Command with F.
- The open field shows the number of matches at its right end, followed by a close button where the search button was.
- Esc, the close button, and "Close search" each close the field and clear the query. A closed field always means an unfiltered list.
- While the field is open, the list shows "To do" sections followed by "Watching" sections, even before the viewer types. The match count covers both tabs. Closing search restores the selected tab (designer's call).
- The field also closes when the panel closes. A query left behind would hide pull requests the next time the panel opens.

When search opens, it remembers which rows are open. Closing search by any means restores each row to its earlier state.[^row-summary] If Up and Down opened each row as the viewer moved before search, they do so again after search closes. Changing or clearing the query leaves the viewer's choices in search intact (designer's call).

The field shows each edit immediately, even if an earlier query is still in flight. When an input method starts composing, the same input opens and keeps focus. The input method handles the keys until it commits the text. Only then does the panel send the query (designer's call).

A query matches like this.

- A pull request matches when every word of the query appears in its full title, its repository name, its number written as `#1412`, or a login on one of its actor lines (designer's call). Case is ignored. A group key is part of the title, so `PLA-482` finds the group.
- Search works in both views. Sections and groups with no match are hidden, and a section heading counts the matches.
- Collapsed sections and groups are shown expanded while the field holds a query. Clicking a heading during a search leaves it expanded and preserves its saved state (designer's call).
- Search holds a row open only when the details match and the closed row shows no match. While search holds it open, the triangle and Left leave its previous state intact. The panel remembers only the viewer's choices. When the match goes away, the row returns to the state the viewer chose during search (designer's call).
- The matched text is highlighted in the title, the reference, and the actor name.
- The panel highlights every occurrence of every query word. Highlights that overlap or touch join into one (designer's call).
- The query leaves the tray count and the "To do" badge unchanged.

Groups form before search. A group stays visible even when only one row matches. Only matching rows determine the order of rows, groups and sections. Repository sections still sort by the number of matches first (designer's call).

The match rule lives in the domain layer. The screen sends the query and receives a filtered display tree with the matched ranges marked, as [Layers](../architecture/layers.md) describes.

# Row

A row is one pull request.[^design-session] A closed row shows the full title if it contains a search highlight.[^row-summary] The title wraps as needed. Otherwise it stays on one line with an ellipsis if it does not fit (designer's call). The short time stays at the right end of the first title line. Only a closed row shows the summary tags. They sit on one line below the title, with the action or status before the people.[^row-tags][^open-row-layout] The following rules apply when space runs short (designer's call). The people tag shrinks first. In this tag, only the name shortens and the count of others stays whole. The action or status tag shrinks only if it cannot fit on its own. Each shortened label ends in an ellipsis. The blocker tag and the muted mark never shrink.

When two or more rows show the same title, each closed row shows its reference below the summary. The reference wraps as needed.[^row-summary] Compare the exact title text after removing the group pattern, without the sequence. Use the rows left after search, including rows under collapsed headings. Compare within each tab in "For you" and within each repository section of that tab in "By repository" (designer's call).

The triangle sits to the left of the first line of the title (designer's call). An open row shows the full title with the reference directly below it. The first actor line or status line starts 8px below the reference. These lines align with the title on the same soft background. The title button still names the action or status and any people while the tags are hidden.[^open-row-layout]

A closed row with a single title line and no reference is 60px tall (designer's call). The 21px title line and 20px tag row sit 3px apart, with 8px of padding above and below. A hairline starts 26px from the left edge between adjacent rows. It disappears when either row is selected or open.

| Element | Content | Shown when |
|---|---|---|
| Title | The pull request title. Inside a group, the text the pattern matched is left out, because the group heading and the sequence already show it. | Always |
| Summary | An action or status tag followed by a people tag when there is a name[^row-tags] | Only while closed[^open-row-layout] |
| Reference | Repository name and pull request number. The viewer's own pull requests add "yours". | Directly below the title when open, or below the tags when closed and the title repeats.[^open-row-layout] The repository name appears in the "For you" view only. |
| Sequence | Plain text before the title, such as `2/3`. It is centered on the first title line.[^sequence-alignment] | The row is in a group, or it stands alone and has a sequence |
| Actor line | The actor's avatar, name, action badge, excerpt, and time | In the details, newest first. "Actor lines" below says who gets a line. |
| Status line | [Merge readiness](../domain/merge-readiness.md) or blockers before approval | In the details of approved pull requests, personal and team requests, and blocked "Reply or fix" rows |
| Blocker mark | A red circle with an X in an icon-only tag before the action[^row-tags] | A closed "Reply or fix" row has both unanswered activity and blockers |
| New-activity dot | A dot just before the time on the first title line (designer's call) | An event arrived since the panel was last closed |
| Muted mark | A small bell with a stroke through it, after the tags when closed or beside the reference, outside its button, when open[^open-row-layout] | The repository is muted. In the "By repository" view the mark is on the section heading. |

Inside a group, the row title has no leading or trailing whitespace after the matched text is left out. If the match starts the title or follows whitespace, any whitespace just after the match is also left out. If nothing remains, the row shows the full title (designer's call).

# Row summary

The domain builds a summary for each panel row.[^row-summary] Rows in the settings preview have no summary. Unanswered activity or a review request takes priority over the status in the details (designer's call).

| Row | Label | Names | Time | Target |
|---|---|---|---|---|
| Ready status | "Ready to merge" | Approvers | Latest approval | Pull request |
| Blocked status | Blockers without check names | None | Last update | Status line target |
| Waiting status | Wait reasons | None | Last update | Pull request |
| Unanswered activity or review follow-up | "Changes requested" or "Replied" with the count | Person on the chosen line | Newest activity | Chosen line's target |
| Review or team request | "Review requested" or "Review requested from your team" | Author | Last update | Pull request |

A change request takes priority over a newer reply. Among lines with the same action, the newest wins (designer's call). The chosen line supplies the label, name and target. The first actor line supplies the time, even when it is a newer reply from someone else.[^row-summary]

When several people are involved, the summary names the person on the chosen line or the latest approver and counts everyone else, as in "mika +1". Only a ready status names approvers and uses the latest approval time. Blocked and waiting summaries show the pull request's last update.[^row-summary] A failed non-required check leaves the ready label unchanged.

A closed row with unanswered activity and blockers shows the blocker mark alone in the first tag.[^row-tags] Its label lists the short reasons, such as "Conflicts · Checks failed" (designer's call). Review requests and status summaries never add this mark.[^row-summary]

A highlight in the title, the summary name or a reference shown while closed keeps search from holding the row open. Otherwise a highlighted reference or actor name in the details holds it open. This includes approvers omitted from the summary (designer's call). In "By repository", the reference contains only the pull request number.

# Time

The title line and each actor line show the same short time format.[^row-tags] Read the table from top to bottom and use the first matching age. The footer keeps its own wording, such as "Updated 1m ago".

| Age, `now - then` | Text | English | Japanese |
|---|---|---|---|
| Under 1 minute, or negative | `t("time.now")` | now | 今 |
| Under 60 minutes | `t("time.short_minute", { count })`, whole minutes rounded down | 5m | 5分 |
| Under 24 hours | `t("time.short_hour", { count })`, whole hours rounded down | 2h | 2時間 |
| Under 180 days | `Intl.DateTimeFormat(locale, { month: "short", day: "numeric", timeZone })` | Dec 29 | 12月29日 |
| 180 days or more | `Intl.DateTimeFormat(locale, { year: "numeric", month: "short", timeZone })` | Jul 2026 | 2026年7月 |

A day is 24 hours of elapsed time. Dates use the system time zone unless a time zone is supplied. Each `<time>` element has a tooltip with the date and time to the minute on a 24-hour clock. In the details, hovering over the time shows the tooltip. On the title line, the row's click target covers the time, so no tooltip appears. Clicking there opens the row's target.

# Faded rows

When fading is on, a row fades once the configured number of days has elapsed since the time in its summary. Rust supplies the fade time. The panel compares it with the same clock it uses for the short time, even offline.[^issue-522] The default is 30 days (designer's call).

These cases determine when to use the [faded appearance](visual-style.md#faded-rows) (designer's call).

| Case | Result | Why |
|---|---|---|
| The row has a new-activity dot | The row looks normal. | A pull request can become ready to merge today even though the row shows an older approval. |
| The search field holds a query | All rows look normal. | Faint text makes highlighted matches harder to read. |
| The row is in a group | Each row fades independently. The heading never fades. | Rows can have different activity times. |
| The row has no summary, as in the settings preview | The row looks normal. | It shows no time. |
| The row is selected or open | The row looks normal until it is both closed and unselected. | The viewer is reading it. |

# Status line

The status line follows the actor lines. It names failed checks and includes the note about a failed non-required check when applicable. Its icon sits in the center of a 21px slot, 8px from the label, so the label starts in the same column as a single actor's name. The label uses primary text, and check names and notes use secondary text.[^open-row-layout] An "Approved" row, a personal review request and a team request each show the evaluated [merge readiness](../domain/merge-readiness.md), whether ready, blocked or waiting. A review follow-up has no status line.[^row-summary]

A "Reply or fix" row shows a status line only when blocked, even if someone has left unanswered activity.[^row-summary] Without a standing approval, use [blockers before approval](../domain/merge-readiness.md#blockers-before-approval).[^issue-321] With a standing approval, use only blockers from the evaluated merge readiness. When there is no unanswered activity, the row has no actor lines and the blockers provide the summary (designer's call).

# Actor lines

The avatar and name come before the action.[^open-row-layout] The action has a colored icon and a regular label in secondary text (designer's call).

Actor lines are built from the current snapshot. They do not depend on which events the app happened to observe, so the panel looks the same after a restart.

| Category | Who gets a line | Badge | Time |
|---|---|---|---|
| Reply or fix | Each person with unanswered activity. Standing approvals are not shown. | "Changes requested" when their change request is unanswered, otherwise "Replied" with the number of their unanswered comments | Their latest unanswered activity |
| Review | The pull request author | "Review requested" | The pull request's last update |
| Approved | All reviewers whose approvals stand, on one line | "Approved" | The latest approval |
| Review follow-up | Each person whose reply awaits the viewer[^issue-322] | "Replied" with the number of threads ending in a waiting reply from that person | Their latest unanswered reply |
| Team request | The pull request author | "Review requested from your team" | The pull request's last update |

A person with both an unanswered change request and unanswered comments gets one line with "Changes requested". Only "Replied" lines have an excerpt. Each shows the start of that person's latest unanswered comment, cut to fit one line.

In an "Approved" row, the avatars overlap. Names appear in order of approval, newest first. The line shows the time of the latest approval and opens that review (designer's call).

"Changes requested" opens the review even if a comment came later. "Replied" opens the latest unanswered comment. If that comment is a review summary, it opens the review (designer's call). Both kinds of review request open the pull request (designer's call).

The count in a "Replied" notification is different: it is the number of comments new in that sync. [Notifications](notifications.md) defines it.

# Opening a row

Click the triangle to show or hide the details. Several rows can stay open at once.[^row-summary] A sync keeps them open. The panel never saves which rows are open and closes them all each time the window gains focus (designer's call).

Outside search, Up and Down close the row the viewer leaves and open each row they reach, even across section and group headings. This starts when the viewer leaves an open row and stops when they close one with Left. Selecting an item with the pointer also stops it and leaves all open rows in place.

# What a click does

| Click target | Result |
|---|---|
| The triangle | Shows or hides the details unless search holds the row open |
| The title, time, summary, closed reference or empty space beside them | Opens the target in [Row summary](#row-summary) in the browser[^row-summary] |
| The reference below the open title | Opens the pull request in the browser |
| An actor line | Opens that person's comment or review in the browser[^design-session] |
| A status line with failed checks, even when there is also a conflict (designer's call) | Opens the first failed check, or the pull request's checks tab when the check's page is on another host |
| Any other status line | Opens the pull request |
| The search button | Opens the search field |
| The close button in the search field, or "Close search" | Closes the search field and clears the query |
| A section heading | Collapses or expands the section |
| A group heading | Collapses or expands the group |
| Refresh | Runs one sync |
| Settings | Opens the [Settings](settings.md) window |

The panel closes after it opens something in the browser. If the request fails, the panel stays open (designer's call). The panel also closes on a click outside it and on Esc. Losing window focus clears the search (designer's call).

The panel ignores repeated Enter events and further attempts to open a target while a request is pending. If the viewer reopens the panel, the earlier request cannot close it (designer's call).

# Keyboard

| Key | Result |
|---|---|
| The shortcut set in settings | Opens or closes the panel from any app |
| Any character | Opens the search field and types into it |
| Ctrl or Command with F | Opens the search field |
| Up, Down on a row, heading or banner button | Moves among those items, skipping details. Leaving an [open row](#opening-a-row) opens the next row reached. |
| Up, Down in the details | Moves among the reference, actor lines and status line. Stops at either end. |
| Up, Down while search is open | Moves through the banner button, headings, rows and all visible details without opening or closing rows (designer's call). |
| Enter | Opens the same target as a click on the selected row or detail. Activates the selected banner button. Does nothing on a heading (designer's call). |
| Tab or Shift+Tab | Switches tabs without moving focus. Does nothing while search is open (designer's call) |
| Right on a row | Opens the row. If it is already open, selects the reference. |
| Left in the details or on an open row | Returns to the row from its details. On the row itself, closes it. |
| Left, Right on a heading | Collapses or expands the selected section or group. |
| Right at the end of the query | With a row selected, opens it or selects its reference if already open (designer's call). |
| Left at the start of the query | Returns from a detail to its row. On a row, closes it unless search holds it open (designer's call). |
| Left, Right while search is open | The two actions above apply only with no modifier and no text selected. In all other cases, including on headings, the field handles the arrow key (designer's call). |
| Ctrl or Command with R | Refresh |
| Ctrl or Command with comma | Opens settings |
| Esc | Closes the search field when it is open. Otherwise closes the panel. |

When the panel opens, the search field is closed and the first row is selected. Up and Down move the selection whether the field is open or closed. Keyboard navigation scrolls the selected item into view. For an open row, this includes the whole card, even when Right has just opened it. Selecting a detail reveals only that detail. Pointer selection never scrolls the list (designer's call).

The pointer and keys move the same selection. A state update or tab change keeps the selection if the item is still visible. If closing search hides the selected detail, the panel selects its row when that row is visible. In other cases where the selection disappears, the panel selects the first visible pull request row as soon as one is available. Each time the window gains focus, selection starts again on that first row (designer's call).

The focused search input points to the selected item so a screen reader can follow the selection. If the viewer presses a key again before the app responds, the key acts on the last request (designer's call).

The keys work even if a button has focus. On the login screen, only Esc applies to the panel (designer's call).

# States

| State | Display |
|---|---|
| "To do" is empty | "Nothing needs you right now" and the time of the last update. The panel shows this message only after the first successful sync (designer's call). |
| "Watching" is empty | "Nothing to watch right now" and the time of the last update, only after the first successful sync (designer's call). |
| The query matches nothing in either tab | "No pull request matches" followed by the query, and a "Close search" button |
| First sync in progress | Three placeholder rows |
| Later sync in progress | The list stays. The footer shows a progress mark and "Updating..." in place of the update time, also after a failed fetch.[^updating-text] |
| Fetch failing | A banner at the top gives the reason and the fix in one line. The previous list stays, labeled "Last updated 12:04" except during a sync. |
| A newer version exists | A notice shows the version. "Download" opens the release page in the browser. The banner has no close button.[^issue-337] |
| A screen failed while drawing | A failure banner reads "This window couldn't be shown." with a "Reload" button, which loads the window again. The settings window shows the same banner (designer's call). |
| Not logged in | The [login screen](onboarding.md) replaces the list |
| Any fetched set reached its limit of 100[^issue-323] | A line at the end reads "Some older pull requests are not shown" |

The panel shows at most one banner between the header and the list.[^issue-337] It stays visible on either tab, even when the tab is empty. Up and Down can select the banner button on both tabs. Switching tabs keeps the button selected, and Enter activates it.

| Sync failure | Available update | Banner |
|---|---|---|
| Present | Either | Failure |
| Absent | Present | Update |
| Absent | Absent | None |

[First run and login](onboarding.md) defines the banner text. "Log in again" requests login with the access scope from settings. The banner and footer use the viewer's locale and a 24-hour clock for absolute times. Relative times update when the window gains focus, when a new panel state arrives and once a minute (designer's call).

# New-activity dot

A row gets the dot when an event arrived after the panel was last closed. The dots stay visible while the panel is open and clear when it closes. Clearing them on open would remove them before the viewer has seen which rows are new.

[^updating-text]: Design session with the user (2027-01-01)
[^sequence-alignment]: Design session with the user (2027-01-01)
[^group-heading]: Design session with the user (2027-01-01)
[^design-session]: User decisions from the design session
[^issue-321]: Blockers before approval, issue #321
[^panel-tabs]: User decisions on panel tabs and the count
[^issue-337]: Show the update banner in the panel, issue #337
[^issue-322]: Review follow-up, issue #322
[^review-follow-up]: User decisions on review follow-up
[^issue-323]: Fetch the open pull requests the viewer reviewed, issue #323
[^row-summary]: Design session with the user (2027-01-01)
[^row-tags]: Design session with the user (2027-01-01)
[^issue-522]: Fade old rows in the panel, issue #522
[^open-row-layout]: Design session with the user (2027-01-02)
