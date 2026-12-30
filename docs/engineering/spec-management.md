---
type: Engineering Standard
title: Specification management
description: How this specification is written and kept in Open Knowledge Format, and the language rule for all written material.
tags: [engineering, okf, documentation, language]
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T01:14:15Z" }
sources:
  - id: issue-3
    resource: https://github.com/yasuflatland-lf/git-review-notifier/issues/3
    title: Check workflow
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
  - id: okf-spec
    resource: https://github.com/open-knowledge-format/open-knowledge-format/blob/main/SPEC.md
    title: Open Knowledge Format v0.3 specification
  - id: okf-generate
    resource: https://github.com/open-knowledge-format/open-knowledge-format/tree/main/skills/okf-generate
    title: OKF authoring guide (okf-generate skill)
  - id: humanizer
    resource: https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing
    title: Wikipedia, Signs of AI writing
---

The specification is kept in Open Knowledge Format (OKF).[^design-session] `docs/` is the root of the OKF bundle, and the bundle targets v0.3. This document states the OKF rules this repository uses and the rules that are its own.

# Language

All written material in this repository is in English.[^design-session] That covers the documents under `docs/`, release notes, `AGENTS.md`, pull request titles and descriptions, issues, commit messages, and code comments. The rule holds whatever language the conversation with an agent or a reviewer is in. The one exception is the message catalogs, which hold the app's screen text in each language it ships. [Languages](../ui/languages.md) describes them.

Prose is edited with the humanizer skill before it is committed or posted.[^design-session] The skill removes patterns that mark text as machine-written; its checklist derives from Wikipedia's list of such signs.[^humanizer] In practice: state each point once and plainly, use no em dashes or en dashes, put headings in sentence case, and leave out bold labels, staged contrasts, and closing lines that repeat the paragraph. [Release notes](releases.md#release-notes) may set feature names in bold.

# Rules specific to this repository

The user set these three.[^design-session]

1. A document holds the current content only. It has no earlier versions, no account of how it changed, and no dated additions.
2. One subject lives in one file, and changes are edits to that file. File names carry no date or version.
3. History is read from git commits.

For this reason the repository has no `log.md`, which OKF treats as optional. The OKF authoring guide recommends adding a `log.md` entry for each change; this repository skips that because commits already hold the same record.[^okf-generate]

A commit that changes the specification says what changed in one line. A change to behavior puts the specification change and the code change in the same pull request.

# Where things go

| Location | Content | Rule |
|---|---|---|
| `AGENTS.md` | The entry point an agent reads first | 50 lines at most.[^design-session] It points to documents under `docs/` and holds no rule text of its own. |
| `release-notes/v<version>.md` | The notes of one version | [Releases](releases.md) has the format. |
| `docs/index.md` | The table of contents of the bundle | Declares the OKF version, a title, and a description at the top |
| `docs/<section>/index.md` | The table of contents of a section | No frontmatter. Each entry is a link to a document followed by its description. |
| `docs/<section>/<subject>.md` | One subject | One file per subject |

The sections are `product`, `domain`, `ui`, `architecture`, and `engineering`. A new document goes into an existing section when one fits.

# How a document is written

Documents follow the OKF specification and its authoring guide.[^okf-spec] [^okf-generate] This repository uses these frontmatter fields.

| Field | What to write |
|---|---|
| `type` | The kind of subject. Required. Reuse a name another document already uses. |
| `title` | The title |
| `description` | One sentence. The index entry repeats it. |
| `tags` | A list of category words |
| `status` | `draft` until the user approves the document. After approval the field is removed, which means stable. |
| `generated` | Who last changed the meaning, and when. A change to format or links leaves it alone. |
| `sources` | What the content rests on. An entry cited in the body has an `id`. |
| `verified` | A record that a person confirmed the content. Written only when that person confirmed it, asked for the record, and stated their own id. |

Rules for the body:

- The first one to three paragraphs say what the subject is, its scope, and how it is used.
- Tables, lists, and headings carry the structure.
- A document that names another links to it once per section, with a path relative to the file.
- A statement of outside fact carries a footnote whose label is the `id` of a `sources` entry. Numbered footnotes are not used.
- Nothing is stated without a source. What could not be confirmed is marked unconfirmed and listed in [Open questions](../product/open-questions.md).

# Marking who decided

The body separates what the user decided from what the designer (an agent) decided.

| Marking | Meaning |
|---|---|
| A footnote to "User decisions from the design session" | The user decided it. |
| "(designer's call)" at the end of a sentence | The designer decided it, and the user has not approved it yet. |

When the user approves a designer's call, remove the marking. When the user chooses differently, rewrite the text.

# Retiring or moving a document

To retire a document, keep the file, set `status: deprecated`, and set `superseded_by` to the replacement when one exists. To move a document, leave a short deprecated document of the same form at the old path. Links then keep working.[^okf-spec]

# Validation

`validate.py` is the validator script that ships with the OKF authoring guide.[^okf-generate] On each run, the specification job in the [Check workflow](ci.md#check) downloads `validate.py` from a pinned commit in the OKF repository.[^issue-3] It runs `validate.py docs/ --strict` so warnings fail the job (designer's call). The job also fails if `AGENTS.md` exceeds its [50-line limit](#where-things-go).

[^issue-3]: Check workflow, issue #3
[^design-session]: User decisions from the design session
[^okf-spec]: Open Knowledge Format v0.3 specification
[^okf-generate]: OKF authoring guide (okf-generate skill)
[^humanizer]: Wikipedia, Signs of AI writing
