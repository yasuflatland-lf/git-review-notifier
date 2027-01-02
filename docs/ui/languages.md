---
type: UI Spec
title: Languages
description: How the app picks its display language, and what adding a language takes.
tags: [ui, localization, settings]
generated: { by: "codex/gpt-6.3-astra", at: "2027-01-02T02:12:08Z" }
sources:
  - id: watching-tab
    resource: Design session with the user (2027-01-02)
    title: User decision on the Japanese name of the Watching tab
  - id: updating-text
    resource: Design session with the user (2027-01-01)
    title: User decision on the updating text in the footer
  - id: panel-first-look
    resource: Design session with the user (2027-01-01)
    title: Search highlights in panel titles
  - id: design-session
    resource: Design session with the user (2026-12-29)
    title: User decisions from the design session
---

The viewer chooses the display language in [Settings](settings.md), and the design has to take any number of further languages later.[^design-session] The first version ships English and Japanese.

# Choosing the language

The setting is a list. "Match system" comes first and is the default. Each language follows under its own name, such as "English" and "日本語", so a viewer who cannot read the current language can still find theirs. The row carries a globe icon for the same reason. The languages are ordered by language tag, so the list reads the same in every language.

"Match system" walks the OS's preferred languages in order and takes the first one the app ships, comparing the language part of the tag. When none matches, the app uses English.

If the app does not ship the saved language, it uses "Match system" and keeps the other settings (designer's call).

A change applies at once to the panel, the settings window, the tray menu, the tray tooltip, and every later notification. Notifications already delivered keep their text.

# What is translated

| Translated | Shown as GitHub returns it |
|---|---|
| Screen copy, the tray menu, the tray tooltip, notification text, relative times, counts | Pull request titles, repository names, user names, comment excerpts, check names, group keys, patterns |

Search matches pull request data only, so it behaves the same in every language.

# Message catalogs

Each language has one catalog, a file of messages keyed by identifier, in `locales/` at the repository root. The TypeScript screens and the Rust side read the same files, because Rust sends notifications and draws the tray while the panel is closed.

Each catalog, `locales/<tag>.json`, is a flat JSON object with dot-separated keys. Write each part in lowercase and join words with an underscore, as in `panel.view.for_you` (designer's call). The first part names the surface and is one of `panel`, `row`, `action`, `status`, `banner`, `login`, `settings`, `tray`, `notification`, `time`, or `pattern`.

A value is a string or an object keyed by plural category. Every plural object includes `other`. Named placeholders use the form `{name}`. A placeholder with no argument stays as written (designer's call). This lets pattern messages show the slot names `{id}`, `{n}`, and `{total}`. The value of `count` selects the plural form. `locales/index.json` lists each shipped language by tag and the language's own name. Both TypeScript and Rust read it.

- Code holds no screen text. It refers to a message by its identifier.
- The domain and application layers return no text. They return values such as a merge readiness or the reason a template was rejected, and the TypeScript screens and the notifier and tray adapters turn them into messages, as [Layers](../architecture/layers.md) describes.
- A message takes named placeholders, such as the actor and the count. A sentence is one message and is never joined from fragments, because word order differs between languages.
- A message with a count has one form for each plural category of its language.
- The English catalog is the reference. A key missing from another catalog falls back to English, and a test fails the build when two catalogs hold different keys.
- The English catalog uses the terms in the [Glossary](../product/glossary.md). Every other catalog keeps one translation for each term.

# Adding a language

1. Add `locales/<tag>.json` with every key of the English catalog.
2. Add the tag and the language's own name to `locales/index.json`, keeping the list in tag order.

Nothing else changes, and three layout rules keep it that way.

- [Visual style](visual-style.md) fixes heights and gaps and no text width. Buttons and lists grow with their label.
- Single-line text that does not fit ends with an ellipsis. In the [panel](panel.md#row), references and open row titles wrap. A closed row also shows its full title when the title contains a search highlight.[^panel-first-look]
- A banner message fits on one line of the panel in every language. A catalog shortens its wording until it does.

The first version lays out left to right only. A right-to-left language also needs mirrored layouts.

# Japanese wording chosen by the user

The Japanese catalog uses these terms as given.[^design-session][^updating-text][^watching-tab]

| Place | English | Japanese |
|---|---|---|
| Tray tooltip | 8 need you | 8件処理が必要 |
| Panel tab | Watching | 待機中 |
| Action badge | Changes requested | 再度の修正依頼 |
| Section heading | Review | レビュー依頼 |
| Footer during a sync | Updating... | 更新中・・・ |

[^watching-tab]: Design session with the user (2027-01-02)
[^updating-text]: Design session with the user (2027-01-01)
[^panel-first-look]: Design session with the user (2027-01-01)
[^design-session]: User decisions from the design session
