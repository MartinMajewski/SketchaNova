# Feature Specification: Ribbon menu structure and content rules

See [specification 044](../044-polygon-tool/spec.md) for the Polygon command and its two modes.

**Feature Branch**: `002-ribbon-structure`

**Created**: 2026-12-10

**Status**: Implemented (revision 8)

**Changed by [specification 040](../040-arc-tool/spec.md)**, FR-016 to FR-024. Arc is one implemented command in Sketching › Sketch › Draw.
Its tool modes are Three Points and From Centre. The mode menu also applies to the command row in the category menu.
A chevron adds 24 points to the command width. The mode buttons do not count as promoted commands.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-025: the side cards have no grip mark. This changes FR-023.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: User description: "Ribbon menu structure and content rules", with these user decisions:
1. A workspace button is at the far left, as in SolidCraft. The workspaces are **Sketching** and **Exporting**. A later **Engraving** workspace can control a laser engraver directly.
2. The first ribbon tab is **Sketch**. It holds all tools to make and change a sketch: sketch tools (primitives), modifiers (cut, boolean operations, extend), constraints (dimensions, horizontal, vertical, perpendicular) and alignment (mirror, patterns, place next to).
3. The second ribbon tab is **Analyse**. It holds all tools to check the sketch: measure, constraint checks, open-edge checks.
4. Patterns and arrangement are alignment operations, thus they stay together. Voronoi, gear, spiral and lattice generators are macros that make primitives. A pattern of the user's own shape along a spiral is an alignment operation.
5. Export will be a large process (slices by layer, custom frames, batch export). Thus export gets its own workspace.
6. The panels float, as in SolidCraft. The panels do not move, collapse or detach in this feature, but they show this possibility from the start.
7. An Analyse tool shows its own content in the properties panel on the right side. A later spec decides what this content does: it shows the findings only, it fixes the findings, or it gives steps to fix the findings.
8. Selection has two functions. When no tool is active, selection is the first step, and context-sensitive actions can follow (for example, a special right-click menu). When a tool is active, selection is a step of that tool (for example, select a line for a pattern, or select alignment targets).
9. The first Sketch category has the name **Draw**. Helper lines have the name **Helper Geometry**.
10. The word "group" was ambiguous. Now it has one meaning only:
    - A **tree group** changes the scene tree. Selected elements get a common parent node, as in Affinity or Photoshop. The user can hide, deactivate, delete or move the group with all its children. "Group", "Create Group" and all related commands are in the layers panel.
    - A **geometric relation** replaces the second, ambiguous meaning of "group". It acts only on the position of elements on the sketch plane. For example, it can keep two lines at a near distance that a value controls. It is a proposed tool for later discussion. A later specification decides if this tool exists. If it exists, it goes into the Sketch tab.
11. "Hide" and "deactivate" have different effects on a layer or a tree group, and on all its children:
    - **Hide** has a visual effect only. The elements are not visible on the canvas. All processes still use them.
    - **Deactivate** excludes the elements from all processes, for example export and Analyse tools.

## Context

The ribbon is the band at the top of the window. It holds the commands for the current type of work. This specification gives:
- The **structure**: workspaces, tabs, categories and commands.
- The **content rules**. These rules tell where a command goes, or if it goes into the ribbon at all.
- The **command catalogue** of the Sketching workspace.
- The **floating layout** of the window. This layout changes together with the ribbon.

All later feature specifications that add a command must obey these rules.

Terms:
- **Workspace**: A mode for one stage of the work. Each workspace has its own ribbon tabs. All workspaces use the same open projects and pages.
- **Workspace button**: The control at the far left of the ribbon. It shows the current workspace and changes to a different workspace.
- **Tab**: A ribbon tab in a workspace, for example Sketch or Analyse.
- **Category**: A set of related commands in a tab, with a label, for example Modify.
- **Command**: An item that the user starts from the ribbon. A *tool* starts an interaction on the canvas, for example Line or Trim. An *action* changes the document immediately, for example Union.
- **Promoted command**: A command that the category shows directly. The category menu shows all commands of the category.
- **Contextual tab**: A tab that is visible only in its context, for example during text edit.
- **Card**: A floating panel. A card has round corners and a soft shadow. A card has a gap to the window edges and to other cards. The canvas is visible around a card.
- **Properties panel**: The card on the right side. It shows the settings of the selection, or the content of the active Analyse tool. It is also known as the inspector.
- **Helper geometry**: Geometry that helps the construction, for example a centre line or a guide line. The user can attach constraints to it. The export does not include it.
- **Hide**: A state of a layer or a tree group, and of all its children. The canvas does not show the elements. Export and the Analyse tools still use them.
- **Deactivate**: A state of a layer or a tree group, and of all its children. Export, the Analyse tools and all other processes do not use the elements.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Sketch with one tab (Priority: P1)

A maker draws a part for a laser cutter. The **Sketch** tab holds all commands for the sketch, in four categories, in the sequence of the work:
- **Draw**: lines, rectangles, circles, polygons and other primitives, and generators such as Voronoi or Gear.
- **Modify**: trim, extend, split, boolean operations, offset, fillet, move.
- **Constrain**: dimensions, horizontal, vertical, perpendicular.
- **Align**: mirror, patterns, align, distribute, place next to.

The user does not change the tab during the sketch work.

**Why this priority**: The sketch is the core of the application. One tab for all sketch work prevents frequent tab changes.

**Independent Test**: Draw a constrained mounting plate with four mirrored holes. Use only the Sketch tab. Count the tab changes. The result must be zero.

**Acceptance Scenarios**:

1. **Given** the Sketching workspace, **When** the user looks at the ribbon, **Then** the ribbon shows the workspace button at the far left, then the tabs **Sketch** and **Analyse**. The Sketch tab is open.
2. **Given** the Sketch tab, **When** the user looks at it, **Then** it shows the categories Draw, Modify, Constrain and Align, in this sequence. Each category shows its label and a maximum of 4 promoted commands. Each command has an icon and a short label.
3. **Given** a category with more commands than it shows, **When** the user opens the category menu, **Then** the menu shows all commands of the category with their shortcuts. The user can pin or unpin each command as a promoted command.
4. **Given** the pointer is on a command, **When** the tooltip opens, **Then** the tooltip shows the name, a description of one sentence and the shortcut.

---

### User Story 2 - Select first, or select in a tool (Priority: P1)

Selection has two functions:
- **No tool is active.** The user selects elements on the canvas or in the layers panel. The properties panel shows the settings of the selection. A right-click opens a context menu with actions for this selection type.
- **A tool is active.** The tool tells the user what to select, for example "Select the line to repeat" or "Select the alignment target". The selection is a step of the tool.

**Why this priority**: All commands use selection. A clear selection model prevents errors.

**Independent Test**: Select a line with no tool active and open the context menu. Then start Mirror and select a line as the mirror axis. Make sure that each selection does the correct function.

**Acceptance Scenarios**:

1. **Given** no tool is active, **When** the user clicks an element, **Then** the element is selected and the properties panel shows its settings.
2. **Given** no tool is active and a line is selected, **When** the user right-clicks the line, **Then** a context menu shows the actions for lines.
3. **Given** a tool is active, **When** the tool needs a selection, **Then** the tool shows a prompt that tells the user what to select. The tool accepts only applicable elements.
4. **Given** a tool is active, **When** the user pushes Escape, **Then** the tool stops and the selection returns to its first function. Only one tool is active at a time, and the ribbon marks it.

---

### User Story 3 - Analyse the sketch before export (Priority: P1)

Before export, the user opens the **Analyse** tab. The user measures distances and angles. The user runs checks: constraint status, open paths, duplicate lines, overlaps, features that are too small to cut. Each Analyse tool shows its own content in the properties panel. The canvas shows the findings.

**Why this priority**: A laser job with an open contour or a duplicate line causes loss of material and machine time. The checks make the application precise.

**Independent Test**: Use a sample sketch with one open contour and one duplicate line. Use only the Analyse tab. Find the two problems.

**Acceptance Scenarios**:

1. **Given** the Analyse tab, **When** the user looks at it, **Then** it shows the categories **Measure** and **Check**.
2. **Given** the user starts an Analyse tool, **When** the tool runs, **Then** the properties panel shows the content of this tool in place of the selection settings.
3. **Given** a check finds problems, **When** the result shows, **Then** the canvas highlights each finding and the properties panel lists each finding. **When** the check finds no problems, **Then** the properties panel tells the user that the check passed.
4. **Given** the user stops the Analyse tool, **When** the tool closes, **Then** the properties panel shows the selection settings again.

---

### User Story 4 - Change to the Exporting workspace (Priority: P1)

The sketch is complete. The user clicks the workspace button and selects **Exporting**. The ribbon shows the tabs of the Exporting workspace. The project, the pages and the layers do not change. The user returns to **Sketching**, and the last open tab of Sketching opens again.

**Why this priority**: The separate export workspace is a key decision of the user. The workspace button must exist from the start. Later export functions (slices by layer, custom frames, batch export) then have a location.

**Independent Test**: Change from Sketching to Exporting and back. Make sure that the ribbon changes, that the same project and page stay open, and that the last Sketching tab opens again.

**Acceptance Scenarios**:

1. **Given** the Sketching workspace, **When** the user opens the workspace button, **Then** a list shows Sketching and Exporting, each with an icon and a description of one line. The list marks the current workspace.
2. **Given** the user selects Exporting, **When** the ribbon changes, **Then** it shows the Exporting tabs. A later Exporting specification defines their content. Until then, they show "Coming later" commands.
3. **Given** the Exporting workspace, **When** the user selects Sketching, **Then** the last open Sketching tab opens. The selection and the view do not change.

---

### User Story 5 - Floating window layout (Priority: P1)

The canvas fills all of the window below the project tabs. The ribbon, the workspace button, the layers panel, the properties panel and the page strip float on the canvas as cards. The canvas is visible around each card. The cards do not move, collapse or detach in this feature. But their appearance shows that they are panels that can move.

**Why this priority**: The user specified this layout. It makes the application look modern and open.

**Independent Test**: Compare a screenshot with the click-dummy. No card touches a window edge or a different card. The page and the grid are visible in the gaps. Pan and zoom operate in the gaps.

**Acceptance Scenarios**:

1. **Given** the application is open, **When** the user looks at the window, **Then** the ribbon, layers panel, properties panel and page strip are separate cards. Each card has round corners, a soft shadow and a gap to the window edges and to the other cards.
2. **Given** the layers panel or the properties panel has little content, **When** it shows, **Then** the card height agrees with the content height. The canvas is visible below the card.
3. **Given** the pointer is in a gap between cards, **When** the user scrolls, pinches or drags, **Then** the canvas pans or zooms.
4. **Given** a side card, **When** the user looks at its header, **Then** the header shows a title and a grip mark. The grip mark has no function in this feature.

---

### User Story 6 - Contributors put new commands in the correct location (Priority: P2)

A contributor writes a specification for a new function. The contributor can be a person or an AI agent. The content rules tell the contributor if the function goes into the ribbon, and into which workspace, tab and category. The command catalogue shows the result.

**Why this priority**: Many specifications come from agents. Without rules, the ribbon becomes disordered.

**Independent Test**: Three contributors put the same five new commands into the ribbon with these rules. They must agree on the location.

**Acceptance Scenarios**:

1. **Given** a function that changes a setting of the selection (for example, stroke width), **When** the contributor uses the rules, **Then** the function goes into the properties panel, not into the ribbon.
2. **Given** a function that prepares files for production (for example, kerf compensation), **When** the contributor uses the rules, **Then** the function goes into the Exporting workspace.
3. **Given** a specification for a new command, **When** it is reviewed, **Then** it gives exactly one location (workspace, tab, category). The same change updates the catalogue.

---

### User Story 7 - Find a command by its name (Priority: P2)

An experienced user pushes the shortcut for command search. The user types a part of a name or a synonym, for example "round" for Fillet. The user starts the command from the result list. Each result shows its location, for example "Sketch › Modify". The search includes the commands of the current workspace.

**Why this priority**: The search makes experienced users faster. The ribbon operates without it.

**Independent Test**: Start 10 commands with the keyboard only.

**Acceptance Scenarios**:

1. **Given** the Sketching workspace, **When** the user types "fil" in the command search, **Then** Fillet is in the first three results, with "Sketch › Modify".
2. **Given** no command agrees with the text, **When** the result shows, **Then** the search shows "No command found" and starts nothing.

---

### User Story 8 - Contextual text commands (Priority: P3)

During text edit, a **Text** tab shows after the fixed tabs. It has a contextual mark and opens automatically. When the text edit stops, the tab goes away and the last tab opens again.

**Why this priority**: Rare commands stay out of the fixed tabs. Only text needs a contextual tab at the start.

**Independent Test**: Start a text edit and stop it. Make sure that the tab shows, opens, goes away, and that the last tab opens again.

**Acceptance Scenarios**:

1. **Given** the Analyse tab is open, **When** a text edit starts, **Then** the Text tab shows at the right of Analyse and opens. **When** the text edit stops, **Then** the Analyse tab opens again.

---

### Edge Cases

- **A tool needs a selection and there is no selection.** The tool starts and tells the user what to select.
- **A selection exists before the tool starts.** The tool uses the applicable elements of the selection, and asks only for the missing elements.
- **An action cannot operate on the current state** (for example, Union on open paths). The action is disabled. Its tooltip gives the reason.
- **The active layer is locked or hidden.** The drawing tools stay enabled. When the user starts one, a message tells the user about the layer state and offers to unlock or show the layer. A tool never draws into a locked layer.
- **A command is planned, but not available.** The ribbon and the search show it as disabled, with the mark "Coming later".
- **The user changes the workspace while a tool is active.** The tool stops, as with Escape. The application discards an incomplete element.
- **The user starts a different Analyse tool while one is active.** The new tool replaces the old tool in the properties panel.
- **A command agrees with two categories** (for example, a spiral generator in Draw, and a spiral pattern in Align). Rule R4 decides. A command that makes new primitives from parameters goes into Draw. A command that puts copies of the user's own elements into a pattern goes into Align.
- **Small window** (minimum 960 × 600 points). First, the ribbon hides the labels and shows icons only. Then the rightmost categories become single buttons. All commands stay available. The cards keep their gaps.
- **Two commands use the same shortcut.** The specification of the command must solve this conflict. One shortcut starts one command only.
- **The user pins a fifth command in a category.** The ribbon unpins the oldest pinned command and tells the user.

## Requirements *(mandatory)*

### Functional Requirements: workspaces and structure

- **FR-001**: The ribbon MUST start at the far left with a workspace button. The button shows the icon and the name of the current workspace and opens the workspace list.
- **FR-002**: The workspaces MUST be **Sketching** (default) and **Exporting**. All workspaces MUST use the same open projects, pages, layers, selection and view. Only the ribbon tabs change.
- **FR-003**: The Sketching workspace MUST have two fixed tabs in this sequence: **Sketch**, **Analyse**.
- **FR-004**: The Sketch tab MUST have the categories **Draw, Modify, Constrain, Arrange, Insert** in this sequence (Insert added by spec 004; Arrange was Align before spec 017). The Analyse tab MUST have the categories **Measure, Check**.
- **FR-005**: The Exporting workspace MUST exist. Its tabs and commands come from a separate Exporting specification. Until then, it MUST show a minimum of one tab with "Coming later" commands.
- **FR-006**: A category MUST show a maximum of 4 promoted commands. The category label MUST open a menu with all commands of the category. If a category has more than 8 commands, the menu MUST divide them under subheadings. The user MUST be able to pin and unpin promoted commands and to reset a category. The application MUST keep these settings after a restart.
- **FR-007**: Each command MUST have a label of 1 to 3 words in title case, an icon, a description of one sentence, and a keyboard shortcut if its specification gives one. The label MUST be unique in its workspace. The tooltip MUST show the description and the shortcut.
- **FR-008**: Each command MUST have one of these states: enabled, disabled with a reason, or "Coming later". Disabled and "Coming later" commands MUST look different and MUST NOT start.
- **FR-009**: A maximum of one tool MUST be active at a time. The ribbon MUST mark the active tool. Escape MUST stop the active tool.
- **FR-010**: A contextual tab MUST show at the right of the fixed tabs with a contextual mark. It MUST open when its context starts. It MUST close when its context stops, and the last tab MUST open again.
- **FR-011**: When the ribbon does not have sufficient space, it MUST first hide the labels from the right, one category at a time (spec 017, FR-011). Then it MUST change the rightmost categories into single buttons. All commands MUST stay available.
- **FR-012**: Command search MUST open with a keyboard shortcut and from a search field at the right end of the tab row. It MUST find names and synonyms in the current workspace. Each result MUST show its tab and category.

### Functional Requirements: selection

- **FR-013**: When no tool is active, a click on an element MUST select it. The properties panel MUST show the settings of the selection.
- **FR-014**: When no tool is active, a right-click on a selection MUST open a context menu with the actions for that selection type. The specification of each action defines its entry in the context menu.
- **FR-015**: When a tool is active and needs a selection, the tool MUST show a prompt that tells the user what to select. The tool MUST accept only applicable elements. A selection that exists before the tool starts MUST count as input to the tool if it is applicable.

### Functional Requirements: tree groups

- **FR-036**: The ribbon MUST NOT contain a command that changes the scene tree. Tree groups are in the layers panel (FR-027).
- **FR-037**: In the layers panel, the user MUST be able to put the selected elements into a new tree group. The group is a common parent node of the elements. A specification for the layers panel defines the details: hide, deactivate, delete and move of a group with all its children.
- **FR-038**: A geometric relation between elements (for example, a near distance that a value controls) MUST NOT use the label "Group". A later specification decides if this command exists. If it exists, rule R4 gives its category in the Sketch tab.
- **FR-039**: Hide and deactivate MUST apply to a layer or a tree group and to all its children. Hide MUST change only the visibility on the canvas. Export and the Analyse tools MUST use hidden elements. Export, the Analyse tools and all other processes MUST NOT use deactivated elements.

### Functional Requirements: Analyse tools

- **FR-016**: Each Analyse tool MUST show its own content in the properties panel while it is active. The selection settings MUST show again when the tool stops.
- **FR-017**: An Analyse tool MUST highlight its findings on the canvas and list them in the properties panel.
- **FR-018**: A later specification decides what an Analyse tool does with a finding: show information only, fix the finding directly, or give steps to fix it. Until this decision, Analyse tools MUST NOT change the document.

### Functional Requirements: floating layout

- **FR-019**: The canvas MUST fill the window below the project tab bar. The ribbon, the layers panel, the properties panel and the page strip MUST be cards on the canvas.
- **FR-020**: Each card MUST have round corners, a soft shadow and a fill colour that is different from the canvas. Each card MUST have the same gap to the window edges and to the adjacent cards.
- **FR-021**: The workspace button MUST be a separate card at the left of the ribbon card, with the same height and gap.
- **FR-022**: The height of the layers panel and of the properties panel MUST agree with their content. The maximum height is the space between the ribbon card and the page strip card. Longer content MUST scroll in the card.
- **FR-023**: Each side card MUST have a header with a title and a grip mark. In this feature, the grip mark MUST NOT move, collapse or detach the card.
- **FR-024**: Pointer input in the gaps between cards MUST go to the canvas: pan, zoom, hover and selection.
- **FR-025**: Menus and popups (category menus, workspace list, search results, context menus) MUST be cards with the same corners and shadow.

### Functional Requirements: content rules (all later specifications must obey them)

- **FR-026 (R1, only commands)**: The ribbon MUST contain only commands. The settings of the selection (stroke, fill, dimension values, name, font, text size) go into the properties panel.
- **FR-027 (R2, other locations)**:
  - View, zoom, grid, snap and page controls go into the page strip.
  - Layers, tree groups, drawing order, visibility and locks go into the layers panel.
  - Project files (new, open, save, recent, close) go into the application menu and the project tabs.
  - General edit commands (undo, redo, cut, copy, paste, delete, select all) go into the application menu and keyboard shortcuts.
  - Preferences go into the application menu.
  - Actions for one selection type also go into the context menu (FR-014). Their location in the ribbon does not change.
- **FR-028 (R3, workspace by work stage)**: A command MUST go into the workspace of its work stage:
  - *Sketching*: make and analyse the drawing.
  - *Exporting*: change the completed drawing into files or production data. Examples: format export, slices by layer, custom frames, batch export, kerf compensation, cut sequence, operation colours.
  - *Engraving* (future): control a machine directly.
- **FR-029 (R4, category by function in the Sketch tab)**:
  - *Draw*: makes new geometry or text. This includes generators (macros) that make primitives from parameters: Voronoi, Gear, Spiral, Lattice, Function Curve.
  - *Modify*: changes the shape of existing geometry: trim, extend, split, join, boolean operations, offset, fillet, chamfer.
  - *Constrain*: makes relations and dimensions that control geometry.
  - *Arrange* (spec 017): changes the position of existing elements or repeats them: move, rotate, scale, copy, mirror, align, distribute, place next to, and patterns of the user's own elements (linear, circular, grid, along a path, spiral).
  - *Insert* (spec 004): brings content into the active sketch: geometry from a different sketch, as a copy or as a linked projection, a reference image or a drawing file (spec 017).
- **FR-030 (R5, Analyse location)**: A command that measures or checks the sketch MUST go into the Analyse tab. FR-018 controls its effect on the document.
- **FR-031 (R6, one location)**: Each command MUST have one location: one category in one workspace. A contextual tab can show a command again when its context needs it. Search, shortcuts and context menus connect to commands in other locations.
- **FR-032 (R7, limits)**: A fixed tab MUST have 2 to 5 categories. A category MUST have 1 to 24 commands. A specification MUST NOT add a fixed tab unless the tab has a minimum of 2 categories and 6 commands that do not agree with a different tab. A specification MUST NOT add a workspace unless the workspace is for a work stage that no workspace has.
- **FR-033 (R8, catalogue)**: The command catalogue MUST list each ribbon command with its workspace, tab, category, promoted state and status. A specification that adds, moves or removes a command MUST update the catalogue in the same change.
- **FR-034 (R9, words)**: Labels MUST use simple words that a user without CAD knowledge understands. Labels MUST NOT copy words, icons or layouts that identify a commercial product.
- **FR-035 (R10, "Coming later")**: A planned command can show as "Coming later" only after it is in the catalogue.

### Command catalogue (Sketching workspace)

**Bold** = promoted at the start. The other commands are in the category menu. In this feature, all commands have the status "Coming later", except the commands that the click-dummy already has.

| Tab | Category | Commands |
|---|---|---|
| Sketch | Draw | **Line**, **Rectangle**, **Circle**, **Arc**. Menu: Polyline, Polygon, Ellipse, Slot, Spline, Point, Text, Helper Geometry, Centre Line · *Generators*: Voronoi, Gear, Spiral, Lattice, Function Curve |
| Sketch | Modify | **Trim**, **Extend**, **Offset**, **Fillet**. Menu: Chamfer, Split · *Profile* (spec 019): Create Profile, Add to Profile, Remove from Profile, Dissolve Profile, Join, Separate · *Boolean*: Union, Subtract, Intersect, Exclude |
| Sketch | Constrain | **Dimension**, **Horizontal / Vertical**, **Coincident**, **Perpendicular**. Menu: Parallel, Tangent, Equal, Symmetric, Concentric, Midpoint, Pin · Distance, Radius / Diameter, Angle, Derived Dimension · Auto Constrain, Remove Constraints |
| Sketch | Arrange | **Move**, **Mirror**, **Linear Pattern**, **Circular Pattern**. Menu: Rotate, Scale, Copy · *Patterns*: Grid Pattern, Pattern Along Path, Spiral Pattern · *Position*: Align, Distribute, Place Next To |
| Sketch | Insert (spec 004) | **Insert from Sketch**, **Project**. Menu: Reference Image, Import Drawing |
| Analyse | Measure | **Measure**, **Measure Angle**, **Area**. Menu: Perimeter, Ruler |
| Analyse | Check | **Constraint Status**, **Open Paths**, **Duplicates**. Menu: Overlaps, Self-Intersections, Minimum Feature Size |
| *Text (contextual)* | Text | **Convert to Paths**, **Text on Path**, **Finish Text** |

**Exporting workspace**: The Exporting specification defines its tabs and commands. Rule R3 puts these functions there: format export (SVG, DXF, DWG, PDF, PNG), slices by layer, custom frames, batch export, kerf compensation, cut sequence, operation colours.

### Key Entities

- **Workspace**: name, icon, description, tabs, last open tab.
- **Tab**: name, fixed or contextual, categories. A contextual tab also has its context.
- **Category**: name, commands in sequence with optional subheadings, promoted commands at the start, pins of the user.
- **Command**: name, type (tool or action), icon, description, synonyms, shortcut, location (workspace, tab, category), status (implemented, placeholder, disabled with reason, "Coming later"), selection input that it needs.
- **Tree group**: a parent node in the scene tree with child elements or child groups. Hide, deactivate, delete and move apply to all children. The same is true for a layer.
- **Analyse tool content**: the content that an Analyse tool shows in the properties panel: settings of the tool and the list of findings.
- **Command catalogue**: the list of all commands and their locations.
- **Ribbon preferences**: current workspace, last tab of each workspace, pins of each category.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user can draw a constrained sample part (outline, holes, mirror, dimensions) with zero tab changes.
- **SC-002**: In a test with a minimum of 5 new users, 90% of 10 sketch tasks are complete without search. The user finds each command in less than 10 seconds.
- **SC-003**: The user can get to 100% of the catalogue commands with a maximum of 2 clicks from their tab, at all window sizes down to 960 × 600 points.
- **SC-004**: 100% of the ribbon commands agree with their catalogue entry. No command is in two categories of the fixed tabs.
- **SC-005**: A change of workspace and back keeps 100% of the project, page, selection and view. The ribbon changes in less than 0.1 seconds.
- **SC-006**: In screenshots at 1440 × 900 and 960 × 600 points, no card touches a window edge or a different card. The canvas is visible on all four sides of each side card.
- **SC-007**: Three contributors put the same 5 new commands into the ribbon with these rules. They agree on the location for a minimum of 4 of 5 commands.

## Deferred to later specifications

This feature delivers the ribbon structure, but no real tool. Thus these items stay requirements, but a later specification delivers them. Until then, the catalogue and the content rules of this specification stay valid.

| Item | What this feature delivers | Later specification |
|---|---|---|
| FR-008: "disabled with a reason" | Only the states "enabled" (placeholder) and "Coming later". No command can be disabled yet. | The first real action that can be disabled. |
| FR-015: tool prompt and input filter | The canvas shows "<label>: placeholder tool". | The first tool that needs a selection. |
| FR-017, FR-018: Analyse findings | The Analyse tab and the content slot in the properties panel (FR-016). | The first Analyse tool. |
| FR-037: make a tree group | No tree command in the ribbon (FR-036). | The layers panel specification. |
| FR-039: hide and deactivate | No change to the layer visibility of the click-dummy. | The layers panel specification. |
| Edge case: an action cannot operate on the current state (for example, Union on open paths) | — | The first real action. |
| Edge case: locked or hidden active layer | — | The first drawing tool. |
| Edge case: selection before the tool starts | — | The first tool that needs a selection. |
| US8: Text tab trigger | The state logic of the contextual tab, with a unit test (FR-010). | The text tool. |

## Assumptions

- "Neighbouring" in the user description means **Place Next To**: put an element against a different element, with a specified gap. (User confirmed.)
- The workspace list does not show Engraving before its specification exists. (User confirmed.)
- When no tool is active, the user selects. Thus the ribbon has no Select button. Helper Geometry is a command in Draw.
- The project tab bar stays a full-width bar at the top. Only the panels below it float. (User confirmed.)
- In this feature, the cards do not move. Move, collapse, dock and detach are later features. The grip mark of FR-023 prepares for them.
- Command search opens with the S key when no text field has the focus, and with Cmd/Ctrl+K.
- The minimum window size stays 960 × 600 points. The icons are placeholders until original artwork exists (see LICENSE-BRAND).
- The first Sketch category is **Draw**, and helper lines are **Helper Geometry**. (User decision, option B.)
- Tree groups and the drawing order are in the layers panel. A geometric relation tool is a possible later feature. (User decision.)
- Hide has a visual effect only. Deactivate excludes the elements from all processes, for example export and analysis. (User decision.)
- Hide and deactivate are two independent states. A deactivated element stays visible on the canvas with a dimmed look. The layers panel specification defines the look. (User confirmed.)
