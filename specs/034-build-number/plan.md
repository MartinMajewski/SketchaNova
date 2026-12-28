# Implementation Plan: Show the build number

**Branch**: `034-build-number` | **Date**: 2026-12-28 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this document on 2026-12-28, with the UTC format.

## Summary

A Cargo build script in `apps/sketchanova` makes the build label from the clock. The application gives the label to the user interface.

## Constitution Check

All principles pass. There is no new dependency. No crate below L5 changes.

## Design decisions

1. **Location of the script**: `apps/sketchanova/build.rs`. Only the small application crate compiles again for a new number.
2. **Time**: the script runs before Cargo compiles the application crate. It reads the clock with the standard library. A short function changes the seconds since 1970 into the UTC date.
3. **When the script runs**: `cargo::rerun-if-changed` names the sources of the workspace, `assets`, `Cargo.toml` and `Cargo.lock`. With no change, Cargo does not run the script.
4. **Transfer**: the script sets `SKETCHANOVA_BUILD`. `main.rs` reads it with `env!` and gives it to `SketchApp::with_system`. Tests of the user interface use a fixed label.
5. **Menu bar**: after the menus, a layout from right to left shows the label in `text_dim`. The label shows only if its width and one space fit into the remaining width.
6. **Test of the date**: the date function is in `apps/sketchanova/src/build_number.rs`. The build script and the tests of the application crate include this file.

## Project Structure

| File | Change |
|---|---|
| `apps/sketchanova/build.rs`, `src/build_number.rs` | The script, the date function and its test |
| `apps/sketchanova/src/main.rs` | The transfer of the label |
| `crates/ui-egui/src/lib.rs`, `src/menu_bar.rs` | The label in About and in the menu bar, and the tests |
| `docs/glossary.md`, `crates/ui-egui/src/glossary.rs` | The term "Build number" |
| `specs/003-main-menu/` | References to this specification |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Known times give the correct text: 1970-01-01, a leap day and the last second of a year | FR-002 |
| About shows the label | FR-004 |
| The label is at the right end in a wide bar and absent in a narrow bar | FR-005 |
| Two builds with a source change, and one build without a change | FR-001, FR-003 |

## Second Brain

Policy 10.49 "Build Numbers" goes into `06 Standards/Software Engineering/Development Workflow.md` on a feature branch. The merge into `main` needs the approval of the user.
