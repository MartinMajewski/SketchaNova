# Tasks for 038 — Main menu on macOS

Paths start at the repository root. UI paths below start at `crates/ui-egui/src/`.
Use [the menu contract](contracts/menu.md) and [the validation guide](quickstart.md).

## Phase 1 — Setup

- [ ] T001 Add macOS dependencies to apps/sketchanova/Cargo.toml and crates/ui-egui/Cargo.toml. Update Cargo.lock. Run scripts/third-party-licenses.sh to regenerate THIRD-PARTY-LICENSES.txt. Examine the licence results.

## Phase 2 — Shared commands

- [ ] T002 Extract the shared labels, availability and shortcut rules in menu_bar.rs and lib.rs. Test the six menus, disabled entries and text input. Preserve the integrated layout.

## Phase 3 — US1, identify the active application (P1)

**Test** — Start the normal and renamed executables. Switch to Finder and back ten times. Cancel Quit with two changed projects.

- [ ] T003 [P] [US1] Set the process name in apps/sketchanova/src/main.rs. Keep the default menu off.
- [ ] T004 [P] [US1] In macos_menu.rs, construct the application menu. Test the ID map and event order from [data-model.md](data-model.md) for NativeMenu.items and UI.pending. Restore the previous handler on exit.
- [ ] T005 [US1] Install the menu in lib.rs on the main thread. Verify the title on activation. Route events through the existing command and close checks. Test Cancel, Save All, failed saves and Discard All. Record direct launch results in specs/038-macos-menu/verification.md before US2.

## Phase 4 — US2, move all menus to macOS (P2)

**Test** — Select System. Verify all six menus, a static window bar and exactly one action per shortcut. Restart and verify System.

- [ ] T006 [P] [US2] Add Settings.main_menu from [data-model.md](data-model.md) to settings.rs. Test old preferences and both modes. Keep the choice specific to macOS.
- [ ] T007 [P] [US2] In menu_bar.rs, draw the static mark, name and build label. Test the bar height, narrow widths and absence of menu controls.
- [ ] T008 [US2] In macos_menu.rs and lib.rs, install the full menu. Synchronize dynamic labels and shortcut ownership. Test text Undo, drag locks, dialogs, disabled commands and rapid input.

## Phase 5 — US3, restore the integrated menu (P3)

**Test** — Switch both ways five times. Restart in Integrated mode. Simulate a failed switch and retry.

- [ ] T009 [US3] In macos_menu.rs and lib.rs, implement replacement and recovery for SketchApp.active_menu and SketchApp.effective_mode per [data-model.md](data-model.md). Reject obsolete events. Test failed construction, failed verification, error display and preference retention.
- [ ] T010 [US3] In settings.rs and lib.rs, test the return to Integrated, persistence and preservation of tabs, selection and history.

## Phase 6 — Verification

- [ ] T011 Update docs/architecture.md and the menu references in specs/003-main-menu/spec.md and specs/004-datamodel-and-file-operations/research.md. Preserve D15 as history.
- [ ] T012 Run the workspace, licence and release checks. Follow specs/038-macos-menu/quickstart.md with temporary sample copies. Save screenshots, build number, results and limits in specs/038-macos-menu/verification.md.

## Dependencies and implementation strategy

Complete setup and shared commands first. Deliver US1 before US2 and US2 before US3. Commit each story after its tests. Complete verification last.

## Parallel examples

US1 permits T003 and T004 in separate files. US2 permits T006 and T007 in separate files.
For US3, prepare the restart test while the recovery tests run. Keep one writer for lib.rs.
