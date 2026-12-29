---
type: Architecture
title: Layers
description: How the DDD layered architecture divides the code, which way dependencies point, the ports, and the extension points.
tags: [architecture, ddd, layers, cohesion]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T07:39:33Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The app uses a DDD layered architecture. The design holds to three things the user asked for: organized value objects, functional cohesion, and shared components.[^design-session] [Toolchain](../engineering/toolchain.md) lists the tools.

# Layers and the direction of dependencies

There are four layers. Dependencies point inward only, and the domain layer knows about no other layer.

| Layer | Role | Language | May depend on |
|---|---|---|---|
| Presentation | Screens, the tray icon, windows, and the entry points the screens call | TypeScript, Rust | Application |
| Application | One procedure per trigger from the viewer or the clock. It declares ports for everything outside. | Rust | Domain |
| Domain | The rules and the [Value objects](../domain/value-objects.md). No input or output. | Rust | Nothing |
| Infrastructure | Implementations of the ports: GitHub, the credential store, OS notifications, files | Rust | Application, Domain |

Separate Rust crates enforce the boundaries at compile time. The domain crate depends on no Tauri, network, async runtime, or file library.

Sync and notification live in Rust because they must run while the panel is closed. The screens (TypeScript) only display.

# Directories

```
src-tauri/
  crates/
    domain/          domain layer
    application/     application layer
    infrastructure/  infrastructure layer
  src/               presentation layer (Rust side); wires the layers together at startup
src/                 presentation layer (TypeScript side)
  components/        shared components
    ui/              shadcn/ui parts, copied in by its command line tool
  features/
    panel/           panel
    settings/        settings
    onboarding/      login
  ipc/               typed wrappers for calls to and events from the Rust side
  tokens/            design tokens (the Tailwind theme)
locales/             message catalogs, one file per language, read by both sides
docs/                specification
```

[Shared components](../ui/components.md) defines what goes in `components/`. Types that cross between Rust and TypeScript are generated from the Rust definitions and are never written by hand a second time. The builder picks the generator.

# Functional cohesion

A module has one job. These rules keep it that way.

- The domain layer has one module per rule: [Attention rules](../domain/attention.md), [Merge readiness](../domain/merge-readiness.md), [Activity events](../domain/activity-events.md), [Grouping](../domain/grouping.md), and notification batching. Each specification document maps to one module.
- A rule is implemented in one place. The panel display and the settings preview call the same grouping function. TypeScript holds no copy of a rule.
- The application layer has one procedure per row of the table below. A procedure never serves two triggers.
- The infrastructure layer has one module per port.
- No module is named "common" or "utils". A module is named for its job.

# Application procedures

| Procedure | Trigger | What it does |
|---|---|---|
| Sync | The interval, a wake, "Refresh" | Fetches, derives events, sends notifications, updates the count and the display, saves the snapshot |
| Build the display | The panel opens, a sync finishes, settings change, the search query changes | Classifies, keeps the pull requests that match the query, groups and orders, and hands the display tree to the screen |
| Record that the panel was seen | The panel closes | Updates the reference time for new activity |
| Open a target | A click on a row or a notification | Opens the URL in the browser |
| Mute or unmute a repository | Settings | Updates the muted repositories |
| Change the language | Settings | Saves the preference and redraws every surface in the new language |
| Update patterns | Settings | Validates and saves |
| Preview a pattern | Typing in settings | Returns the result of applying it to the current snapshot. Saves nothing. |
| Start login, wait for completion | The login screen | Gets a code, waits for approval, stores the tokens |
| Log out | Settings | Deletes the tokens and the snapshot |
| Read and change settings | Settings | Reads and writes general settings and bot handling |

# Ports

The application layer declares these ports for everything outside the app. The infrastructure layer implements them, and the Rust side of the presentation layer wires them in at startup.

| Port | What it does | First implementation |
|---|---|---|
| Pull request source | Takes an account and returns a snapshot | GitHub GraphQL API |
| Authentication | Starts a login, waits for it, renews tokens | OAuth device flow, pasted token |
| Credential store | Saves, reads, and deletes tokens | The OS credential store |
| Snapshot store | Saves and loads the snapshot | A file in the app data directory |
| Settings store | Saves and loads settings | A file in the app config directory |
| Notifier | Sends a notification and reports the open target when it is clicked | OS notifications |
| Tray | Shows the count and state | The Tauri tray |
| Screen events | Sends the display tree and state changes to the screen | Tauri events |
| Browser | Opens a URL | The default browser |
| Clock | Returns the current time | The system clock |

The clock is a port so that tests can fix the time when they exercise rules that depend on it (absence, new activity).

# Passing data to the screen

The screen receives a display tree and draws it. The tree holds sections, groups, rows, actor lines, and status lines, with every value the copy needs and every open target. The screen does not compute category, count, order, merge readiness, or search matches. It sends the search query as the viewer types and receives a filtered tree with the matched ranges marked.

Relative times ("5m ago") are the one thing the screen produces. They change as time passes, and the screen can refresh them without a new tree.

# Extension points

The table lists what the first version leaves out and what the design does now to leave room for it.[^design-session]

| Later addition | Preparation in the first version |
|---|---|
| GitHub Enterprise | The host is a value object, `Host`, and every pull request reference includes it. API and authentication endpoints are derived from `Host`. Adding support means relaxing what `Host` accepts and adding a screen to enter a host. |
| Multiple accounts | Settings and snapshots are stored per account, and every port takes an account as an argument. Adding support means looping over accounts and adding a screen to add one. |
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

[^design-session]: User decisions from the design session
