<div align="center">

<img src="src-tauri/icons/icon.svg" width="128" height="128" alt="PR Nudger logo">

# PR Nudger

[![CI](https://img.shields.io/github/actions/workflow/status/yasuflatland-lf/pr-nudger/check.yml?branch=main&label=CI&logo=github)](https://github.com/yasuflatland-lf/pr-nudger/actions/workflows/check.yml)
[![build](https://img.shields.io/github/actions/workflow/status/yasuflatland-lf/pr-nudger/build.yml?branch=main&label=build&logo=github)](https://github.com/yasuflatland-lf/pr-nudger/actions/workflows/build.yml)
[![coverage](https://img.shields.io/codecov/c/github/yasuflatland-lf/pr-nudger/main?label=coverage&logo=codecov)](https://codecov.io/gh/yasuflatland-lf/pr-nudger)
[![quality gate](https://img.shields.io/sonar/quality_gate/yasuflatland-lf_git-review-notifier/main?server=https%3A%2F%2Fsonarcloud.io&label=quality%20gate&logo=sonarqubecloud)](https://sonarcloud.io/summary/new_code?id=yasuflatland-lf_git-review-notifier)
[![renovate](https://img.shields.io/badge/renovate-enabled-brightgreen?logo=renovate&logoColor=white)](https://github.com/yasuflatland-lf/pr-nudger/issues/78)
[![downloads@all](https://img.shields.io/github/downloads/yasuflatland-lf/pr-nudger/total?label=downloads@all&logo=github)](https://github.com/yasuflatland-lf/pr-nudger/releases)
[![downloads@latest](https://img.shields.io/github/downloads/yasuflatland-lf/pr-nudger/latest/total?logo=github)](https://github.com/yasuflatland-lf/pr-nudger/releases/latest)
[![release](https://img.shields.io/github/v/release/yasuflatland-lf/pr-nudger?logo=github)](https://github.com/yasuflatland-lf/pr-nudger/releases/latest)

</div>

The number in your tray is how many GitHub pull requests are waiting for you. No number means you have nothing to do.

PR Nudger is a desktop tray app for macOS, Windows, and Linux. It watches pull requests you opened, were asked to review, or have already reviewed. It shows who did what and what you need to do next.

<p>
  <img src="docs/screenshots/panel.png" width="49%" alt="Panel in light mode. To do shows 7 PRs. Dots mark new activity on Watching and the first row. Each title line ends with a faint time like 5m. In Reply or fix, the first row, “Fix token refresh race”, is open and has no tags. acme/api #1412 · yours sits directly below its title, then mika's change request and ken's two replies on separate lines, each with a bold action icon. Below each closed title is an action or status tag, sometimes with a people tag like “mika +1”. The next PR and one in Approved failed checks. In Review, the collapsed PLA-482 heading has a “3 PRs” tag and an empty progress ring showing that none have been reviewed yet.">
  <img src="docs/screenshots/panel-dark.png" width="49%" alt="Panel in dark mode. To do shows 7 PRs. Dots mark new activity on Watching and the first row. Each title line ends with a faint time like 5m. In Reply or fix, the first row, “Fix token refresh race”, is open and has no tags. acme/api #1412 · yours sits directly below its title, then mika's change request and ken's two replies on separate lines, each with a bold action icon. Below each closed title is an action or status tag, sometimes with a people tag like “mika +1”. The next PR and one in Approved failed checks. In Review, the collapsed PLA-482 heading has a “3 PRs” tag and an empty progress ring showing that none have been reviewed yet.">
</p>

<img src="docs/screenshots/notifications.png" width="520" alt="A menu bar bell with a count of 4, and below it four notifications: a review request, a reply, an approval, and a pull request that became ready to merge">

An illustration of the app's notifications with sample data. Your operating system draws the real ones, so they look different on each system.

## Why use it

I often work across several repositories on a single project. Every GitHub notification app I tried grouped activity by repository, so I had to piece together what was happening on the same ticket.

I put the ticket number in my issue and pull request titles. If a ticket takes three PRs, I label them `PLA-123 1/3`, `PLA-123 2/3`, and `PLA-123 3/3` to show the order for implementing and merging the changes. I couldn't find an app that would group PRs by ticket and sort them by sequence number.

I wanted to get all my review requests in one place, regardless of the repository. I also wanted to know when someone replied to one of my review comments.

For PRs I opened, I wanted to catch failed checks and conflicts even before approval. I wanted a heads-up when someone finished a review and a merge notification when a teammate merged the PR.

## Getting started

If you use v0.7.0 or earlier, check [Releases](https://github.com/yasuflatland-lf/pr-nudger/releases) for updates. Those versions check the old site for update notices.

1. Download the file for your system from the [latest release](https://github.com/yasuflatland-lf/pr-nudger/releases/latest). The release notes list which file is for which system.
2. Install and open the app. The builds are not signed, so your OS may stop it the first time. [Installing a release](#installing-a-release) has the steps for each system.
3. Open the panel from the tray icon and choose "Log in with a token". "Create a token on GitHub" opens the token page with the right scope filled in. Paste the token into the app.

The token must be a classic personal access token with the `repo` scope, or `public_repo` for public repositories only. GitHub has no read-only version of `repo`, so the token can also write, but the app only reads. It keeps the token in your OS credential store.

"Log in with GitHub" needs a build with an OAuth app's client ID in the `PR_NUDGER_OAUTH_CLIENT_ID` environment variable. The release builds have one. [GitHub integration](docs/architecture/github-integration.md) covers both ways to log in.

## Installing a release

### macOS

Download `pr-nudger_<version>_aarch64.dmg` for Apple silicon or `pr-nudger_<version>_x64.dmg` for Intel.

The macOS builds are not signed with a Developer ID and not notarized by Apple, so macOS blocks `pr-nudger.app` on first launch. Remove the quarantine flag to open it:

1. Open the `.dmg` and move `pr-nudger.app` to the `/Applications` folder.
2. Run this in Terminal:

   ```bash
   xattr -dr com.apple.quarantine /Applications/pr-nudger.app
   ```

3. Open `pr-nudger.app` as usual.

For v0.7.0 and earlier, the app is named `git-review-notifier.app`.

This is a workaround until Developer ID signing and notarization are added.

### Windows

Releases ship two x86_64 installers. Use either one:

- `pr-nudger_<version>_x64-setup.exe` is the setup program.
- `pr-nudger_<version>_x64_en-US.msi` is the Windows Installer package.

If SmartScreen blocks the installer, choose "More info", then "Run anyway".

### Linux

Releases ship three x86_64 files. Pick the one that suits your distribution:

- The AppImage is a single file and installs nothing system-wide. Make it executable and run it:

  ```bash
  chmod +x pr-nudger_*_amd64.AppImage
  ./pr-nudger_*_amd64.AppImage
  ```

- The `.deb` is for Debian, Ubuntu, and their derivatives. It puts `pr-nudger` on your `PATH` and adds a desktop entry. `apt` installs the runtime dependencies, WebKitGTK 4.1 and GTK 3, for you:

  ```bash
  sudo apt install ./pr-nudger_*_amd64.deb
  ```

- The `.rpm` is for Fedora, RHEL, and their derivatives:

  ```bash
  sudo dnf install ./pr-nudger-*.x86_64.rpm
  ```

## Using it

Click the tray icon to open the panel. On Linux, right-click it and choose "Open".

The "To do" tab shows pull requests that count toward the tray number, and "Watching" shows the rest, including those from muted repositories. Muted repositories never add to the count or send notifications.

| Section                | What it lists                                                                                              | Counted                                          |
| ---------------------- | ---------------------------------------------------------------------------------------------------------- | ------------------------------------------------ |
| Reply or fix           | Your pull requests with unanswered activity, or non-drafts with conflicts or failed checks before approval | Yes                                              |
| Review                 | Pull requests that ask for your review by name                                                             | Yes                                              |
| Approved               | Your approved pull requests, and whether they can merge                                                    | Yes, unless they wait on something you can't fix |
| Replies to your review | Other people's pull requests with a reply waiting for you in a review thread                               | No                                               |
| Team requests          | Pull requests that ask your team for a review                                                              | No                                               |

- Each row shows a title and a one-line summary. Click the row to open the review that requested changes, the unanswered comment, or the failed check. Otherwise, the pull request opens in your browser.
- Click the triangle or press Right to show details below the row. You can click the repository and pull request number, each person's line, or the merge status.
- Start typing to search both tabs. When search is closed, press Tab or Shift+Tab to switch between "To do" and "Watching". Choose "For you" or "By repository" under "Panel sections" in General settings.
- Rows with no activity for 30 days are drawn faintly. Change the number of days, or turn this off, under General in the settings.
- Notifications say who did what and where the pull request stands now, for example "mika approved" and "Ready to merge". Several events on one pull request arrive as one notification.
- You get a notification when another person or a bot merges your pull request or when someone else closes it without merging. Merge notifications also cover other people's pull requests in "Review" or "Replies to your review". Merged pull requests have no row. Your own merges and closes are silent, even when GitHub merges the PR for you after you turn on auto-merge.
- To group stacked pull requests, add a pattern under Grouping in the settings. `PLA-{id} {n}/{total}` puts `PLA-482 1/3`, `PLA-482 2/3`, and `PLA-482 3/3` under one heading.

Once a day, the app asks the project site whether a newer version is available and sends no information about you with that request.

The specification has the details: [panel](docs/ui/panel.md), [notifications](docs/ui/notifications.md), [settings](docs/ui/settings.md).

## Development

To build the app, install Node.js 26, pnpm, [rustup](https://rustup.rs/), and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your OS. `pnpm tauri build` writes the bundles to `src-tauri/target/release/bundle/`.

```bash
git clone https://github.com/yasuflatland-lf/pr-nudger.git
cd pr-nudger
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
