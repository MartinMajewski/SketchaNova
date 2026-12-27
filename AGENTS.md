# SketchaNova: instructions for AI agents

SketchaNova is a precise, constraint-driven 2D vector sketching app in Rust (egui), for technical drawings, precise artwork (symmetric logos, mathematical patterns such as Voronoi) and export to SVG/DXF/DWG for laser cutting. `CLAUDE.md` and `GEMINI.md` are symlinks to this file; every agent reads the same rules.

## Before anything else
1. Read `.specify/memory/constitution.md`. It wins over everything else, this file included.
2. Read `docs/architecture.md` for the crate layers and UI layout.
3. Look in `specs/` for the feature you are asked about. If none exists, start the workflow below.

## Writing standard: ASD-STE100 — mandatory from session start
Write all answers, explanations, documentation, specifications, plans, commit messages and code comments in ASD-STE100 Simplified Technical English. Apply it from the first answer of each session.
- Use approved words with their approved meaning. Use technical names and technical verbs of this project (for example: constraint, primitive, sketch, projection, export).
- Use one term for one thing. Do not use synonyms.
- Use the terms in `docs/glossary.md`. If a term changes or is new, update the glossary first.
- Write one instruction or one topic in each sentence.
- Procedural sentences: maximum 20 words. Descriptive sentences: maximum 25 words. Paragraphs: maximum 6 sentences.
- Use the active voice. Write instructions in the imperative form.
- Put a condition before the instruction: "If the test fails, do …".
- Use the articles "the", "a" and "an". Do not omit them.
- Use simple tenses (present, past, future). Do not use "-ing" forms, except in technical names.
- Use vertical lists for steps and for more than three items.
- Start a warning or caution with a clear instruction.
- Exceptions: code, command names, file names, quotes of user text, licence texts and generated files.

## Feature workflow (GitHub Spec Kit) — mandatory
Commands are Markdown prompts in `.agents/commands/` (also reachable as `/speckit.*` slash commands in Claude Code via the `.claude/commands` symlink). If your agent has no slash commands, open the file and follow it with the user's text as `$ARGUMENTS`. Helper scripts are in `.specify/scripts/bash/`, templates in `.specify/templates/`.

| Step | Command file | Output |
|---|---|---|
| 1. Specify (what & why, no tech) | `.agents/commands/speckit.specify.md` | `specs/NNN-name/spec.md`, branch `NNN-name` |
| 2. Clarify (optional, before plan) | `.agents/commands/speckit.clarify.md` | answers folded into `spec.md` |
| 3. Plan (how: crates, data, APIs) | `.agents/commands/speckit.plan.md` | `plan.md`, `research.md`, `data-model.md`, `contracts/`, `quickstart.md` |
| 4. Checklist (optional) | `.agents/commands/speckit.checklist.md` | `checklists/*.md` |
| 5. Tasks | `.agents/commands/speckit.tasks.md` | `tasks.md` (ordered, `[P]` = parallel) |
| 6. Analyze (optional, before implement) | `.agents/commands/speckit.analyze.md` | consistency report, no edits |
| 7. Implement | `.agents/commands/speckit.implement.md` | code + ticked `tasks.md` |
| Converge (after drift) | `.agents/commands/speckit.converge.md` | remaining work appended as tasks |

Rules:
- Stop for user approval after `spec.md` and after `plan.md`. Never jump from a request straight to code for a feature.
- Implement one user story (phase) at a time; tick tasks in `tasks.md` as you finish them; commit per task or per story.
- Exempt: typo fixes, one-line bug fixes, dependency bumps, doc edits. Bug fixes still get a regression test.
- If code and spec disagree, fix the spec first (or run converge), then the code.

## Hard rules
- Layers depend downward only: `geom` (L0) → `sketch` (L1) → `doc` (L2) → `ui-egui` (L5) → `apps/sketchanova`. Nothing below L5 uses egui/eframe.
- No `unwrap`/`expect`/`panic!`/`unsafe` outside tests (clippy denies them). Errors are `Result`s.
- Model values are f64 millimetres, y up. Convert only at the UI edge (`geom::Unit`).
- UI colours come from `theme.rs` tokens; no inline `Color32` literals in panels (canvas axis colours excepted).
- Give control text at least 8 points at the sides and 4 points at the top and bottom. Give menu entry text 12 and 6 points with `theme::menu_space`. Give the menu an 8-point margin (spec 027, FR-013).
- Write a keyboard shortcut with `theme::shortcut_label`. Put a space or a binding sign (`+`) between a key symbol and the next part: "⌘ Backspace", not "⌘Backspace" (spec 027, FR-021).
- Clean-room: no code/assets/text from commercial CAD; no GPL-family code, not even as reference. Permissive borrowings (e.g. from SolidCraft, MIT/Apache-2.0) get an `ATTRIBUTION.md` row.
- Licence files must stay current (see table below). Never hand-edit `THIRD-PARTY-LICENSES.txt`.
- Smallest complete change; no speculative abstractions. Known limits get `// shortcut: <limit>, <when to upgrade>`.
- New logic gets a unit test in the same crate (`#[cfg(test)] mod tests`).

## Ribbon commands
If a spec adds, moves or removes a ribbon command, do these steps:
1. Find the location with the content rules FR-026 to FR-035 in `specs/002-ribbon-structure/spec.md`. A selection setting goes into the properties panel, not into the ribbon.
2. Give exactly one location: workspace, tab and category.
3. Change `crates/ui-egui/src/catalogue.rs` and `specs/002-ribbon-structure/contracts/command-catalogue.md` in the same commit (FR-033).
4. Run `cargo test -p sketchanova-ui-egui`. The catalogue tests check the rules that a machine can check.

## Licence files — keep them current
| File | Update when |
|---|---|
| `LICENSE-MIT`, `LICENSE-APACHE` | never, except the copyright holder in `LICENSE-MIT` |
| `THIRD-PARTY-LICENSES.txt` | `Cargo.lock` changes: run `scripts/third-party-licenses.sh` (it also rejects GPL-only crates) |
| `ATTRIBUTION.md` | code, values, text, templates, fonts or images are borrowed from elsewhere: add a row |
| `LICENSE-BRAND` | the name, the application mark or an original icon changes, or a new one is added: ask the user to approve the text (holder, covered files, permissions, contact), then update `NOTICE` |
| `NOTICE` | the licence, brand material, a notable third-party source or a named trademark changes |
| `DISCLAIMER.md` | a new kind of output people rely on appears (e.g. machine control, G-code, direct laser output) |

## Reference sample

Use [Flange 01](assets/samples/README.md) for future SketchaNova plans, previews, reviews and tests.
Use the native project as the common reference. Add other samples for cases that it cannot show.
Use a temporary copy for tests that change the project.

## Before you finish
```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check   # when Cargo.lock changed
cargo run -p sketchanova   # visible UI changes: look at it, take a screenshot
```
Commit messages: imperative subject, reference the spec (`001-ui-click-dummy: …`).
