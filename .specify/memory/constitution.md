# SketchaNova Constitution

## Core Principles

### I. Precision Is the Product
Geometry is exact and stored in millimetres (f64). Measurements and constraints drive geometry; they are never cosmetic. Meshes, tessellations and screen pixels are for display only and never decide model results (picking tolerance in screen space is the one exception, converted to mm).

### II. Spec Before Code (Spec Kit)
Every feature goes through `specify → (clarify) → plan → tasks → (analyze) → implement` and lives in `specs/NNN-short-name/`. No feature code without an approved `spec.md`; no merge while `tasks.md` has open items for the delivered stories. Trivial fixes (typo, one-line bug) are exempt but still need a test when logic changes.

### III. Layered Workspace (inspired by SolidCraft)
Crates sit in layers and depend only downward: L0 `geom` → L1 `sketch` → L2 `doc` → L5 `ui-egui` → `apps/*`. No crate below L5 depends on egui, eframe, wgpu or any UI toolkit. New layers (L3 `io`, L4 `engine`) are added when a spec needs them, not before.

### IV. Never Crash
No `unwrap`, `expect`, `panic!` or `unsafe` outside tests (enforced by workspace clippy lints). Errors use `Result`. File and user input is hostile. A failing operation leaves the document unchanged.

### V. Tested Logic, Lean Code
New non-trivial logic (solver, parsers, exporters, geometry) ships with a unit test in the same crate. Smallest complete change wins: no speculative abstractions, options or wrappers. A known shortcut carries a `shortcut: <limit>, <when to upgrade>` comment.

### VI. Clean-Room
Never copy code, icons, text, file-format internals or UI from commercial products (AutoCAD, Fusion, Affinity, …). Open-source code may be borrowed only under permissive licences (MIT, Apache-2.0, BSD, Zlib) with an entry in `ATTRIBUTION.md`. No GPL/LGPL/AGPL code — do not read it for implementation either (LibreCAD, QCAD, FreeCAD, SolveSpace, Inkscape). DWG/DXF support uses public specifications or permissively licensed libraries only. The licence files (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`, `LICENSE-BRAND`, `DISCLAIMER.md`, `THIRD-PARTY-LICENSES.txt`, `ATTRIBUTION.md`) stay current; `LICENSE-BRAND` covers the name, the application mark and the original icons. The user approves each change of its terms or of the covered files before the merge.

## Technology Constraints
- Rust stable, edition 2024, Cargo workspace; UI in egui/eframe (same toolkit as SolidCraft).
- Every colour the UI draws comes from `crates/ui-egui/src/theme.rs` tokens.
- Model units: mm, y up. Display units are a per-project setting.
- Text standard: ASD-STE100 Simplified Technical English for all documentation, specifications, plans, user-interface text, commit messages, code comments and agent answers (rules in `AGENTS.md`). Exceptions: code, names, quotes, licence texts, generated files.
- Target platforms: macOS, Windows, Linux; keep the core crates wasm-friendly (no threads/fs below L3).

## Development Workflow & Quality Gates
1. `cargo fmt --all`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `Cargo.lock` changed: `scripts/third-party-licenses.sh --check`
5. Visible UI changes: attach a screenshot to the PR / commit description.
6. One feature per branch `NNN-short-name`, matching its `specs/` folder.

## Governance
This constitution overrides other practice docs. `/speckit.analyze` and reviews check plans against it; a plan that breaks a principle records why in its *Complexity Tracking* table. Amendments: edit this file, bump the version (MAJOR: principle removed/redefined, MINOR: principle added, PATCH: wording), and note it in the commit message. Runtime guidance for agents lives in `AGENTS.md`.

**Version**: 1.2.1 | **Ratified**: 2026-12-10 | **Last Amended**: 2026-12-22
