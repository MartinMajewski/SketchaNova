# Feature Specification: Copy and paste of sketch elements

**Feature Branch**: `041-copy-paste-elements`

**Created**: 2026-12-29

**Status**: Draft. The user must approve this specification before the plan.

**Input**: User description (2026-12-29):

> In this feature I want a copy-paste functionality for sketch elements in the layer tree and on canvas.
>
> DoD:
> 1. Selecting a sketch element in the layer tree, pressing CMD+C, followed by CMD+V, creates an independent copy of the copied element at the same canvas location and above the original element in the layer tree.
> 2. Selecting a sketch element in the layer tree, pressing CMD+C, selecting another sketch element (not a sketch or group container node), pressing CMD+V, creates an independent copy of the copied element above the selected element.
> 3. Selecting a sketch element in the layer tree, pressing CMD+C, selecting a sketch container node, pressing CMD+V, creates an independent copy of the copied element as first element of the selected sketc.
> 4. Selecting a sketch element in the layer tree, pressing CMD+C, selecting a group container node, pressing CMD+V, shows a warning message, that a sketch element must be paste inside a sketch node. Pasting the sketch element is dismissed but the clipboard content remains for another try at an allowed location inside the layer tree.
> 5. Selecting a sketch element on the canvas, pressing CMD+C, followed by a CMD+V, creates an independent copy of the copied element at the same canvas location and above the original element in the layer tree.
> 6. There are Copy and Paste options in the context right-click menus for selected elements on canvas and in the layer tree that are equivalent to keyboard pressing of CMD+C and CMD+V.
> 7. There are Copy and Past option in the main menu's "Edit" submenu.

## Clarifications

### Session 2026-12-29

- Q: Where does Paste put the copy if the selected row is a part of a composed profile? → A: Directly above the profile, as a normal row of the sketch. The profile does not change.

## Present state

Specification 004 added copy and paste. `Cmd/Ctrl+C` and `Cmd/Ctrl+V` operate for selected elements, and the copy keeps its position on the canvas. These parts are different from the request:

- Paste always uses the active sketch and puts the copy at its front. It ignores the selected row.
- With a selected group, Paste uses the active sketch and shows no message.
- The context menu of the layer tree has no Copy and no Paste.
- The canvas menu has Copy Sketch Geometry only on an element, and Paste Sketch Geometry Here only on an empty position.
- The Edit menu has only Undo and Redo.

## User Scenarios & Testing

"Above" is the next higher row in the layer tree. An element in a higher row draws in front of the elements below it.

### User Story 1 - Paste at the selected position (Priority: P1)

The user copies an element and selects the position for the copy in the layer tree or on the canvas.

**Why this priority**: The position in the layer tree controls the drawing order and the sketch of the copy. Without it, the user must drag each copy.

**Independent Test**: In a temporary copy of [Flange 01](../../assets/samples/README.md), select Hole 01 and press `Cmd+C` and `Cmd+V`. A new circle is directly above Hole 01 and has the same position on the canvas. Drag the new circle. Hole 01 does not move.

**Acceptance Scenarios**:

1. **Given** an element selected in the layer tree, **When** the user presses `Cmd/Ctrl+C` and then `Cmd/Ctrl+V`, **Then** an independent copy is directly above the original and at the same position on the canvas.
2. **Given** a copied element and a different selected element, **When** the user presses `Cmd/Ctrl+V`, **Then** the copy is directly above the selected element, also if this element is in a different sketch.
3. **Given** a copied element and a selected sketch, **When** the user presses `Cmd/Ctrl+V`, **Then** the copy is the first row in this sketch.
4. **Given** an element selected on the canvas, **When** the user presses `Cmd/Ctrl+C` and then `Cmd/Ctrl+V`, **Then** the result is the same as in scenario 1.
5. **Given** a copied element and a selected part of a composed profile, **When** the user presses `Cmd/Ctrl+V`, **Then** the copy is a row of the sketch directly above the profile. The profile and its fill do not change.
6. **Given** a completed paste, **When** the user changes or deletes the original or the copy, **Then** the other one does not change.
7. **Given** a completed paste, **When** the user starts Undo one time, **Then** the project is equal to the project before the paste.

---

### User Story 2 - Get a message for a group (Priority: P1)

A group can contain only sketches and other groups. If the user pastes an element into a group, the app gives the reason and changes nothing.

**Why this priority**: Without the message, the copy goes to a sketch that the user did not select.

**Independent Test**: Copy an element, select a group and press `Cmd+V`. A message shows. Close it, select a sketch and press `Cmd+V`. The copy is in this sketch.

**Acceptance Scenarios**:

1. **Given** a copied element and a selected group, **When** the user starts Paste, **Then** a message tells that a sketch element must go into a sketch, and the project does not change.
2. **Given** this message, **When** the user closes it, selects a sketch or an element and starts Paste, **Then** the paste operates without a new copy command.

---

### User Story 3 - Use the menus (Priority: P2)

The user finds Copy and Paste in the context menus and in the Edit menu.

**Why this priority**: The menus show the commands and their shortcuts. The shortcuts alone already give the function.

**Independent Test**: Do the test of story 1 three times: with the context menu of the layer tree, with the context menu of the canvas and with the Edit menu. Each result is the same as with the shortcuts.

**Acceptance Scenarios**:

1. **Given** a selected element, **When** the user right-clicks it in the layer tree or on the canvas, **Then** the menu shows Copy and Paste with their shortcuts.
2. **Given** a copied element, **When** the user right-clicks a sketch or a group in the layer tree and selects Paste, **Then** the result is the same as with a selected sketch or group and `Cmd/Ctrl+V`.
3. **Given** the Edit menu, **When** the user opens it, **Then** it shows Copy and Paste below Undo and Redo, with their shortcuts.
4. **Given** the setting "Main menu: System" on macOS, **When** the user opens Edit in the macOS menu bar, **Then** Copy and Paste are there and operate in the same way. The shortcuts continue to operate.

### Edge Cases

- **Two or more selected elements at Copy**: Copy takes all of them. Paste keeps their sequence, their common end points and the constraints between them.
- **Two or more selected elements at Paste**: The copy goes above the highest selected row.
- **Two or more selected groups or sketches at Paste**: A message tells the user to select one sketch or element. The project does not change.
- **No selection at Paste**: The copy goes to the front of the active sketch, as before. This also applies to a different page or project.
- **Paste two times**: The first copy becomes the selection. Thus the second copy goes above the first copy.
- **Copy of a composed profile**: The copy contains new elements and the same fill, as before.
- **Copy of one part of a composed profile**: The copy contains only this part, not the profile.
- **Constraint to a part that is not in the copy**: The constraint does not come along, as before. Thus the copy does not follow the original.
- **Projected element**: Copy does not take projected geometry (specification 004, FR-028). If the selection has only projected elements, Copy is disabled and gives the reason. The clipboard keeps its content.
- **Selected group or sketch at Copy**: Copy is disabled, and the clipboard keeps its content.
- **Locked target sketch, or a target sketch in a locked group**: The app refuses the paste with a message. The project and the clipboard do not change.
- **Locked element at the target position**: The paste operates, because the locked element does not change.
- **Hidden target sketch**: The paste operates. The copy is not visible, as the other elements of this sketch.
- **Clipboard without SketchaNova geometry**: Paste does nothing, as before.
- **Text field with the focus**: The shortcuts copy and paste text, not elements.
- **Active tool or drag in progress**: Copy and Paste of elements do not operate, as before.

## Requirements

### Functional Requirements

**Position of the copy**

- **FR-001**: If one or more elements are selected, Paste MUST put the copy directly above the highest selected row, in the sketch of this row.
- **FR-002**: If the highest selected row is a part of a composed profile, Paste MUST put the copy directly above this profile. If two or more profiles use the element, the highest profile applies. Paste MUST NOT change a profile.
- **FR-003**: If one sketch is selected, Paste MUST put the copy into the first row of this sketch.
- **FR-004**: If nothing is selected, Paste MUST put the copy into the first row of the active sketch.
- **FR-005**: The copy MUST have the same position on the canvas as the original.
- **FR-006**: The copy MUST be independent of the original. The rules for the contents and the names of a copy stay (specification 004, FR-028 to FR-031, and specification 037, FR-012).
- **FR-007**: After the paste, the copy MUST be the selection. The target sketch MUST be the active sketch and be open in the layer tree.
- **FR-008**: A paste MUST be one step with the name "Paste".

**Refusal**

- **FR-009**: If a group is selected, Paste MUST show this message: "A group cannot contain sketch elements. Select a sketch or a sketch element, and paste again."
- **FR-010**: If two or more groups or sketches are selected, Paste MUST show this message: "Select one sketch or a sketch element, and paste again."
- **FR-011**: A refused paste MUST NOT change the project, the selection or the clipboard.
- **FR-012**: A message MUST show only if the clipboard contains SketchaNova geometry.

**Commands**

- **FR-013**: The context menu of an element in the layer tree and on the canvas MUST show Copy and Paste. The context menu of a sketch and of a group MUST show Paste.
- **FR-014**: The context menu of an empty position on the canvas MUST show Paste.
- **FR-015**: The Edit menu MUST show Copy and Paste below Undo and Redo, after a separator. This applies to the menu in the window and to the macOS menu bar.
- **FR-016**: The labels MUST be "Copy" and "Paste" at all locations. They replace "Copy Sketch Geometry" and "Paste Sketch Geometry Here".
- **FR-017**: Each menu entry MUST show its shortcut and MUST have the same effect as the shortcut.
- **FR-018**: If a command cannot operate, its menu entry MUST be disabled and give the reason. Paste on a group is an exception: it stays enabled and shows the message of FR-009.
- **FR-019**: While a text field has the focus, the shortcuts MUST operate on its text. This MUST also apply with the setting "Main menu: System".
- **FR-020**: The context menu of the canvas MUST NOT show the planned ribbon command Copy, because two entries with one name are not clear. The ribbon command stays in the category Arrange.

### Changes to earlier specifications

- Specification 003: the Edit menu gets Copy and Paste. The contract `menu-bar.md` changes in the same commit.
- Specification 004, FR-026 and FR-027: the labels, the menu locations and the target of a paste change.
- Specification 022: Copy and Paste in the Edit menu are not out of scope any more.

## Success Criteria

- **SC-001**: The user copies an element to a selected position with two shortcuts and no drag.
- **SC-002**: For each of the seven items in the user description, one test shows the requested result.
- **SC-003**: The shortcuts, the two context menus and the Edit menu give equal projects for the same selection and clipboard.
- **SC-004**: After Undo, the project is equal to the project before the paste.
- **SC-005**: After each refused paste, the project is unchanged, and the next paste at a permitted position operates without a new copy command.

## Out of scope

- Cut, Duplicate and Select All.
- Copy and paste of groups, sketches and pages.
- Paste into a composed profile. The user can drag the copy into the profile (specification 032).
- Paste at the pointer position or with an offset.
- The function of the ribbon command Copy, which will make a copy at a different position.

## Assumptions

- The clipboard text and the project file do not change their formats.
- Copy and paste between pages and between open projects continue to operate.
- The feature needs no new term in the glossary.
