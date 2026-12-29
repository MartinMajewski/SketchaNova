# Feature Specification: Undo and redo

**Feature Branch**: `022-undo-redo`

**Created**: 2026-12-23

**Status**: Implemented. The user approved this specification and the merge on 2026-12-23.

**Changed by [specification 025](../025-page-tabs/spec.md)**, FR-005b: the deletion of a page opens a question. This changes FR-019 and Story 4, scenario 3, for pages only.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 032](../032-move-between-sketches/spec.md)**

A move of elements between sketches or profiles makes one step.
The question before a profile dissolves applies to Move and Remove from Profile.
It does not change the rules for Delete in FR-019.

**Input**: User description (2026-12-23): "Start with undo and redo as the next feature."

## Clarifications

### Session 2026-12-23

- Q: Must the application still ask before a deletion? → A: No. Undo brings the items back. A notice shows only if projections become lost.
- Q: Must the Edit menu show the name of the step? → A: Yes, as in macOS, for example "Undo Rename".
- Q: Must a change of visibility or a lock be a step? → A: Yes, one step each.

## Terms

- A **step** is one change of the project that the user sees as one action.
- The **history** is the sequence of steps of one open project.
- **Undo** removes the effect of the last step. **Redo** applies an undone step again.
- The **command key** is Command on macOS and Ctrl on Windows and Linux.

## User Scenarios & Testing

### User Story 1 - Undo and redo a change (Priority: P1)

The user makes an error and wants the previous state of the drawing again.

**Why this priority**: This is the function that the user asked for. All other stories need it.

**Independent Test**: Open Flange 01. Delete the layer Holes. Undo. Redo. Undo again. Compare the drawing with the start.

**Acceptance Scenarios**:

1. **Given** a deleted layer, **When** the user presses the command key and Z, **Then** the layer is back at its old position with all its contents and its projections.
2. **Given** an undone step, **When** the user presses Shift, the command key and Z, **Then** the change applies again.
3. **Given** three changes, **When** the user does Undo three times, **Then** the project is the same as before the first change.
4. **Given** an undone step, **When** the user makes a new change, **Then** Redo is not available.
5. **Given** a project with no steps, **When** the user opens the Edit menu, **Then** Undo and Redo are disabled.
6. **Given** a completed rename, **When** the user opens the Edit menu, **Then** the first entry is "Undo Rename". After Undo, the second entry is "Redo Rename".
7. **Given** two open projects, **When** the user does Undo, **Then** only the active project changes.
8. **Given** a saved project with one later change, **When** the user undoes this change, **Then** the mark for unsaved changes goes away.

### User Story 2 - One action is one step (Priority: P1)

The user wants one Undo for one action, not one Undo for each small movement or character.

**Why this priority**: Without this rule, Undo has no practical use after a drag or a text edit.

**Independent Test**: Drag a control point along a long path. Type a new name with ten characters. Undo two times.

**Acceptance Scenarios**:

1. **Given** a drag of a control point, **When** the user does Undo one time, **Then** the geometry has its position from before the drag.
2. **Given** a new name with ten characters, **When** the user completes the edit and does Undo one time, **Then** the old name is back in the tree and in the properties panel.
3. **Given** a drag on a number field, **When** the user does Undo one time, **Then** the field has its value from before the drag.
4. **Given** a line that also made a profile automatically, **When** the user does Undo one time, **Then** the line and the profile go away together.
5. **Given** a drag or a rename that the user cancels with Esc, **When** the user looks at the history, **Then** it has no new step.

### User Story 3 - See the place of the change (Priority: P2)

The user wants to see what Undo changed, also if the change is on a different page.

**Why this priority**: A change that is not visible can surprise the user.

**Independent Test**: Delete an element on page 1. Go to page 2. Undo.

**Acceptance Scenarios**:

1. **Given** a change on page 1 and page 2 on the screen, **When** the user does Undo, **Then** page 1 shows.
2. **Given** three deleted elements that were selected, **When** the user does Undo, **Then** the three elements are back and selected.
3. **Given** a step on the current page, **When** the user does Undo, **Then** the zoom and the position of the canvas do not change.

### User Story 4 - Delete without a question (Priority: P2)

The user can undo a deletion. A question before each larger deletion is thus not necessary.

**Why this priority**: The warnings say "You cannot undo this." With this feature, that text is wrong.

**Independent Test**: Delete a layer with contents, two elements, a projection and a page. No window opens. Undo each deletion.

**Acceptance Scenarios**:

1. **Given** a layer with contents, **When** the user selects Delete, **Then** the layer goes away without a question.
2. **Given** a deletion that makes projections lost, **When** the deletion is complete, **Then** a notice gives the number of lost projections.
3. **Given** a project with two pages, **When** the user deletes a page, **Then** the page goes away without a question, and Undo brings it back at its old position.

### Edge Cases

- **Text field with the focus**: the shortcuts change only the text in this field. The project history does not change.
- **Edit menu during a text edit**: the edit ends first and becomes a step. Undo then removes this step.
- **Drag in progress**: Undo, Redo and all other menu shortcuts, Delete and Paste do nothing until the user releases the button.
- **Esc in a text field or a number field**: the field gets its value from before the edit. No step occurs.
- **Change that breaks a rule of the project file**, for example a page width of 0: the change goes away, and a notice gives the reason.
- **Modal window, About or Settings open**: the shortcuts do nothing.
- **Line tool with a first point**: Undo removes only this first point. The project does not change, and the tool stays active.
- **Line tool without a first point**: Undo removes the last line. The tool stays active if its layer is still available, visible and not locked.
- **Active Project or Insert from Sketch tool**: Undo and Redo are disabled with "Stop the active tool first."
- **Locked layer**: Undo and Redo operate also on a locked layer, because they restore a complete earlier state.
- **Change with no effect**: an action that leaves the project the same makes no step.
- **Selected item that does not exist after Undo or Redo**: it leaves the selection.
- **Full history**: the oldest step goes away. All other steps stay available.
- **Save**: the history stays. The user can undo a change from before the save. The project then has unsaved changes.
- **Failed action**: it makes no step, and the steps for Redo stay available.

## Requirements

### Functional Requirements

**History**

- **FR-001**: The user MUST be able to undo and redo each change of the project content. This includes geometry, profiles, projections, layers, groups, pages, names, styles, sequence, visibility, locks, page size and unit.
- **FR-002**: Undo MUST restore the exact project content from before the step. Redo MUST restore the exact project content from after the step.
- **FR-003**: Each open project MUST have its own history. A new or opened project MUST start with an empty history.
- **FR-004**: The history MUST keep a minimum of 100 steps. If it is full, the oldest step MUST go away.
- **FR-005**: A new step MUST remove all steps that Redo can apply.
- **FR-006**: The history MUST NOT be a part of the project file. It goes away when the project closes.
- **FR-007**: These items MUST NOT make a step: the selection, the current page, the active layer, open rows, the zoom, the position, the grid settings, the snap settings and the application settings.

**Steps**

- **FR-008**: One command, one drag, one text edit and one complete change of a field MUST each make one step.
- **FR-009**: Automatic results of an action MUST belong to its step. Examples are automatic profiles and updated projections.
- **FR-010**: A cancelled, refused or failed action and an action with no effect MUST NOT make a step.

**Commands**

- **FR-011**: The menu bar MUST have an Edit menu between Project and View. It MUST contain Undo and Redo.
- **FR-011a**: Each entry MUST show the name of its step after the word Undo or Redo. The name MUST tell the user the type of the action, for example "Undo Delete" or "Undo Hide". If no step is available, the entry MUST show only the word.
- **FR-012**: The shortcut for Undo MUST be the command key and Z. The shortcut for Redo MUST be Shift, the command key and Z. On Windows and Linux, Ctrl+Y MUST also do Redo.
- **FR-013**: If no step is available, or if a tool blocks the command, the menu entry MUST be disabled. A blocked command MUST give its reason in a tooltip.
- **FR-014**: If a text field has the focus, the shortcuts MUST change only the text in the field.
- **FR-015**: During a drag and while a modal window is open, the shortcuts MUST do nothing.

**Display**

- **FR-016**: After Undo or Redo, the application MUST show the page of the change. If the page does not change, the view MUST stay the same.
- **FR-017**: Undo MUST restore the selection from before the step. Redo MUST restore the selection from after the step. An item that does not exist MUST NOT be selected.
- **FR-018**: The mark for unsaved changes MUST show only if the project content is different from the saved content.

**Deletion**

- **FR-019**: Deletion of groups, layers, elements, projections and pages MUST NOT open a question.
- **FR-020**: If a deletion makes projections lost, a notice MUST give their number.

### Key Entities

- **Step**: a name, the project content before and after one action, the page of the change, and the selection before and after the action.
- **History**: the steps of one open project and the current position in this sequence.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 003 | Menu content | FR-011 adds the Edit menu |
| 004 | FR-067, question before the removal of a projection | FR-019 removes the question |
| 004 | Question before the deletion of a page | FR-019 removes the question |
| 012 | Assumption: no undo function | FR-008 adds the drag to the history |
| 019 | Assumption: no undo function | This specification adds it |
| 021 | FR-015, warning before a deletion | FR-019 and FR-020 replace it |

## Success Criteria

- **SC-001**: After 1 000 random changes and the maximum number of Undo and Redo actions, each state is the same as the recorded state.
- **SC-002**: Each action in the list of FR-001 needs one Undo.
- **SC-003**: In a project with 10 000 elements, Undo and Redo each show the result in less than 0.2 seconds.
- **SC-004**: With 100 steps in a project with 10 000 elements, the history uses less than 500 MB of memory.
- **SC-005**: The user corrects an unwanted deletion with one action, and no deletion needs a question.

## Assumptions

- The questions before Close, Quit and a save over an older file format stay. Undo cannot restore a closed project or an old file.
- Visibility and locks are project content, because the project file contains them.
- Undo does not change the clipboard, exported files or saved files.
> Changed by specification 041.

- These items are out of scope: a list of the steps, a history after a restart, and Cut, Copy, Paste and Select All in the Edit menu.
