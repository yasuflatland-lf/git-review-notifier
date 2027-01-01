---
type: Architecture
title: Layers
description: How the DDD layered architecture divides the code, which way dependencies point, the ports, and the extension points.
tags: [architecture, ddd, layers, cohesion]
generated: { by: "codex/gpt-6", at: "2027-01-01T11:01:29Z" }
sources:
  - id: issue-523
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/523
    title: "[6/6] Add the fading setting to General settings"
  - id: issue-484
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/484
    title: "[5/7] Send the dark appearance levels to both windows"
  - id: issue-483
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/483
    title: User decisions on dark appearance and the two level scales (2027-01-01)
  - id: issue-419
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/419
    title: Split the GitHub adapter by responsibility
  - id: issue-418
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/418
    title: "[47/50] Route every command through one `AppState` path"
  - id: issue-417
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/417
    title: Make restoring the session an application procedure
  - id: issue-416
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/416
    title: "[45/50] Move the Rust presentation code that needs Tauri to its own crate"
  - id: issue-405
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/405
    title: Log through `tracing` in the application crate
  - id: issue-401
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/401
    title: "[30/50] Map access scopes to GitHub scope names in one place"
  - id: issue-396
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/396
    title: Move the departure cutoff and the sync failure policy into the domain
  - id: issue-379
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/379
    title: Move the network check behind a port
  - id: issue-324
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/324
    title: Derive merge and close events and their notifications
  - id: issue-323
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/323
    title: Fetch the open pull requests the viewer reviewed
  - id: issue-338
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/338
    title: Switch the update check on
  - id: issue-336
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/336
    title: Add the update check procedure and its schedule
  - id: issue-332
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/332
    title: Add the domain types, ports and panel state field for the update notice
  - id: issue-171
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/171
    title: Move the adapters that need Tauri to their own crate
  - id: issue-170
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/170
    title: Move the Rust presentation code that needs no Tauri to its own crate
  - id: issue-159
    resource: https://github.com/yasuflatland-lf/pr-nudger/issues/159
    title: Content security policy and a narrower capability for the screens
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The app uses a DDD layered architecture. The design holds to three things the user asked for: organized value objects, functional cohesion, and shared components.[^design-session] [Toolchain](../engineering/toolchain.md) lists the tools.

# Layers and the direction of dependencies

There are four layers. Dependencies point inward only, except at the composition root, and the domain layer knows about no other layer.

| Layer | Role | Language | May depend on |
|---|---|---|---|
| Presentation | Screens, the tray icon and menu, windows, screen entry points and the screen events adapter | TypeScript, Rust | Application. The screen events adapter also uses Domain types. The composition root depends on every crate. |
| Application | One procedure per trigger from the viewer, the clock or app startup.[^issue-417] It declares ports for everything outside. | Rust | Domain |
| Domain | The rules and the [Value objects](../domain/value-objects.md). No input or output. | Rust | Nothing |
| Infrastructure | Implementations of the ports except screen events: GitHub, the credential store, OS notifications, the tray, files. Also reads message catalogs. | Rust | Application, Domain |

Separate Rust crates enforce the boundaries at compile time. The infrastructure layer spans two crates. One holds adapters that need no Tauri, and the other holds adapters that need a Tauri app handle.[^issue-171] The domain crate depends on no Tauri, network, async runtime, or file library.

Sync and notification live in Rust because they must run while the panel is closed. The screens (TypeScript) only display.

# Crates

| Crate | Path | Depends on |
|---|---|---|
| `pr-nudger-domain` | `src-tauri/crates/domain` | Only `thiserror` and `url` |
| `pr-nudger-application` | `src-tauri/crates/application` | `pr-nudger-domain`, `async-trait`, `thiserror`, `tracing`. No async runtime.[^issue-405] |
| `pr-nudger-infrastructure` | `src-tauri/crates/infrastructure` | `pr-nudger-domain`, `pr-nudger-application` and any libraries the adapters need. No Tauri. |
| `pr-nudger-desktop` | `src-tauri/crates/desktop` | `pr-nudger-domain`, `pr-nudger-application`, `pr-nudger-infrastructure` and the libraries its adapters need, including Tauri |
| `pr-nudger-presentation` | `src-tauri/crates/presentation` | `pr-nudger-domain`, `pr-nudger-application`, `serde`, `tokio`, `async-trait`, `tracing`. No Tauri. |
| `pr-nudger-shell` | `src-tauri/crates/shell` | `pr-nudger-domain`, `pr-nudger-application`, `pr-nudger-presentation`, Tauri and the positioner plugin. No `pr-nudger-infrastructure` and no `pr-nudger-desktop`.[^issue-416] |
| `pr-nudger` | `src-tauri` | All other crates. It contains startup and the composition root.[^issue-416] |

The Tauri bundle identifier stays `app.git-review-notifier` so upgrades use the same settings and data directories (designer's call).

Ports are async traits in `pr_nudger_application::ports`. The clock is the only synchronous port.

Adapters that need Tauri receive an app handle and live in `pr-nudger-desktop`, with one exception. The screen events adapter lives in `pr-nudger-shell` and takes the screen's transfer types from `pr-nudger-presentation`.[^issue-416] The `pr-nudger-shell` crate builds the tray icon, its menu and the windows and handles their events.[^issue-416] The `pr-nudger-presentation` crate holds the transfer types, the session state holder with its sync and update runners, the tick loop, and the notification click handler.[^issue-170][^issue-418]

Neither `pr-nudger-domain` nor `pr-nudger-application` uses `serde`. The Rust transfer types for the screen live in `src-tauri/crates/presentation/src/ipc/`. `ts-rs` generates their TypeScript definitions in `src/ipc/generated/`. Transfer types for files and GitHub live in the adapter module that uses them.

# Directories

The composition root in `src-tauri/src/` connects `pr-nudger-shell` to the other crates.[^issue-416]

```
src-tauri/
  crates/
    domain/          domain layer
    application/     application layer
    infrastructure/  infrastructure layer, adapters that need no Tauri
    desktop/         infrastructure layer, adapters that need Tauri
    presentation/    Rust presentation code that needs no Tauri
      src/
        ipc/         screen transfer types
    shell/           Rust presentation code that needs Tauri
      src/
        ipc/         commands and screen events adapter
  src/               startup and composition root
src/                 presentation layer (TypeScript side)
  components/        shared components
    ui/              shadcn/ui parts, copied in by its command line tool
  features/
    panel/           panel
    settings/        settings
    onboarding/      login
  i18n/              message catalog reader
  ipc/               typed wrappers for calls to and events from the Rust side
    generated/       TypeScript transfer types
  testing/           sample rows and generators used only by tests
  tokens/            design tokens, the Tailwind theme and the functions that compute dark colors
locales/             shared message catalogs and language index
docs/                specification
```

[Shared components](../ui/components.md) defines what goes in `components/`.
[Dark appearance](../ui/visual-style.md#dark-appearance) defines the background and text scales that `tokens/` uses.[^issue-483]

# Functional cohesion

A module has one job. These rules keep it that way.

- The domain layer has one module per rule: [Attention rules](../domain/attention.md), [Merge readiness](../domain/merge-readiness.md), [Activity events](../domain/activity-events.md), [Grouping](../domain/grouping.md), notification batching, and the [update notice](update-check.md). Two modules implement the rules in [Sync strategy](sync-strategy.md). `departure` picks the missing pull requests to look up. `refresh` decides whether detail failures stop the sync and which entries the snapshot keeps.[^issue-396]
- A rule is implemented in one place. The panel display and the settings preview call the same grouping function. TypeScript holds no copy of a rule.
- The application layer has one procedure per row of the table below. A procedure never serves two triggers.
- The infrastructure layer has one module per port, with three exceptions. The screen events adapter lives in the presentation layer. The Rust catalog reader, `pr_nudger_infrastructure::messages`, implements no port. Two modules share the notifier port. `pr_nudger_infrastructure::notifier::text` builds the two lines of a notification, and `pr_nudger_desktop::notifier` sends them.[^issue-171] The GitHub adapter module has one submodule per [fetch step](sync-strategy.md#fetch-steps).[^issue-419]
- No module is named "common" or "utils". A module is named for its job.

# Application procedures

| Procedure | Trigger | What it does |
|---|---|---|
| Restore the session | The app starts | Loads the current account with its settings, tracked pull requests and access scope, and the update state. Applies saved settings to the OS and publishes the first display.[^issue-417] |
| Sync | The interval, a wake, "Refresh" | Fetches, derives events, sends notifications, updates the count and the display, saves the snapshot |
| Check for an update | The [update schedule](update-check.md#schedule) | Reads the latest version, remembers it, redraws the panel and calls Announce an update.[^issue-336] |
| Announce an update | A finished check, a completed login | Sends a notification if the viewer is logged in and the available version is newer than any announced so far. Remembers the version it announced.[^issue-336] |
| Build the display | The panel opens, a sync finishes, settings change, the search query changes | Classifies pull requests and checks which ones had activity detected by a sync since the panel last closed. Passes the results and query to Group and order, which forms groups before filtering and sorts the matching rows, groups and sections. Sends the display tree and the unfiltered badge count to the screen. |
| Switch the view | General settings | Saves the view and updates the panel and settings window |
| Collapse or expand | A section or group heading, or Left and Right while the search field is closed | Saves the collapse state and redraws |
| Record that the panel was seen | The panel closes | Updates the reference time for new activity and leaves a Done or failed login screen that the viewer saw |
| Open a target | A click on a row, or on a notification whose target is an `OpenTarget` | Opens only HTTPS URLs on the account's host (github.com while logged out) in the browser (designer's call) |
| List repositories for muting | The Muted page opens or its query changes | Returns the repositories listed in [Settings](../ui/settings.md), filtered by the query, with open pull request counts and matched ranges |
| Mute or unmute a repository | Settings | Updates the muted repositories |
| Change the language | Settings | Saves the preference and redraws every surface in the new language |
| Change the dark appearance | Settings | Saves the background and text levels and updates the panel and the settings window.[^issue-484] |
| Change fading | Settings | Saves whether old pull requests fade and after how many days, then updates the panel and the settings window.[^issue-523] |
| Update patterns | Settings | Validates and saves |
| Preview a pattern | Typing in settings | Returns the result of applying it to the current snapshot. Saves nothing. |
| List permission choices | The login screen opens | Returns each access scope with its GitHub scope name and token page, default first.[^issue-401] |
| Start login, wait for completion | The login screen | Gets a code, waits for approval, stores the tokens, and applies the account's saved settings to the OS |
| Log out | Settings | Deletes the tokens and the snapshot |
| Read and change settings | Settings | Reads and writes general settings and bot handling |

Rust presentation code calls a procedure only through the session state holder, which is the one place that locks the session.[^issue-418]

A procedure that waits for the network runs in three steps. It reads what it needs from the session, releases the session while it waits, then applies the result. A result that belongs to an account is applied only if the session still belongs to that account. A poll result is applied only while the login code it was made for is still the pending one.

When a notification's target is the panel, the composition root has the Rust presentation code show the panel.

# Ports

The application layer declares these ports for everything outside the app. Infrastructure implements all but screen events. Rust presentation code implements screen events and wires in all the adapters at startup.

| Port | Trait | What it does | First implementation |
|---|---|---|---|
| Latest version source | `LatestVersionSource` | Reads the latest stable version for the [update check](update-check.md).[^issue-332] | `latest.json` on the project site[^issue-338] |
| Update store | `UpdateStore` | Loads and saves the installation's `UpdateState` | A file in the app data directory (`update.json`)[^issue-338] |
| Pull request source | `PullRequestSource` | Takes an account, an access token and the previous snapshot if available. Returns a snapshot, departures in newest-first order and a flag indicating whether any of the three searches reached 100 pull requests.[^issue-323][^issue-324] | GitHub GraphQL API |
| Authentication | `Authentication` | Starts and polls a device login, checks tokens and renews credentials. Names the GitHub scope of an access scope and the page where the viewer creates a token with it.[^issue-401] | OAuth device flow, pasted token |
| Credential store | `CredentialStore` | Saves, loads and deletes credentials per account | The OS credential store |
| Snapshot store | `SnapshotStore` | Saves, loads and deletes tracked pull requests per account | A file in the app data directory |
| Settings store | `SettingsStore` | Saves and loads settings per account and keeps track of the current account | A file in the app config directory |
| Notifier | `Notifier` | Takes a `Notification` and a `Locale`, sends the notification and reports its `NotificationTarget` on click | OS notifications |
| Tray | `Tray` | Takes the tray state and a `Locale` and updates the icon, count and tooltip | The Tauri tray |
| Screen events | `ScreenEvents` | Sends panel and settings state changes to the screens | Tauri events |
| Browser | `Browser` | Opens an `OpenTarget` | The default browser |
| System languages | `SystemLanguages` | Returns the OS's preferred language tags in order | OS language preferences |
| Login item | `LoginItem` | Switches launch at login on or off | OS login items |
| Panel shortcut | `PanelShortcut` | Registers the account's saved shortcut, removes the registration when the account has none, and reports clashes or unsupported shortcuts | Global shortcut plugin |
| Clock | `Clock` | Returns the current time | The system clock |
| Network probe | `NetworkProbe` | Reports whether the computer has a usable IPv4 or IPv6 route | A UDP socket connected to a documentation address[^issue-379] |

The clock is a port so that tests can fix the time when they exercise rules that depend on it (absence, new activity).

# Passing data to the screen

The screen draws the display tree defined in [Value objects](../domain/value-objects.md). The tree holds separate section lists for "To do" and "Watching". Each contains groups, rows, actor lines, and status lines, with every value the copy needs and every open target. The selected tab is local to the screen. The screen does not compute category, count, order, merge readiness, or search matches. It sends the search query as the viewer types and receives a filtered tree with the matched ranges marked.

Both windows receive the viewer's dark appearance levels. Settings also receives the default levels for reset. When the viewer logs out, the panel receives the defaults.[^issue-484]

For a failed-checks blocker, the screen receives the names to show and the number of checks left out. The [merge readiness rule](../domain/merge-readiness.md#blockers) chooses which checks to name. The screen only formats the list.

Relative times ("5m" on title and actor lines, "Updated 1m ago" in the footer) change as time passes. The screen writes them itself and can refresh them without a new tree.

# What the screens may load and call

The content security policy for the panel and settings screens sets these limits (designer's call).

- Scripts, stylesheets and fonts may load only from the app bundle (`'self'`). The screens use system fonts and load no font files.
- Images may come from the bundle or `https://avatars.githubusercontent.com`. If an avatar fails to load, the row shows initials.
- The scroll area and select control in [Shared components](../ui/components.md) insert style elements at run time,[^issue-159] so the policy allows inline styles. It blocks inline scripts.
- The screens may connect only to Rust through `ipc:` or `http://ipc.localhost`. They make no requests to the GitHub API.

The screens may call the app's commands and start or stop listening for its events (designer's call). They have no other permissions, including access to windows, the tray, menus, paths or the URL opener. Rust opens a URL only after [`OpenTarget`](../domain/value-objects.md) accepts it.

The development policy also allows inline scripts, connections to the page's own origin and `ws://localhost:1420` so the Vite development server can reload modules (designer's call).

# Where text is produced

The domain and application layers pass values and a `Locale`. The TypeScript screens and the notifier and tray adapters turn those values into text using the message catalogs in [Languages](../ui/languages.md). Rust presentation code takes the tray menu labels from the same catalogs.

The domain chooses the `Headline` case, and the notifier text module maps each case to a catalog message.

The composition root loads the Rust catalog reader (`pr_nudger_infrastructure::messages`) and passes it to the notifier and tray adapters.[^issue-416] It gives `pr-nudger-shell` a `ShellText` backed by the same reader for the tray menu labels and settings window title.[^issue-416] It hands `ShippedLocales` to the application layer.

# Extension points

The table lists what the first version leaves out and what the design does now to leave room for it.[^design-session]

| Later addition | Preparation in the first version |
|---|---|
| GitHub Enterprise | The host is a value object, `Host`, and every pull request reference includes it. API and authentication endpoints are derived from `Host`. Adding support means relaxing what `Host` accepts and adding a screen to enter a host. |
| Multiple accounts | Settings and snapshots are stored per account, and account-specific ports take an account as an argument. Adding support means looping over accounts and adding a screen to add one. |
| Regular-expression patterns | A stored pattern has a kind field. Adding support means one more kind and its parser. |
| More login methods (reusing the `gh` CLI login, the viewer's own OAuth app) | A login method is a kind. Adding one means one more implementation of the authentication port. |

No screen or setting is built for these in the first version. The preparation is limited to the shape of types and arguments.

# Tests per layer

| Layer | How it is tested |
|---|---|
| Domain | Unit tests written as tables of input and expected output. The tables in the rule documents become the test tables. |
| Application | Tests with the ports replaced by test implementations and the clock fixed |
| Infrastructure | Tests that read saved GitHub responses. No real network calls. |
| Presentation (TypeScript) | Tests that pass display data to a component and check what it draws and how it reacts |

In any layer, a test can state a property that a rule or pure function must satisfy for every input. The test can generate inputs or list every input in a finite set. A property can replace example rows only if it states the whole rule. Keep rows that mirror a table in a rule document. Property tests follow the same limits as other tests in their layer, including a fixed clock and no real network calls.

[^issue-336]: Update check and schedule, issue #336
[^issue-332]: Update notice, issue #332
[^design-session]: User decisions from the design session
[^issue-159]: Content security policy and a narrower capability for the screens, issue #159
[^issue-170]: Move the Rust presentation code that needs no Tauri to its own crate, issue #170
[^issue-171]: Move the adapters that need Tauri to their own crate, issue #171
[^issue-323]: Fetch the open pull requests the viewer reviewed, issue #323
[^issue-338]: Switch the update check on, issue #338
[^issue-324]: Merge and close notifications, issue #324
[^issue-417]: Make restoring the session an application procedure, issue #417
[^issue-405]: Application logging, issue #405 (user decision, 2026-12-31)
[^issue-379]: Move the network check behind a port, issue #379
[^issue-396]: Move the departure cutoff and the sync failure policy into the domain, issue #396
[^issue-401]: User decision on access scopes, 2026-12-31, issue #401
[^issue-416]: Move the Rust presentation code that needs Tauri to its own crate, issue #416
[^issue-418]: Route every command through one `AppState` path, issue #418
[^issue-419]: Split the GitHub adapter by responsibility, issue #419
[^issue-483]: User decisions on dark appearance and the two level scales, issue #483, 2027-01-01
[^issue-484]: Send the dark appearance levels to both windows, issue #484
[^issue-523]: Add the fading setting to General settings, issue #523
