---
type: Engineering Standard
title: Releases
description: How to publish a version, and the format and rules of its release notes.
tags: [engineering, release, release-notes]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T01:14:15Z" }
sources:
  - id: release-notes-session
    resource: Session with the user (2026-12-30)
    title: User decisions on the release notes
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
| `### Before you update` | What users must know or do first, such as unsigned builds and checks nobody has run | When there is something to say |
| `### Downloads` | The file for each system | Always |
| `### Requirements` | The systems and the account the app needs | Always |

- Write what users can do or will notice. Leave out module names, refactoring, and dependency updates; the generated list has them.
- Use the words on the screens and in the [Glossary](../product/glossary.md).
- State only what the release does. If the [manual checks](manual-checks.md) were not run, say so under "Before you update".
- Use bold only for the feature names under "What you can do". This is an exception to the [language rules](spec-management.md#language).[^release-notes-session]
- The notes live outside `docs/` because each file belongs to one version, and a specification document has no version in its name (designer's call).

`pnpm check` runs `scripts/check-release-notes.ts` on every file except the template. It rejects missing, misplaced, or empty sections, bold outside feature names, leftover placeholders and comments, and download files of another version (designer's call).

# Publishing a version

1. Set the version in `package.json` and `src-tauri/Cargo.toml`, run `cargo check --workspace` to update `Cargo.lock`, and write the notes. Merge them into the default branch.
2. Tag that commit `v<version>` and push the tag. The workflow stops before building if the notes are missing.
3. Run the [manual checks](manual-checks.md) on the bundles in the draft release.
4. Review the draft, then publish it.

The workflow fills in the notes only when it creates the draft. Running it again for the same tag keeps the text of the draft, so edits made on GitHub are not lost (designer's call). If you edit the text on GitHub, make the same change in the file.

To correct the notes of a published version, change the file through a pull request, then update the release with `gh release edit`. Keep the generated list below the notes.

[^release-notes-session]: User decisions on the release notes
