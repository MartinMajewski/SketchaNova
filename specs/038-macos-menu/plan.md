# Implementation Plan: Main menu on macOS

**Branch** `038-macos-menu` · **Date** 2026-12-28 · [Approved specification](spec.md)

**Status** — The user approved the plan on 2026-12-28. The independent review awaits a separate user request.

## Summary

Keep the integrated menu as the default. Install a native application menu in both modes. In System mode, move the other five menus to macOS. Keep the window bar, application mark, name and build label. Route all commands through the current application logic.

## Technical Context

- Rust 1.95, edition 2024. Desktop workspace with eframe 0.37 and winit 0.30.
- Use muda 0.22.0 and safe Apple framework bindings on macOS only. See [research](research.md).
- Store one preference in the existing application settings. See [state and transitions](data-model.md).
- Update menu items only when their state changes. Switch modes on the next repaint without a restart or timer.
- Use unit tests, UI tests and direct launch tests on macOS. Keep Windows and Linux free of the new dependencies and controls.

## Constitution Check

Before design, the user approved the specification. The scope covers the desktop entry point and layer 5 only. Model precision and file formats stay unchanged.

After design, no exception is necessary. Use safe APIs and explicit errors. Keep the existing theme for the window. Add tests in the affected crates. Verify all dependency licences before acceptance. If a dependency fails the licence check, stop its integration.

## Project Structure

### Documentation

Use the [menu contract](contracts/menu.md) and [validation guide](quickstart.md). Update the architecture and the cross-references in specifications 003 and 004 with the implementation. Preserve the reason for decision D15.

### Source Code

1. **Application menu and safe Quit (P1, FR-001, FR-002, FR-009).** In apps/sketchanova, link Info.plist with the application name into the executable ([research](research.md)). Keep the default menu off. In crates/ui-egui/src/macos_menu.rs, install the application menu from SketchApp::with_system. Keep test constructors independent of AppKit. Verify direct starts, focus and safe Quit before the full menu.
2. **System mode (P2, FR-003 to FR-008).** In settings.rs, add the preference and controls. In menu_bar.rs, share labels, shortcuts and command availability. Extract the static mark and build label layout. In lib.rs, process native events at the existing shortcut stage and call apply once. Synchronize menu state after UI changes.
3. **Return and recovery (P3, FR-004, FR-007, FR-010, FR-011).** Replace the full menu with the application menu. Restore window controls. Test repeated changes, obsolete events and startup recovery. Keep native code behind the macOS target condition.
4. **Verification.** Test old preferences, both modes, labels, shortcut ownership, disabled commands, save failures and menu replacement. Regenerate THIRD-PARTY-LICENSES.txt with the project script after Cargo.lock changes. Run all checks in the validation guide. Attach screenshots and record any platform limits.

## Complexity Tracking

No new layer, project format, command catalogue or background thread is necessary.
