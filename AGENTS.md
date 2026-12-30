# git-review-notifier

A desktop tray app for macOS, Windows, and Linux that tells a GitHub user which pull requests need their action next.
Tauri v2 with Rust; the screens are TypeScript. The repository holds the specification and the app. Releases are published on GitHub.

## Language

- Write everything in English: documents, pull request titles and descriptions, issues, commit messages, and code comments.
- This holds whatever language the conversation is in. Other languages appear only in the message catalogs (`docs/ui/languages.md`).
- Edit prose with the humanizer skill before committing or posting it. No em dashes, no bold labels (except feature names in release notes), sentence-case headings.

## Read first

The specification is in `docs/` (Open Knowledge Format v0.3). Read the documents that touch your task before you start.

- Table of contents: `docs/index.md`
- What the app does and does not do: `docs/product/overview.md`
- Vocabulary shared by screens, specification, and code: `docs/product/glossary.md`
- Rules: `docs/domain/`
- Screen behavior: `docs/ui/`
- Layers, sync, GitHub integration: `docs/architecture/`
- Tools, CI, releases and release notes, dependency updates, issue and pull request rules: `docs/engineering/`

## Design rules

Details: `docs/architecture/layers.md`.

- Four layers: presentation, application, domain, infrastructure. Dependencies point inward only.
- The domain layer has no input or output and depends on no Tauri, network, or file library.
- Implement each rule in one place. TypeScript holds no copy of a rule.
- Wrap strings and booleans in value objects (`docs/domain/value-objects.md`).
- Build screens from the shared components, which wrap shadcn/ui parts styled with Tailwind CSS (`docs/ui/components.md`).
- Take every spacing and type size from `docs/ui/visual-style.md`. Never build the same look twice.
- Type names, component names, and English screen copy use the glossary terms. Code holds no screen text.

## Changing the specification

Details: `docs/engineering/spec-management.md`.

- A document holds the current content only. History lives in git commits.
- One subject, one file. Edit the file that already covers the subject.
- Mark the designer's decisions "(designer's call)". Cite the user's decisions.
- State nothing unconfirmed as fact. List it in `docs/product/open-questions.md`.
- When the specification and the code disagree, ask the user which is right before changing either.
- A behavior change puts the specification change and the code change in one pull request.

## About this file

Keep it within 50 lines. Rule text belongs under `docs/`; this file points to it.
At the root, run `pnpm install`, `pnpm check`, `pnpm typecheck`, `pnpm test`, `pnpm test:coverage`, and `pnpm build`. Run `pnpm dev` for the screens, `pnpm dev:mock` for sample data, or `pnpm tauri dev` for the app. In `src-tauri/`, run `cargo fmt --check`, `cargo check --workspace`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace`.
