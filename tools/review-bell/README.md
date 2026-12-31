# Desktop bundle icons

Edit only `docs/ui/assets/review-bell.svg`. After `pnpm install`, run these commands from the repository root.

- `node tools/review-bell/bundle.mjs` writes the app SVG and the five icons listed in `src-tauri/tauri.conf.json`.
- `node tools/review-bell/bundle.mjs --check` reports missing or stale files without replacing them.
- `pnpm test:tools` runs the tests in this folder.
