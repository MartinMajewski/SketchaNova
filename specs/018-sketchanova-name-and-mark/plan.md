# Implementation Plan: SketchaNova name and mark

**Branch**: `018-sketchanova-name-and-mark` | **Date**: 2026-12-22 | **Spec**: [spec.md](spec.md)

**Status**: Draft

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
| Constraints | Colours only from `theme.rs`, but the SVG files of the mark contain their own colours. No panic paths. |

## Constitution Check

| Principle | Before research | After design |
|---|---|---|
| I. Precision | Pass | Pass. No geometry changes. SC-001 compares the export. |
| II. Spec before code | Pass | Pass. The specification is approved. Code starts after the approval of this plan. |
| III. Layers | Pass | Pass. The file rules are in `io` (L3), the dialogs and the mark in `ui-egui` (L5), the preferences folder in the application. |
| IV. Never crash | Pass | Pass. Old files, old preferences and the clipboard are hostile input. Each failure gives a message or the standard settings. |
| V. Tested logic, lean code | Pass | Pass. One small new module for the preferences. All other changes are in current functions. |
| VI. Clean-room | Pass | Pass. The mark is own work. The user approves the text of `LICENSE-BRAND` with this plan ([contracts/licence.md](contracts/licence.md)). |

## Project Structure

### Documentation

- [research.md](research.md): decisions R1 to R9
- [data-model.md](data-model.md): the project file, the clipboard, the preferences and the start projects
- [contracts/mark.md](contracts/mark.md): the geometry and the use of the mark
- [contracts/licence.md](contracts/licence.md): the proposed text of `LICENSE-BRAND` and `NOTICE`
- [quickstart.md](quickstart.md): the validation steps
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
| `crates/ui-egui/src/lib.rs` | File filter, Save As name, messages, start projects |
| `crates/ui-egui/src/menu_bar.rs` | The mark beside the name in the menu bar and in About |
| `crates/ui-egui/src/scene_tree_icons.rs` | `app_icon()` |
| `assets/brand/` (new) | `app-icon.svg`, `mark.svg`, `mark-small.svg` |
| `assets/samples/` | `Flange 01.sketchanova`, `Application mark.sketchanova`, `README.md` |
| `crates/io/tests/fixtures/` | `Flange 01.sketchcraft`, moved without a change of its content |
| `scripts/third-party-licenses.sh`, `THIRD-PARTY-LICENSES.txt` | The new name in the header |
| `LICENSE-MIT`, `LICENSE-BRAND`, `NOTICE`, `ATTRIBUTION.md`, `DISCLAIMER.md` | The new name, the terms of the mark |
| 42 icon SVG files | The licence identifier in the first line |
| `README.md`, `AGENTS.md`, `docs/architecture.md`, `.specify/memory/constitution.md` | The new name. The constitution gets version 1.2.1. |

**Structure Decision**: The current structure stays. The folders in `crates/` have no product name, so they do not change.

## Delivery sequence after approval

Each step is one commit, and all workspace checks pass after each step.

1. **Name and compatibility (Stories 1 and 2)**: The rename, the project file, the clipboard, the dialogs and the preferences. These parts must be in one commit ([research R2](research.md)).
2. **Documents and licences (Story 2)**: README, licence files and agent instructions.
3. **Mark (Story 3)**: `assets/brand/`, the application icon, the menu bar and About.
4. **Samples (Story 5)**: The mark project, the start projects and the tests.
5. **Verification**: The workspace checks, the [quickstart](quickstart.md) and the screenshots for the user (SC-004).
6. **Merge**: Set the specification status, merge locally with `--no-ff`.
7. **Repository (Story 4)**: Ask the user. Then rename the repository, change the remote address and push ([research R9](research.md)).

## Work packages

| Package | Files | Depends on | Class |
|---|---|---|---|
| A. Name and compatibility | All, but no document of package B | None | Tactical |
| B. Documents and licences | `*.md` outside `specs/`, licence files, SVG headers, the licence script | A | Routine |
| C. Mark | `assets/brand/`, `scene_tree_icons.rs`, `menu_bar.rs`, `main.rs` | A | Tactical |
| D. Samples | `assets/samples/`, `lib.rs` of `ui-egui`, tests in `io` | A | Tactical |
| E. Independent test and review | None, reports only | B, C, D | Strategic, a different model family than the author |

B, C and D use different files, but C and D compile the same package. Thus C and D run one after the other in one worktree. B runs in parallel.

## Risks

| Risk | Action |
|---|---|
| A test start on this computer creates the new preferences too early. The first real start then ignores later changes in the old preferences. | Start each test with a temporary home directory ([quickstart](quickstart.md)). |
| The worktree `fiddler` has the old names. Its merge will have conflicts. | Merge or rebase that work after 018. Do not change it in this feature. |
| 28 tests use the first start tab as Mounting plate. | One test helper gives these tests their current projects. The tests keep their checks ([research R7](research.md)). |
| The redirect of GitHub stops if a new repository gets the old name. | Do not create a repository with the name SketchCraft again. |
| A trademark search has a negative result. | FR-018 stops the public release. A second rename uses the same compatibility rules. |

## Complexity Tracking

No violation.
