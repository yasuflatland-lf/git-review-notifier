---
type: UI Spec
title: First run and login
description: The login steps, the permission choice, and the messages shown when fetching fails.
tags: [ui, onboarding, auth, errors]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T02:24:40Z" }
sources:
  - id: issue-337
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/337
    title: Show the update banner in the panel
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: gh-oauth-authorizing
    resource: https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps
    title: GitHub Docs, Authorizing OAuth apps
---

When the viewer opens the [Panel](panel.md) while logged out, the login screen replaces the list. The main login method uses the OAuth app built into the app: the viewer enters a code in the browser (the device flow).[^design-session] [GitHub integration](../architecture/github-integration.md) defines how authentication works.

# Login steps

| Step | Screen | What the viewer does |
|---|---|---|
| 1. Choose a permission | Two choices, "Include private repositories" and "Public repositories only", each with the permission it asks GitHub for | Picks one and clicks "Log in with GitHub" |
| 2. Show the code | An eight-character code, "Copy and open browser", and the time left | Clicks the button. GitHub opens in the browser. |
| 3. Wait | "Enter the code in your browser" and a progress mark | Pastes the code in the browser and approves |
| 4. Done | "Logged in as mika". The first sync starts. | Nothing |

Steps 2 and 3 share one screen, where "Cancel" returns the viewer to step 1 (designer's call). The time left appears in minutes and seconds, such as 14:59 (designer's call). If copying fails, the browser still opens so the viewer can type the code shown in the panel (designer's call).

Closing the panel leaves the Done screen. If a viewer who is already logged in tries to log in again and fails, closing the panel also dismisses that failure. The next time the panel opens, it shows the list (designer's call). If a login completes after the panel closes, the app keeps the Done screen until the viewer has seen it (designer's call).

GitHub sets how long the code is valid (15 minutes by default).[^gh-oauth-authorizing] When it expires, the screen returns to step 2 with a new code. If a poll cannot reach GitHub, the app keeps the code on screen and polls again until the code expires (designer's call).

Step 1 defaults to "Include private repositories". Because of how GitHub scopes work, that choice requests write access along with read access. The screen states this and adds that the app never writes.

Both login buttons are disabled while a login request is pending (designer's call). The token field is read-only during that time (designer's call).

If device login fails, a banner above step 1 explains why (designer's call).

# Logging in with a token

The "Log in with a token" button below step 1 opens a token field and a link to GitHub's page for creating a classic personal access token (designer's call). Opening the form moves focus to the token field (designer's call). The link fills in the scope that matches the current choice in step 1 (designer's call). If GitHub rejects the token, one line below the field explains why (designer's call).

This method is for viewers whose organization has not approved the OAuth app, so the main method does not show them the organization's pull requests.

# Messages when fetching fails

When a fetch fails, a banner appears at the top of the panel. It gives the reason and the fix in one line and has a button when there is something to click. The [Tray icon](tray-icon.md) shows `!`.

| Cause | Banner text | Button |
|---|---|---|
| Offline | You're offline. The list will update when you're back. | None |
| The login expired and automatic renewal failed | Your login has expired. | Log in again |
| The token was revoked | GitHub revoked this login. | Log in again |
| Rate limit reached | GitHub's request limit was reached. Updates resume at 12:30. | None |
| GitHub is failing | GitHub isn't responding. Retrying shortly. | Refresh |

Every failure banner takes priority over the update banner. When the failure clears, the update banner returns if the update is still available.[^issue-337]

The wording "GitHub isn't responding. Retrying shortly." fits on one line beside the Refresh button (designer's call).

For "offline" and "GitHub is failing", one failure does not show the banner. It appears after three failures in a row, so that a brief failure does not make `!` flicker.

Only offline and GitHub failures since the last successful sync count toward the three failures and the growing wait between retries (designer's call). A banner stays visible until a sync succeeds or a newer banner replaces it (designer's call).

The app renews the login in the background. The viewer sees a message only when renewal fails.

# When an organization's pull requests are missing

If the viewer's organization restricts OAuth apps, its pull requests are absent from the results and no error comes back. The app cannot detect this. The "Done" screen therefore always includes this line: "If an organization's pull requests are missing, ask an organization owner to approve the app, or log in with a token."

# First-run guidance per OS

| OS | Guidance | When |
|---|---|---|
| macOS | The OS prompt asking to allow notifications | When the first sync finishes |
| Windows | None | Never |
| Linux | What to do if the tray icon is missing (GNOME may need an extension) | On the "Done" screen |

[^design-session]: User decisions from the design session
[^gh-oauth-authorizing]: GitHub Docs, Authorizing OAuth apps
[^issue-337]: Show the update banner in the panel, issue #337
