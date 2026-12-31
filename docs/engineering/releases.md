---
type: Engineering Standard
title: Releases
description: How to publish a version, and the format and rules of its release notes.
tags: [engineering, release, release-notes]
generated: { by: "codex/gpt-6.3-astra", at: "2026-12-31T02:20:35Z" }
sources:
  - id: release-notes-session
    resource: Session with the user (2026-12-30)
    title: User decisions on releases and their notes
  - id: issue-267
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/267
    title: Site publication and installer checks, issue #267
  - id: issue-333
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/333
    title: Publish the latest version file on the site
  - id: release-event
    resource: https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#release
    title: GitHub Docs, Release events
  - id: workflows
    resource: https://docs.github.com/en/actions/concepts/workflows-and-actions/workflows
    title: GitHub Docs, Workflows
  - id: first-release
    resource: https://github.com/yasuflatland-lf/git-review-notifier/releases/tag/v0.1.0
    title: Published release v0.1.0 and its tagged commit
---

Each version has release notes written for the people who use the app, in `release-notes/v<version>.md`. The [Release workflow](ci.md#release) puts them above the list of merged pull requests that GitHub generates. The format follows the user's other project, yasuflatland-ride-minecraft.[^release-notes-session]

# Release notes

Copy `release-notes/TEMPLATE.md` and fill it in. The sections come in this order.

| Section | Content | Needed |
|---|---|---|
| `## Summary` | One or two sentences on what the release changes | Always |
| `### What you can do` | New features. Each item starts with a short bold name and a period, then says what the user does and what happens. | At least one of these three |
| `### Fixes` | What used to go wrong and what happens now | At least one of these three |
| `### What works differently` | Existing behavior that changed | At least one of these three |
| `### Before you update` | What users must know or do first, such as unsigned builds | When there is something to say |
| `### Downloads` | The file for each system | Always |
| `### Requirements` | The systems and the account the app needs | Always |

- Write what users can do or will notice. Leave out module names, refactoring, and dependency updates; the generated list has them.
- Use the words on the screens and in the [Glossary](../product/glossary.md).
- State only what the release does.
- Use bold only for the feature names under "What you can do". This is an exception to the [language rules](spec-management.md#language).[^release-notes-session]
- The notes live outside `docs/` because each file belongs to one version, and a specification document has no version in its name (designer's call).

`pnpm check` runs `scripts/check-release-notes.ts` on every file except the template. It rejects missing, misplaced, or empty sections, bold outside feature names, leftover placeholders and comments, and download files of another version (designer's call).

# Publishing a version

1. Set the version in `package.json` and `src-tauri/Cargo.toml`, run `cargo check --workspace` to update `Cargo.lock`, and write the notes. Merge them into the default branch.
2. Tag that commit `v<version>` and push the tag. The workflow stops before building if the notes are missing.
3. Review the draft, then publish it. The [manual checks](manual-checks.md) are not required.[^release-notes-session]

The workflow fills in the notes only when it creates the draft. Running it again for the same tag keeps the text of the draft, so edits made on GitHub are not lost (designer's call). If you edit the text on GitHub, make the same change in the file.

To correct the notes of a published version, change the file through a pull request, then update the release with `gh release edit`. Keep the generated list below the notes.

# Publishing the site

Publishing a stable release starts the [Pages workflow](ci.md#pages). A push to `main` that changes the site or its workflow also updates the site, as does a manual Pages run on `main`. Pull requests, tag pushes alone, drafts, prereleases and Release dry runs never update it.[^issue-267]

GitHub looks for the workflow in the tagged commit.[^release-event] [^workflows] If that commit lacks `.github/workflows/pages.yml`, publication cannot start Pages. Run Pages manually on `main` in that case. This applies to the already published `v0.1.0`.[^first-release]

## Recovery

If lookup, installer validation, the build or verification fails, nothing deploys. The previous site stays live.[^issue-267] The app's update notice is late for as long as the site shows the old release.[^issue-333] Fix the failure, including any missing or invalid release assets, then run Pages on `main`. Never commit generated HTML or tokens.[^issue-267] If a later run replaces a waiting release run and the site still shows the old release, start Pages on `main` by hand (designer's call).

## Check a deployment

After any deployment, follow the checks below.[^issue-267]

After the next stable publication, first confirm in Actions that publishing the release started a Pages run and that its deploy job succeeded. Then repeat the checks below and confirm that all four links on both pages switched to the new tag together.[^issue-267]

1. Open the reported deployment URL directly. Load both `/` and `/en/` relative to the site base, keeping any project path.
2. Compare all eight installer anchors, four per page, with the release assets' `browser_download_url` values for both macOS disk images, the Windows setup executable and the Linux AppImage.
3. Open [`latest.json`](https://yasuflatland-lf.github.io/git-review-notifier/latest.json) under the site base. Confirm that `version` shows the new release tag without the leading `v`.[^issue-333]
4. Reload each route with the browser network panel open. Check that local styles, scripts and images load, including the wallpaper and both panel images.[^issue-267]

[^release-notes-session]: User decisions on releases and their notes
[^issue-267]: Site publication and installer checks, issue #267
[^issue-333]: Publish the latest version file on the site, issue #333
[^release-event]: GitHub Docs, Release events
[^workflows]: GitHub Docs, Workflows
[^first-release]: Published release v0.1.0 and its tagged commit
