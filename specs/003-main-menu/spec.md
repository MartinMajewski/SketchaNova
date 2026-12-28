# Feature Specification: Main menu bar

**Feature Branch**: `003-main-menu`

**Created**: 2026-12-10

**Status**: Implemented (revision 5)

**Changed by [specification 022](../022-undo-redo/spec.md)**, FR-011 to FR-013: the menu bar also has the Edit menu with Undo and Redo, between Project and View.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-010: Help contains Glossary and not "Coming later". This changes FR-006.

**Changed by [specification 034](../034-build-number/spec.md)**: the version in About includes the build number (FR-011). The menu bar shows the same label at the right end if the space is sufficient (FR-002).

**Input**: User description: "Menu: At the top-most position introducing a menu containing "SolidCraft" (About, Settings, Update, Quit), "Project" (New, Open, Open Recent, Project Settings, Close Project), View (TBA), Window (TBA), Help (TBA)."

## Context

The application has no main menu bar. The ribbon holds the sketch and export commands (spec 002). Application commands and project commands have no location. Examples are Quit, About and Open. This feature adds a menu bar at the top-most position of the window. The menu bar holds the application commands and the project commands. The ribbon content does not change.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Manage projects from the menu (Priority: P1)

The user opens the Project menu. The user makes a new project, closes the current project, or starts one of the other project commands.

**Why this priority**: The project commands are the main reason for the menu. Users expect New and Close Project in a menu, with the standard shortcuts.

**Independent Test**: Use Project > New two times and Project > Close Project one time. Make sure that the project tab bar shows one new tab more than at the start, and that the correct tab is active.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user selects Project > New, **Then** a new empty project opens in a new tab, and this tab becomes active.
2. **Given** two projects are open, **When** the user selects Project > Close Project, **Then** the active project closes, and a different open project becomes active.
3. **Given** one project is open, **When** the user selects Project > Close Project, **Then** the project closes, and a new empty project replaces it.
4. **Given** the application is open, **When** the user pushes the shortcut of New or of Close Project, **Then** the result is the same as the selection in the menu.
5. **Given** the Project menu is open, **When** the user looks at Open, Open Recent and Project Settings, **Then** each command shows its state (see FR-007), and its shortcut if it has one.

---

### User Story 2 - Application commands (Priority: P1)

The user opens the SketchCraft menu. The user reads the application information, or stops the application.

**Why this priority**: Each desktop application must have a known location for About and Quit.

**Independent Test**: Select SketchCraft > About and read the name and the version. Close the window. Then start the application and select SketchCraft > Quit.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user looks at the top-most row, **Then** the first menu title is the "◆ SketchCraft" logo, and the project tab bar is the full-width second row.
2. **Given** the application is open, **When** the user selects SketchCraft > About, **Then** a window shows the application name, the version, the licence and a reference to the NOTICE file.
3. **Given** the About window is open, **When** the user clicks Close or pushes Esc, **Then** the About window closes.
4. **Given** the application is open, **When** the user selects SketchCraft > Quit, or pushes the Quit shortcut, **Then** the application stops.
5. **Given** the SketchCraft menu is open, **When** the user looks at Settings and Update, **Then** each command shows its state (see FR-007).

---

### User Story 3 - Placeholder menus (Priority: P2)

The menu bar shows View, Window and Help. Their content comes in later specifications.

**Why this priority**: The full menu structure is visible from the start. Later specifications then have a fixed location for their commands.

**Independent Test**: Open View, Window and Help one after the other. Make sure that each menu opens and tells the user that its content comes later.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user opens View, Window or Help, **Then** the menu shows one disabled entry "Coming later".
2. **Given** a menu is open, **When** the user moves the pointer to a different menu title, **Then** the different menu opens and the first menu closes.

---

### Edge Cases

- If a menu is open and the user clicks on the canvas, the menu closes. The click does not select an element and does not start a tool action.
- If a menu is open and the user pushes Esc, the menu closes. The active tool does not stop with this Esc.
- If a menu is open and the user pushes a menu shortcut, the shortcut operates, and the menu closes. (User decision.)
- If a text field has the focus and the user pushes a menu shortcut, the menu shortcut operates. Exception: a shortcut that is also a text edit shortcut stays with the text field.
- If the window has the minimum size (960 × 600 points), all five menu titles are visible. The card layout rules of spec 002 (SC-006) stay true.
- If the user selects a "Coming later" command, nothing occurs.
- If the About window is open and the user pushes Esc, the About window closes. The active tool does not stop with this Esc. A menu shortcut does nothing while the About window is open.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The window MUST show a menu bar at the top-most position. The project tab bar MUST move to the second row, below the menu bar, with the full window width.
- **FR-001a**: The title of the SketchCraft menu MUST show the current SketchCraft logo, the "◆ SketchCraft" mark in the accent colour. The project tab bar MUST NOT show this mark. (User decision.)
- **FR-002**: The menu bar MUST show these menus in this sequence: SketchCraft, Project, View, Window, Help.
- **FR-003**: The SketchCraft menu MUST contain these commands in this sequence: About, a separator, Settings, Update, a separator, Quit.
- **FR-004**: The Project menu MUST contain these commands in this sequence: New, Open, Open Recent, a separator, Save, Save As, a separator, Project Settings, a separator, Delete Current Page, a separator, Close Project. (Spec 004 added Save, Save As and Delete Current Page.)
- **FR-005**: Open Recent MUST be a submenu. While no saved project exists, it MUST show one disabled entry "No recent projects".
- **FR-006**: Window and Help MUST each contain one disabled entry "Coming later". View contains the three commands for the interface size (changed by specification 017, FR-017).
- **FR-007**: A command without a function in this feature MUST show as disabled with the text "Coming later". These commands are Update and Project Settings. (Spec 004 enabled Open, and spec 019 enabled Settings.) Open Recent is a submenu (FR-005). A later specification delivers the project file with save, open and the recent list. (User decision.)
- **FR-008**: New MUST do the same function as the "+" button in the project tab bar.
- **FR-009**: Close Project MUST do the same function as the "×" button of the active project tab.
- **FR-010**: Quit MUST stop the application. The application MUST save the ribbon preferences before it stops, as it does when the user closes the window.
- **FR-011**: About MUST open a window with the application name, the version, the licence names (MIT or Apache-2.0) and a reference to the NOTICE file.
- **FR-012**: Each enabled command MUST show its shortcut in the menu. The shortcuts are: New `Cmd/Ctrl+N`, Open `Cmd/Ctrl+O`, Save `Cmd/Ctrl+S`, Save As `Cmd/Ctrl+Shift+S`, Close Project `Cmd/Ctrl+W`, Quit `Cmd/Ctrl+Q`. Settings (`Cmd/Ctrl+,`) shows its shortcut when it becomes enabled.
- **FR-013**: A shortcut MUST NOT do a function while its command is disabled.
- **FR-014**: Menu shortcuts MUST NOT use a key that the ribbon or the command search uses (spec 002: `S` with no modifier, `Cmd/Ctrl+K`, Esc).
- **FR-015**: The menus MUST use the menu look of spec 002 (the card look of menus and popups).
- **FR-016**: The menu bar MUST be in the window on all platforms, macOS included. It MUST NOT use the macOS system menu bar. (User decision.) On macOS, [038](../038-macos-menu/spec.md) replaces this requirement.
- **FR-017**: The menu bar MUST NOT contain ribbon commands. A sketch or export command goes into the ribbon with the rules of spec 002 (FR-026 to FR-035).
- **FR-018**: All menu text MUST obey ASD-STE100, except names and shortcuts.

### Key Entities

- **Menu**: A title in the menu bar and a list of entries.
- **Menu entry**: A command, a separator or a submenu. A command has a label, a state (enabled or "Coming later") and an optional shortcut.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: The user can get to each menu command with a maximum of 2 clicks (3 clicks for Open Recent entries).
- **SC-002**: 100% of the enabled menu commands also operate with their shortcut.
- **SC-003**: At 960 × 600 points and at 1440 × 900 points, all five menu titles are fully visible, and no card touches the menu bar.
- **SC-004**: The menu bar uses a maximum of 32 points of the window height (28 before specification 017).
- **SC-005**: A new user finds Quit, About, New and Close Project in less than 5 seconds each.

## Assumptions

- The first menu is the SketchCraft menu. The user wrote "SolidCraft" by mistake. (User confirmed.)
- The logo is the current text mark "◆ SketchCraft". It is not a new brand asset. When original logo artwork exists, it replaces the text mark (see LICENSE-BRAND).
- No project has unsaved changes yet, because this application cannot save. Thus Close Project and Quit do not ask for a confirmation. The save specification adds the confirmation.
- Update does not connect to a network in this feature. A later specification defines the update source.
- Settings opens the application settings. Project Settings opens the settings of the active project (for example, the display unit). Both get their content in later specifications.
- The content of View, Window and Help is TBA. Later specifications add it, with one location for each command, as in spec 002.
