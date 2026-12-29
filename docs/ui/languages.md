---
type: UI Spec
title: Languages
description: How the app picks its display language, and what adding a language takes.
tags: [ui, localization, settings]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-29T10:40:00Z" }
sources:
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The viewer chooses the display language in [Settings](settings.md), and the design has to take any number of further languages later.[^design-session] The first version ships English and Japanese.

# Choosing the language

The setting is a list. "Match system" comes first and is the default. Each language follows under its own name, such as "English" and "日本語", so a viewer who cannot read the current language can still find theirs. The row carries a globe icon for the same reason. The languages are ordered by language tag, so the list reads the same in every language.

"Match system" walks the OS's preferred languages in order and takes the first one the app ships, comparing the language part of the tag. When none matches, the app uses English.

A change applies at once to the panel, the settings window, the tray menu, the tray tooltip, and every later notification. Notifications already delivered keep their text.

# What is translated

| Translated | Shown as GitHub returns it |
|---|---|
| Screen copy, the tray menu, the tray tooltip, notification text, relative times, counts | Pull request titles, repository names, user names, comment excerpts, check names, group keys, patterns |

Search matches pull request data only, so it behaves the same in every language.

# Message catalogs

Each language has one catalog, a file of messages keyed by identifier, in `locales/` at the repository root. The TypeScript screens and the Rust side read the same files, because Rust sends notifications and draws the tray while the panel is closed.

- Code holds no screen text. It refers to a message by its identifier.
- The domain layer returns no text. It returns values such as a merge readiness or the reason a template was rejected, and the code that draws a screen or sends a notification turns them into messages.
- A message takes named placeholders, such as the actor and the count. A sentence is one message and is never joined from fragments, because word order differs between languages.
- A message with a count has one form for each plural category of its language.
- The English catalog is the reference. A key missing from another catalog falls back to English, and a test fails the build when two catalogs hold different keys.
- The English catalog uses the terms in the [Glossary](../product/glossary.md). Every other catalog keeps one translation for each term.

# Adding a language

1. Add `locales/<tag>.json` with every key of the English catalog.
2. Add one entry to the language list: the tag and the language's own name.

Nothing else changes, and three layout rules keep it that way.

- [Visual style](visual-style.md) fixes heights and gaps and no text width. Buttons and lists grow with their label.
- A title, a name, or a reference that does not fit is cut with an ellipsis.
- A banner message fits on one line of the panel in every language. A catalog shortens its wording until it does.

The first version lays out left to right only. A right-to-left language also needs mirrored layouts.

# Japanese wording chosen by the user

The Japanese catalog uses these terms as given.[^design-session]

| Place | English | Japanese |
|---|---|---|
| Tray tooltip | 8 need you | 8件処理が必要 |
| Action badge | Changes requested | 再度の修正依頼 |
| Section heading | Review | レビュー依頼 |

[^design-session]: User decisions from the design session
