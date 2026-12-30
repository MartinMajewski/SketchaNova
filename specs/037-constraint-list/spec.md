# Feature Specification: Constraint list and numbered names

**Feature Branch**: `037-constraint-list`

**Created**: 2026-12-28

**Status**: Implemented. The user approved the merge on 2026-12-28.

**Changed by [specification 039](../039-dimension-constraints/spec.md)**. The row of a dimension also has the field for the value (FR-002).

**Input**: User description (2026-12-28):

> I want a constraint list in the properties panel for each element. Inside this list all assigned constraint are shown (as corresponding icons) as items with trailing buttons with names of the related other elements the constraint applies to. Clicking on such a button selects the other element directly. On the far trailing side of each list item an X button gives the option to delete this constraint from the current and all related elements (incl. a warning dialog underneath the mouse cursor).

> Number new elements and adjust the sample projects to match this pattern.

## Clarifications

### Session 2026-12-28

- Q: All new lines have the name "Line", so the buttons are not clear. How do we solve this? → A: Number new elements, and adjust the sample projects to match this pattern.
- Q: What does the list show for a composed profile? → A: The constraints of its elements.

### User feedback, 2026-12-28

- The user described the row: "ICON [OTHERELEMENT1] [OTHERELEMENT 2]     [x]". This agrees with FR-002.
- "The satisfaction information should be replaced with a color coding like a green glow and a tooltip message." FR-005 contains the new rule.
- Q: Which colour do the icons in the list have? → A: The rose class colour of Constrain, as in the ribbon.

## Terms

This feature adds this term to the [glossary](../../docs/glossary.md). It needs the approval of the user together with this specification.

| Term | Meaning |
|---|---|
| **Constraint list** | The list in the properties panel that shows the constraints of the selected element. |

## Present state

The properties panel shows the constraints of one element as text, with an X button before the text and the state below it. The names of the other parts are only text. The X deletes the constraint immediately. A composed profile shows no constraints. Each new line has the name "Line", and each new circle has the name "Circle".

A constraint is one object that connects its parts. The deletion thus removes it from all related elements at the same time.

## User Scenarios & Testing

### User Story 1 - See the constraints and their partners (Priority: P1)

The user selects an element and sees which constraints it has, and with which other elements.

**Why this priority**: This is the purpose of the list.

**Independent Test**: Draw two lines and add Perpendicular. Select Line 1. The list has one item with the Perpendicular icon, a button "Line 2" and an X at the end.

**Acceptance Scenarios**:

1. **Given** a selected element with constraints, **When** the user looks at the properties panel, **Then** the list has one item for each constraint. From left to right, each item has the icon, the buttons of the related elements and the X button.
2. **Given** a constraint without a different element, for example Horizontal on a line, **Then** the item has the icon and the X button only.
3. **Given** an icon, **When** the pointer is over it, **Then** a tooltip gives the name of the constraint, its state and, if applicable, the reason.
4. **Given** a selected composed profile, **When** the user looks at the list, **Then** it shows each constraint of its elements one time, with a button for each element that the constraint connects.
5. **Given** an element without constraints, **Then** the list shows "None".

### User Story 2 - Go to a related element (Priority: P1)

The user clicks the name of a related element.

**Why this priority**: The user can follow the constraints through the sketch.

**Independent Test**: Select Line 1 and click the button "Line 2". Line 2 is the only selected element, and the list shows its constraints.

**Acceptance Scenarios**:

1. **Given** the list, **When** the user clicks the button of an element, **Then** this element becomes the only selection, and the layer tree opens to its row.
2. **Given** the list, **When** the pointer is over a button, **Then** the canvas and the layer tree highlight this element.

### User Story 3 - Delete a constraint with a warning (Priority: P1)

The user deletes a constraint and sees first which elements this changes.

**Why this priority**: The deletion also has an effect on elements that are not selected.

**Independent Test**: Click the X of Perpendicular. A dialog opens under the pointer. Click Cancel: nothing changes. Click X and Delete: the constraint goes away from both lines.

**Acceptance Scenarios**:

1. **Given** an item, **When** the user clicks the X, **Then** a warning dialog opens at the pointer. It names the constraint and all elements that lose it. The project does not change.
2. **Given** the dialog, **When** the user clicks Delete, **Then** the constraint goes away, and the geometry does not move. This is one step.
3. **Given** the dialog, **When** the user clicks Cancel, presses Escape or clicks outside the dialog, **Then** nothing changes.
4. **Given** a locked element or sketch, **Then** the X button is disabled, and its tooltip gives the reason.

### User Story 4 - Clear names (Priority: P1)

Each new element has a name that is different from the others in its sketch.

**Why this priority**: The buttons, the warnings and the layer tree use these names.

**Independent Test**: Draw two lines, a circle and a rectangle. The names are Line 1, Line 2, Circle 1, Rectangle 1, and Line 3 to Line 6 for the sides.

**Acceptance Scenarios**:

1. **Given** a sketch with Line 1 and Line 2, **When** the user draws a line, **Then** its name is Line 3.
2. **Given** a sketch with Line 1 to Line 3, **When** the user deletes Line 2 and draws a line, **Then** its name is Line 4.
3. **Given** a copied element with a name that exists in the target sketch, **When** the user pastes it, **Then** the copy gets the next free number.
4. **Given** an existing project, **When** the user opens it, **Then** all names stay as they are.
5. **Given** the sample Flange 01, **When** the user opens it, **Then** the holes have the names Hole 1 to Hole 6.

### Edge Cases

- **A constraint refers to a point that more than one element uses**: Each of these elements has a button. The selected element has none.
- **A constraint connects two parts of the same element**: The item has no button.
- **Many or long names**: The buttons continue on the next line. A long name is cut, and its tooltip shows the full name. The icon and the X stay visible.
- **Two elements with an equal name in an old project**: The highlight of story 2 shows the difference.
- **A related element is hidden or locked**: The click selects it. A hidden element does not become visible.
- **A related element is projected**: The click selects it, as a click in the layer tree does.
- **The dialog is near the edge of the window**: It moves so that it is fully visible.
- **The constraint disappears while the dialog is open**, for example with Undo: The dialog closes.
- **Two or more selected elements**: The panel shows no list, as now.

## Requirements

### Functional Requirements

**Constraint list**

- **FR-001**: The properties panel MUST show a constraint list for each selected single element, and for each selected composed profile.
- **FR-002**: Each item MUST show, in this sequence: the constraint symbol, one button for each related element, and an X button at the far trailing side. The symbol MUST show the direction for Horizontal and Vertical, as on the canvas.
- **FR-003**: The related elements are all elements to which the constraint refers directly or through one of their points, without the selected element. For a composed profile, all elements of the constraint MUST have a button. A constraint MUST appear one time.
- **FR-004**: A click on a button MUST select only this element and MUST open the layer tree to its row. The pointer over a button MUST highlight the element on the canvas and in the layer tree.
- **FR-005** (changed after the user feedback): The symbol in the list MUST have the class colour of Constrain. A glow around the symbol MUST show the state: green (the success colour of the design catalogue) for "Satisfied", red (the warning colour) for "Not satisfied", and no glow for "No effect yet". The list MUST NOT show the state as text. The tooltip of the symbol MUST give the name, the value if there is one, the state and, if applicable, the reason. The symbols on the canvas do not change. See [specification 043](../043-constraint-hover/spec.md) for the blue glow around the row and its constraint on the canvas.
- **FR-006**: The X button MUST open a warning dialog at the pointer. The dialog MUST name the constraint and the elements that lose it, and it MUST have the buttons Delete and Cancel. It MUST be fully in the window.
- **FR-007**: Delete MUST remove the constraint in one step with the name "Delete Constraint". Cancel, Escape and a click outside MUST change nothing.
- **FR-008**: The X button MUST be disabled with the reason if the sketch or a related element is locked.
- **FR-009**: The keyboard MUST reach each button of the list and of the dialog.

**Names**

- **FR-010**: Each new element from a draw tool, from Create Profile and from an automatic profile MUST get the name of its type and a number, for example "Line 1". A profile from the Rectangle tool MUST get "Rectangle 1".
- **FR-011**: The number MUST be one more than the highest number of this name in the sketch. The first number is 1. The numbers have no leading zeros.
> Changed by specification 041.

- **FR-012**: If the name of a pasted element exists in the target sketch, the copy MUST get the next number of this name. All other copies and moved elements MUST keep their names.
- **FR-013**: The app MUST NOT change the names in existing projects.
- **FR-014**: In all sample projects, each name MUST appear only one time in its sketch, and numbers MUST obey FR-011. Meaningful names, for example "Outer edge", MUST stay.

### Changes to earlier specifications

- Specification 033, FR-023: this list replaces the text list. The deletion now asks first.
- Specifications 029, 030, 031 and 035: new elements have numbered names.
- The sample Flange 01: "Hole 01" to "Hole 06" become "Hole 1" to "Hole 6". Its description and the example in the glossary change too.

## Success Criteria

- **SC-001**: From a selected line, one click selects each element that has a constraint with it.
- **SC-002**: The user cannot delete a constraint with one accidental click.
- **SC-003**: After 1,000 random draw, delete, Undo and paste commands, each new name is different from all other names in its sketch at the time of its creation.
- **SC-004**: All existing projects open with equal names and an equal picture.

## Assumptions

- Undo is available, but the user requested the warning, because the deletion also changes elements that are not selected.
- Specification 036 (indicators in the layer tree and symbols on the canvas) is separate work. This feature does not change the layer tree rows or the rules for the symbols on the canvas.
- The file of the user "Application mark v2", which is not in the repository, does not change.
- The project file format does not change.

## Change from specification 042

The [information area](../042-pin-constraint/contracts/properties-panel.md) shows the explanations below the title. A derived dimension has a disabled field and no state glow.
