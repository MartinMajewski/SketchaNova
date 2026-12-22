# Implementation Plan: SketchaNova name and mark

**Branch**: `018-sketchanova-name-and-mark` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan and the licence text on 2026-12-22. `gpt-6.3-astra` reviewed the plan on 2026-12-22 with the result "approve with changes". This version contains the corrections ([review.md](review.md)).

## Summary

One commit changes the name in all packages, files and texts. The same commit contains the compatibility rules, so that no version exists that cannot read old work. The mark comes from three SVG files that the current renderer draws. Two project files become part of the program and open as the first two tabs. The GitHub repository gets its new name last.

Tests outside the repository showed that the rename changes only the own six package names in `Cargo.lock` ([research R1](research.md)). They also showed that the renderer draws the glow of the mark ([research R5](research.md)).

## Technical Context

| Item | Decision |
|---|---|
| Language | Rust 2024, minimum 1.95 |
| Dependencies | No new crate and no new version. `Cargo.lock` gets the new names of the own packages. |
| Storage | The project file keeps format version 1. Only the value of `app` changes. The preferences get a new folder. |
| Tests | Unit tests in `io`, `ui-egui` and `apps/sketchanova`. Screenshots for SC-004. |
| Platforms | macOS, Windows and Linux. A test on Windows and Linux is not possible on this computer. |
| Performance | The application icon takes approximately 10 ms, one time at the start. |
| Constraints | Colours only from `theme.rs`. The SVG files of the mark are artwork with fixed colours, as the axis colours of the canvas are. No panic paths. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass | Pass. No geometry changes. SC-001 compares the export. |
| II. Spec before code | Pass | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass | Pass. The file rules are in `io` (L3), the dialogs and the mark in `ui-egui` (L5), the preferences folder in the application. |
| IV. Never crash | Pass | Pass. Old files, old preferences and the clipboard are hostile input. Each failure gives a message or the standard settings. |
| V. Tested logic, lean code | Pass | Pass. One small new module for the preferences. All other changes are in current functions. |
| Colour rule | Pass | Pass with one note. The mark keeps its own colours. A test compares `#9FE0FF` and `#E50000` in the artwork with the theme tokens. |
| VI. Clean-room | Pass | Pass. The mark is own work. The user approves the text of `LICENSE-BRAND` with this plan ([contracts/licence.md](contracts/licence.md)). |

## Project Structure

### Documentation

- [research.md](research.md): decisions R1 to R9
- [data-model.md](data-model.md): the project file, the clipboard, the preferences and the start projects
- [contracts/mark.md](contracts/mark.md): the geometry and the use of the mark
- [contracts/licence.md](contracts/licence.md): the proposed text of `LICENSE-BRAND` and `NOTICE`
- [quickstart.md](quickstart.md): the validation steps
- [review.md](review.md): the independent review and the result of each finding
- [`mark/`](mark/): the drawings

### Source code

| File | Change |
|---|---|
| All `Cargo.toml`, all `use` lines | `sketchcraft-*` becomes `sketchanova-*` |
| `apps/sketchcraft/` | Becomes `apps/sketchanova/` |
| `apps/sketchanova/src/main.rs` | Title, application name, application icon, call of the preferences step |
| `apps/sketchanova/src/preferences.rs` (new) | Copies the old preferences one time |
| `crates/io/src/lib.rs` | Writes the new application name, accepts the two names, new messages |
| `crates/io/src/clipboard.rs` | Writes the new key, accepts the two keys |
| `crates/ui-egui/src/lib.rs` | File filter, Save As name, messages, start projects, export of `app_icon` |
| `crates/ui-egui/src/export.rs` | The loop in `ask_path` that protects an existing file becomes a function for the two file dialogs |
| `crates/ui-egui/src/menu_bar.rs` | The mark beside the name in the menu bar and in About |
| `crates/ui-egui/src/scene_tree_icons.rs` | `app_icon()` |
| `assets/brand/` (new) | `app-icon.svg`, `mark.svg`, `mark-small.svg` |
| `assets/samples/` | `Flange 01.sketchanova`, `Application mark.sketchanova`, `README.md`, a new baseline image |
| `specs/014-element-class-colours/` | The old baseline image, because it shows the old name |
| `crates/io/tests/fixtures/` | `Flange 01.sketchcraft`, moved without a change of its content |
| `scripts/third-party-licenses.sh`, `THIRD-PARTY-LICENSES.txt` | The new name in the header |
| `LICENSE-MIT`, `LICENSE-BRAND`, `NOTICE`, `ATTRIBUTION.md`, `DISCLAIMER.md` | The new name, the terms of the mark |
| 42 icon SVG files | The licence identifier in the first line |
| `README.md`, `AGENTS.md`, `docs/architecture.md`, `.specify/memory/constitution.md` | The new name. The constitution gets version 1.2.1. |

**Structure Decision**: The current structure stays. The folders in `crates/` have no product name, so they do not change.

## Delivery sequence after approval

Work on the branch `018-sketchanova-name-and-mark`. It starts at the current commit. Write `tasks.md` first.
Each step is one commit, and all workspace checks pass after each step.

1. **Name and compatibility (Stories 1 and 2)**: The rename, the project file, the clipboard, the dialogs and the preferences ([research R2](research.md)). This step also moves the Flange 01 files, because two tests read them.
2. **Documents and licences (Story 2)**: README, licence files, SVG headers and agent instructions.
3. **Mark (Story 3)**: `assets/brand/`, the application icon, the menu bar and About.
4. **Samples (Story 5)**: The mark project, the start projects, the new baseline image and the tests.
5. **Verification**: The workspace checks, the [quickstart](quickstart.md) and the screenshots for the user (SC-004).
6. **Merge**: Merge locally with `--no-ff`. The specification status is then "Implemented, Story 4 open".
7. **Repository (Story 4)**: A separate operation after the merge. Ask the user for the rename and for the push ([research R9](research.md)). After the check of the addresses, the status becomes "Implemented".

## Work packages

| Package | Files | Class |
|---|---|---|
| A. Name and compatibility | All tracked files, but no document of package B. The Flange 01 files. | Tactical |
| B. Documents and licences | `*.md` outside `specs/` and `assets/samples/`, licence files, SVG headers, the licence script | Routine |
| C. Mark | `assets/brand/`, `scene_tree_icons.rs`, `menu_bar.rs`, `main.rs`, the export line in `lib.rs` | Tactical |
| D. Samples | `assets/samples/` with its README, `lib.rs` of `ui-egui`, tests in `io` | Tactical |
| E. Independent test and review | None, reports only. A different model family than the author. | Strategic |

The packages run one after the other in the sequence A, B, C, D, E. Package B changes SVG files that the program contains, and C and D compile the same package. Work in parallel in one worktree gives commits that nobody tested alone.

Package A uses only tracked text files. It does not replace text in generated files, and it does not change the symbolic links `CLAUDE.md` and `GEMINI.md`.

## Risks

| Risk | Action |
|---|---|
| A test start on this computer creates the new preferences too early. The first real start then ignores later changes in the old preferences. | Start each test with a temporary home directory ([quickstart](quickstart.md)). |
| The worktree `fiddler` has the old names. Its merge will have conflicts. | Merge or rebase that work after 018. Do not change it in this feature. |
| Some tests use the first start tab as Mounting plate. | Only these tests get a helper with their current projects. The other tests use the real start tabs ([research R7](research.md)). |
| The redirect of GitHub stops if a new repository gets the old name. | Do not create a repository with the name SketchCraft again. |
| A trademark search has a negative result. | FR-018 stops the public release. A second rename uses the same compatibility rules. |

## Complexity Tracking

No violation.
