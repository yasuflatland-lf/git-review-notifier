<div align="center">

<img src="src-tauri/icons/icon.svg" width="128" height="128" alt="git-review-notifier logo">

# git-review-notifier

[![CI](https://img.shields.io/github/actions/workflow/status/yasuflatland-lf/git-review-notifier/check.yml?branch=main&label=CI&logo=github)](https://github.com/yasuflatland-lf/git-review-notifier/actions/workflows/check.yml)
[![build](https://img.shields.io/github/actions/workflow/status/yasuflatland-lf/git-review-notifier/build.yml?branch=main&label=build&logo=github)](https://github.com/yasuflatland-lf/git-review-notifier/actions/workflows/build.yml)
[![coverage](https://img.shields.io/codecov/c/github/yasuflatland-lf/git-review-notifier/main?label=coverage&logo=codecov)](https://codecov.io/gh/yasuflatland-lf/git-review-notifier)
[![quality gate](https://img.shields.io/sonar/quality_gate/yasuflatland-lf_git-review-notifier/main?server=https%3A%2F%2Fsonarcloud.io&label=quality%20gate&logo=sonarqubecloud)](https://sonarcloud.io/summary/new_code?id=yasuflatland-lf_git-review-notifier)
[![renovate](https://img.shields.io/badge/renovate-enabled-brightgreen?logo=renovate&logoColor=white)](https://github.com/yasuflatland-lf/git-review-notifier/issues/78)
[![downloads@all](https://img.shields.io/github/downloads/yasuflatland-lf/git-review-notifier/total?label=downloads@all&logo=github)](https://github.com/yasuflatland-lf/git-review-notifier/releases)
[![downloads@latest](https://img.shields.io/github/downloads/yasuflatland-lf/git-review-notifier/latest/total?logo=github)](https://github.com/yasuflatland-lf/git-review-notifier/releases/latest)
[![release](https://img.shields.io/github/v/release/yasuflatland-lf/git-review-notifier?logo=github)](https://github.com/yasuflatland-lf/git-review-notifier/releases/latest)

</div>

The number in your tray is how many GitHub pull requests are waiting for you. No number means you have nothing to do.

git-review-notifier is a desktop tray app for macOS, Windows, and Linux. It watches the pull requests you opened and the ones you were asked to review, and shows who did what and what you need to do next.

<p>
  <img src="docs/screenshots/panel.png" width="49%" alt="The panel in light mode, with one pull request to fix, two groups of review requests, and approved pull requests that show why they cannot merge yet">
  <img src="docs/screenshots/panel-dark.png" width="49%" alt="The same panel in dark mode, with one pull request to fix, two groups of review requests, and approved pull requests that show why they cannot merge yet">
</p>

<img src="docs/screenshots/notifications.png" width="520" alt="A menu bar bell with a count of 4, and below it four notifications: a review request, a reply, an approval, and a pull request that became ready to merge">

An illustration of the app's notifications with sample data. Your operating system draws the real ones, so they look different on each system.

## Why use it

I often work across several repositories on a single project. Every GitHub notification app I tried grouped activity by repository, so I had to piece together what was happening on the same ticket.

I put the ticket number in my issue and pull request titles. If a ticket takes three PRs, I label them `PLA-123 1/3`, `PLA-123 2/3`, and `PLA-123 3/3` to show the order for implementing and merging the changes. I couldn't find an app that would group PRs by ticket and sort them by sequence number.

I wanted to get all my review requests in one place, regardless of the repository. For PRs I opened, I wanted a heads-up when someone finished a review and again when the PR merged.

## Getting started

1. Download the file for your system from the [latest release](https://github.com/yasuflatland-lf/git-review-notifier/releases/latest). The release notes list which file is for which system.
2. Install and open the app. The builds are not signed, so your OS may stop it the first time.
   - On macOS, copy the app to Applications, then run `xattr -dr com.apple.quarantine /Applications/git-review-notifier.app`.
   - On Windows, if SmartScreen blocks the installer, choose "More info", then "Run anyway".
   - On Linux, if you use the AppImage, make it executable before you start it.
3. Open the panel from the tray icon and choose "Log in with a token". "Create a token on GitHub" opens the token page with the right scope filled in. Paste the token into the app.

The token must be a classic personal access token with the `repo` scope, or `public_repo` for public repositories only. GitHub has no read-only version of `repo`, so the token can also write, but the app only reads. It keeps the token in your OS credential store.

"Log in with GitHub" needs a build with an OAuth app's client ID in the `GRN_OAUTH_CLIENT_ID` environment variable. The release builds have one. [GitHub integration](docs/architecture/github-integration.md) covers both ways to log in.

## Using it

Click the tray icon to open the panel. On Linux, right-click it and choose "Open".

| Section       | What it lists                                                          | Counted                                          |
| ------------- | ---------------------------------------------------------------------- | ------------------------------------------------ |
| Reply or fix  | Your pull requests with a reply or change request you haven't answered | Yes                                              |
| Review        | Pull requests that ask for your review by name                         | Yes                                              |
| Approved      | Your approved pull requests, and whether they can merge                | Yes, unless they wait on something you can't fix |
| Team requests | Pull requests that ask your team for a review                          | No                                               |

- Click a title to open the pull request in your browser, a person to go to their comment or review, or a failed check to see its result.
- Start typing to search. Press Tab to switch between "For you" and "By repository".
- Notifications say who did what and where the pull request stands now, for example "mika approved" and "Ready to merge". Several events on one pull request arrive as one notification.
- To group stacked pull requests, add a pattern under Grouping in the settings. `PLA-{id} {n}/{total}` puts `PLA-482 1/3`, `PLA-482 2/3`, and `PLA-482 3/3` under one heading.

The specification has the details: [panel](docs/ui/panel.md), [notifications](docs/ui/notifications.md), [settings](docs/ui/settings.md).

## Status

The first version is [released](https://github.com/yasuflatland-lf/git-review-notifier/releases). CI runs the tests on Linux and builds the app for all three systems. Nobody has yet run the [manual checks](docs/engineering/manual-checks.md) on a real desktop, so the tray icon, window placement, and notifications are unconfirmed on all three systems ([#21](https://github.com/yasuflatland-lf/git-review-notifier/issues/21), [#37](https://github.com/yasuflatland-lf/git-review-notifier/issues/37)).

The app supports one account on github.com. The builds are not signed. The code is under the [MIT License](LICENSE). [Open questions](docs/product/open-questions.md) lists what is still undecided.

## Architecture

The app is built with Tauri v2. Rust does the syncing, the rules, and the notifications, so they keep running while the panel is closed. The screens are React and TypeScript, and they only draw what Rust sends them.

```mermaid
flowchart LR
  screens["Presentation<br/>src, src-tauri/src, crates/presentation"] --> app["Application<br/>crates/application"]
  infra["Infrastructure<br/>crates/infrastructure, crates/desktop"] --> app
  app --> domain["Domain<br/>crates/domain"]
  infra --> domain
  infra -.-> outside["GitHub, credential store,<br/>OS notifications, files"]
```

Solid arrows are dependencies, and they point inward. The domain layer holds the rules, such as what counts as your turn and what blocks a merge, and does no input or output. The application layer runs one procedure per trigger and declares a port for everything outside the app. The infrastructure layer implements the ports for GitHub, the credential store, notifications, and files. Startup code in `src-tauri/src` connects the layers. Separate Rust crates let the compiler enforce the layer boundaries.

About once a minute, the app fetches your open pull requests from GitHub's GraphQL API and compares them with the previous fetch. The differences become notifications, and the current state becomes the count and the panel. [Layers](docs/architecture/layers.md) and [Sync strategy](docs/architecture/sync-strategy.md) explain the design and the alternatives.

## Development

To build the app, install Node.js 26, pnpm, [rustup](https://rustup.rs/), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. `pnpm tauri build` writes the bundles to `src-tauri/target/release/bundle/`.

```bash
git clone https://github.com/yasuflatland-lf/git-review-notifier.git
cd git-review-notifier
pnpm install
pnpm dev:mock     # the screens in a browser at http://localhost:1420, with sample data
pnpm tauri dev    # the app
pnpm tauri build  # release bundles
```

Run the checks before you open a pull request:

```bash
pnpm check
pnpm typecheck
pnpm test

cd src-tauri
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The [specification](docs/index.md) defines how the app behaves. A change in behavior updates the specification and the code in the same pull request. [AGENTS.md](AGENTS.md) has the rules for contributors and coding agents, and [Issues and pull requests](docs/engineering/delivery.md) covers how work is split.
