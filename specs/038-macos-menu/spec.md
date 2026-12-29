# Feature Specification: Main menu on macOS

**Feature Branch**: `038-macos-menu`

**Created**: 2026-12-28

**Status**: Implemented. The user approved the specification and the merge on 2026-12-28.

**Input**: Show the SketchaNova application menu on macOS. Let the user select the location of the main menu. Keep the application mark, name and build label in the window.

## User Scenarios & Testing

### User Story 1 - Identify the active application (Priority: P1)

When I switch to SketchaNova, I want the macOS menu bar to identify the active application. I want to quit safely from that menu.

**Why this priority** — The previous application can appear to have focus. The previous default system menu also let Quit bypass the question about unsaved changes.

**Independent test** — Start SketchaNova with the default settings. Switch to Finder and back. Change a temporary copy of Flange 01. Select Quit in the macOS menu bar.

**Acceptance scenarios**

1. On first activation, the macOS menu bar shows SketchaNova beside the Apple menu. The window retains its full menu.
2. When Finder has focus, Finder has its own menus. When SketchaNova has focus again, its application menu returns.
3. When the project has unsaved changes, Quit asks for a decision. Cancel keeps the project open with all changes.

### User Story 2 - Move the main menu to macOS (Priority: P2)

I want to use the macOS menu bar for every main menu command. I still need the application name and build label in the window.

**Why this priority** — This choice gives Mac users access to all commands in one place.

**Independent test** — Open a temporary copy of Flange 01. In Settings, set Main menu to System. Compare the menus and the window before and after the change.

**Acceptance scenarios**

1. As soon as I select System, all six menus appear in the macOS menu bar. No menu opens from the window bar.
2. The application mark and name stay on the left. The build label stays on the right if space permits. The project tabs stay in position.
3. After I change the project, Edit shows the current Undo step. One selection of Undo reverses one step.
4. After a restart, System stays active. The SketchaNova menu still gives access to Settings.

### User Story 3 - Restore the integrated menu (Priority: P3)

I want to return to the original window layout without a restart.

**Why this priority** — The user must be able to reverse the choice from either mode.

**Independent test** — In System mode, open Settings from the macOS menu. Select Integrated and restart the application.

**Acceptance scenarios**

1. All six menus return to the window immediately. The application name opens its menu again.
2. Only the SketchaNova application menu remains from the six menus in the macOS menu bar. This state persists after a restart.

### Edge Cases

- With no project open, Settings stays available. Project commands keep their usual limits.
- With two changed projects, test Quit and ⌘ Q separately. If a save fails or the user cancels it, the application stays open.
- While a dialog requires a decision, a system command cannot bypass it. A shortcut in a text field keeps its usual effect.
- If the system cannot show the full menu, keep the integrated commands available. Tell the user why the switch failed.

## Requirements

### Functional Requirements

- **FR-001** — On macOS, each time SketchaNova becomes active, it must show its own application menu under the exact name “SketchaNova”. This applies to direct starts of the executable and to switches between applications.
- **FR-002** — In both modes, the system application menu must include About, Settings, Update and Quit. Update stays disabled. Use the usual macOS names for About SketchaNova and Quit SketchaNova.
- **FR-003** — On macOS only, Settings must offer “Main menu” with “Integrated” and “System”. New users and users without a saved choice start with Integrated.
- **FR-004** — In Integrated mode, keep the full window menu unchanged. Of the six main menus, show only the application menu in the macOS menu bar.
- **FR-005** — In System mode, show SketchaNova, Project, Edit, View, Window and Help in that order in the macOS menu bar. Show each menu once.
- **FR-006** — In System mode, keep the window bar at its usual height. Keep the application mark and name as a static label. Remove all menu controls and their click areas from that bar. In both modes, keep the build label rules of [034](../034-build-number/spec.md).
- **FR-007** — Apply each choice immediately. Remember it across restarts for all projects. Preserve open tabs, selection, project data, unsaved changes and Undo history.
- **FR-008** — Keep the commands, submenus, shortcuts, dynamic labels and availability of the integrated menu in the system menu. Apply the same rules for the active project, text fields and dialogs. Each command must run only once per user action.
- **FR-009** — All Quit commands and ⌘ Q must use the same checks as a window close. For unsaved changes, offer Save All, Discard All and Cancel. Only a successful Save All or explicit Discard All permits exit with those changes.
- **FR-010** — If the switch fails, retain access to the integrated menu and report the failure. Keep the last successful choice.
- **FR-011** — Keep the menus and Settings on Windows and Linux unchanged.

### Key Entities

- **Main menu preference** — One application setting on the Mac. It does not belong to a project.

## Success Criteria

### Measurable Outcomes

- **SC-001** — In each mode, ten switches to another application and back give the correct application menu ten times.
- **SC-002** — Five complete changes from Integrated to System and back require no restart. No menu disappears or occurs twice in the same bar.
- **SC-003** — Every main menu command has the same effect and availability in both modes. One shortcut never causes two actions.
- **SC-004** — In both modes, all tests of Cancel and failed saves keep the application open. No unsaved change is lost.
- **SC-005** — After one restart per mode, the selected mode returns. The window bar retains the mark, name and build label under the same space rules.

## Assumptions

- This request replaces [003, FR-016](../003-main-menu/spec.md) on macOS. The window bar stays in both modes.
- [004, FR-047](../004-datamodel-and-file-operations/spec.md) still applies. [Decision D15](../004-datamodel-and-file-operations/research.md#d15-close-and-quit-with-changes) records the previous loss of unsaved changes.
- macOS controls the appearance of system menus. The existing design rules apply to the window. The ribbon and context menus stay in the window.
