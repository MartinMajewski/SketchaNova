# Feature Specification: Select geometry for a projection in the layer tree

**Feature Branch**: `024-project-selection`

**Created**: 2026-12-23

**Status**: Implemented. The user approved this specification and the merge on 2026-12-23.

**Input**: User description (2026-12-23):

> We need to work on that projection workflow, as it is very unintuitive right now. You really have to choose a layer, not an geometry element. After clicking on a layer you can only chose all elements or none.
>
> After clicking on Project the "Choose sketch" button should enable to select any element in the layer tree. Selecting an layer selects all children. Selecting an leaf/geometry selects only it. Using Shift-Click or CMD-Click selects the elements that are selected in the layer tree.

## Clarifications

### Session 2026-12-23

- Q: When must the layer tree accept the selection? → A: Directly after a click on Project. The Choose Sketch button goes away.
- Q: Can one command use geometry from more than one sketch? → A: Yes. A click on a group selects the geometry of all its sketches. Project makes all projections in one step.
- Q: (User test of step 2) How does the user remove a full sketch from the choice? → A: With a click on its check mark. A red X shows this function under the pointer.
- Q: (User test of step 2) What must the application show under the pointer? → A: The tree and the canvas both show the candidate. The tree opens to it for this time. A hidden element shows for this time.
- Q: What must a normal click on the canvas do? → A: It adds the curve to the choice or removes it, without a key.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This document also uses these terms:

- The **target** is the sketch that was active when the tool started. It gets the projections.
- A **source** is each other sketch of the page that the target can project from.
- A **candidate** is a sketch element or a point of a source that is not projected into the target yet.
- The **choice** is the set of candidates that the user selected for the projection.

## User Scenarios & Testing

### User Story 1 - Choose geometry in the layer tree (Priority: P1)

The user starts the tool and immediately selects the necessary geometry in the layer tree.

**Why this priority**: This is the request of the user. The present tool accepts only a full sketch in the tree.

**Independent Test**: Open Flange 01. Make Holes active. Start Project. Click Outer edge in the sketch Profile and press Enter.

**Acceptance Scenarios**:

1. **Given** an active sketch that is not locked, **When** the user clicks Project, **Then** the tree accepts the choice at once. No other button is necessary.
2. **Given** the active tool, **When** the user clicks a sketch element of a source, **Then** only this element is in the choice.
3. **Given** the active tool, **When** the user clicks a source, **Then** all its candidates are in the choice, and the sketch opens.
4. **Given** the active tool, **When** the user clicks a group, **Then** all candidates of all sources in this group are in the choice.
5. **Given** one element in the choice, **When** the user clicks a second element with the command key, **Then** both elements are in the choice. A second such click removes the element.
6. **Given** one element in the choice, **When** the user Shift-clicks a different element, **Then** all visible elements between the two rows are in the choice, also from different sketches.
7. **Given** a choice from two sketches, **When** the user clicks Project in the properties panel or presses Enter, **Then** the target has one projection for each part of the choice. One Undo removes all of them.

8. **Given** a row with a check mark, **When** the user points to the check mark, **Then** it becomes a red X. **When** the user clicks it, **Then** all candidates of the row leave the choice, and the row does not open or close.
9. **Given** the active tool, **When** the user points to a permitted row, **Then** the canvas highlights its candidates, also hidden candidates. Without a selection, they go back to their earlier look when the pointer leaves the row.

### User Story 2 - Choose geometry on the canvas (Priority: P1)

The user sees the geometry of the other sketches and clicks the necessary parts.

**Why this priority**: Many edges are easier to find in the drawing than in a list of names.

**Independent Test**: Start Project and click two edges of different sketches on the canvas. Look at the tree.

**Acceptance Scenarios**:

1. **Given** the active tool, **When** the user looks at the canvas, **Then** all candidates of the visible sources show in the candidate colour. The target shows as before.
2. **Given** the active tool, **When** the user clicks a candidate curve, **Then** it goes into the choice. A second click removes it. The other parts of the choice stay.
3. **Given** the active tool, **When** the pointer is near a point of a source, **Then** the point shows, and a click adds or removes only this point.
4. **Given** a choice, **When** it changes on the canvas or in the tree, **Then** the other place shows the same choice at once.

5. **Given** the active tool, **When** the user points to a candidate on the canvas, **Then** the canvas highlights it, and the tooltip gives its sketch and its name.
6. **Given** a candidate in a closed sketch, **When** the user points to it on the canvas, **Then** the tree opens to its row and highlights it. **When** the pointer leaves the candidate without a click, **Then** the tree closes again.

### User Story 3 - See what the tool will do (Priority: P2)

The user wants to see the target and the choice before the projection.

**Independent Test**: Start Project, select parts of two sketches, and read the properties panel.

**Acceptance Scenarios**:

1. **Given** the active tool, **When** the user looks at the properties panel, **Then** it shows the name of the target, a short instruction, and the buttons Clear, Project and Cancel.
2. **Given** a choice, **When** the user looks at the panel, **Then** it shows one line for each source with the number of its parts in the choice.
3. **Given** the target or a sketch that would make a loop, **When** the user points to its row, **Then** the row is dimmed and the tooltip gives the reason. A click changes nothing.
4. **Given** an element that is already projected into the target, **When** the user points to its row, **Then** the row is dimmed with the tooltip "Already projected into this sketch."

### Edge Cases

- **Page with one sketch**: the tool does not start. The notice is "The page has no other sketch to project from."
- **Group or sketch without a permitted candidate**: its row is dimmed with the reason.
- **Group that contains the target**: a click selects only the candidates of the permitted sources.
- **Profile**: a profile cannot be projected. A click on its row selects its sketch elements.
- **Element that is in two rows** (a shared element of two profiles): it is one time in the choice. Both rows show it.
- **Hidden source or element**: the user can select it in the tree. The canvas then shows it while it is in the choice.
- **Locked source**: the user can select it, because the projection does not change the source.
- **Point of a selected or projected element**: the element contains its points, so the point is not a candidate. If the user selects the element, its points leave the choice.
- **Overlapping curves of two sketches**: a click selects the front curve. The tree gives access to the other curve.
- **Shift-click after a click on the canvas**: an added element stays. It is the start of the range only if there is no other start. A removed element becomes a gap.
- **Shift-click after Clear**: it selects only the clicked row.
- **Click on one of many selected parents**: only this parent is in the choice, and it stays open.
- **End of the tool while the tree is open for the pointer**: the tree closes and scrolls back.
- **Click on an empty place of the canvas**: the choice stays.
- **Closed row**: a parent row with a part of the choice shows the number of these parts.
- **Pointer below the layers card**: the tree does not open, because the card would grow under the pointer.
- **Point under the pointer**: the tree opens to the element of the point, but does not highlight its row. A click selects only the point.
- **Failure of one projection**: no projection is made, and the choice stays.
- **Undo during the tool**: it is disabled, as today.

## Requirements

### Functional Requirements

**Start and end**

- **FR-001**: After a click on Project, the layer tree and the canvas MUST accept the choice at once. The buttons Choose Sketch and Select All MUST go away.
- **FR-002**: The target MUST be the active sketch at the start. It MUST NOT change while the tool is active.
- **FR-003**: Project and Enter MUST make one projection for each part of the choice, as one step, and stop the tool. If the choice is empty, Project MUST be disabled.
- **FR-004**: Esc and Cancel MUST stop the tool without a change of the project.

**Choice in the layer tree**

- **FR-005**: A click without a modifier MUST replace the full choice with the clicked item. A click with the command key MUST add or remove the item. A Shift-click MUST select the visible range from the last clicked row. The rules of specification 021, FR-001 to FR-003, apply.
- **FR-006**: An item MUST mean these candidates: a sketch element means itself, a profile means its elements, a sketch means all its elements, and a group means all elements of all its sources.
- **FR-007**: The choice MUST accept items of different sketches and of different kinds. This is an exception to specification 021, FR-004.
- **FR-008**: A click with the command key on a parent whose elements are all in the choice MUST remove them. In all other cases, it MUST add all of them.
- **FR-009**: A range MUST contain only the sketch elements of its visible rows. If a closed parent is in the range, all its elements MUST be in the range. The same applies to a parent that is the first or the last row of the range.
- **FR-010**: The open and close rules of a click on a parent (specification 020, FR-013) MUST stay the same.
- **FR-011**: The choice and the projection MUST NOT change the active sketch or the normal selection.

**Choice on the canvas**

- **FR-012**: A click on a candidate curve MUST add it to the choice or remove it. A modifier is not necessary. All other parts MUST stay.
- **FR-013**: A click near a point MUST add or remove only this point. A point MUST show only if the pointer is near it or if it is in the choice.
- **FR-014**: The canvas MUST show candidates, the choice and projected geometry with the present looks of specification 004, FR-063, for all sources.

**Display**

- **FR-015**: The tree and the canvas MUST always show the same choice. A row of the choice MUST have a look in the candidate colour that is different from the normal selection. The look MUST NOT depend on the colour alone.
- **FR-016**: A parent row MUST show if all, some or none of its elements are in the choice.
- **FR-017**: The properties panel MUST show the target, the number of parts for each source, and the total number.
- **FR-018**: A row that the user cannot select MUST be dimmed and give the reason in a tooltip.

**Pointer and removal**

- **FR-019**: A click on the check mark of a row MUST remove all candidates of the row from the choice. It MUST NOT open or close the row. Under the pointer, the check mark MUST become an X in the danger colour with the tooltip "Remove from the selection".
- **FR-020**: The canvas MUST highlight the candidate under the pointer. A tooltip MUST give the name of its sketch and its element.
- **FR-021**: If the pointer is on a candidate on the canvas, the tree MUST open the parents of its row, scroll to the row, and highlight it. If the user does not select the candidate, these parents MUST close again when the pointer leaves it, and the tree MUST go back to its earlier scroll position. If a click selects the candidate, they MUST stay open.
- **FR-022**: If the pointer is on a permitted row, the canvas MUST highlight all candidates of the row. A hidden candidate MUST show for this time, and also while it is in the choice. The tool MUST NOT change the visible state in the project.

### Key Entities

- **Choice**: a set of candidates, each with its source. It exists only while the tool is active. The project file does not contain it.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 004 | FR-061, content of the panel | FR-001 and FR-017 replace it |
| 004 | FR-062 and FR-063, one source | FR-006, FR-014 and FR-018 permit many sources |
| 004 | FR-064, click on a candidate | FR-012 and FR-013 apply to all sources |
| 004 | FR-070, a click in the layers panel does nothing | FR-005 gives it a function for this tool |
| 013 | FR-023, red only for destructive actions and warnings | FR-019 also permits it for the X that removes a selection |
| 004 | SC-011, 4 clicks and 1 key | SC-001 replaces it |

## Success Criteria

- **SC-001**: The user projects one line with two clicks and one key: Project, the line, Enter.
- **SC-002**: The user projects all geometry of a group with two clicks and one key.
- **SC-003**: The user projects two elements of different sketches with one command and removes the projections with one Undo.
- **SC-004**: In 100% of the frames, the tree, the canvas and the panel show the same choice.
- **SC-005**: With 10 000 candidates, a click shows its result in less than 0.2 seconds.

## Assumptions

- The tool Insert from Sketch does not change. It copies a full sketch from a different page.
- A selection from before the start of the tool does not go into the choice, because it is usually in the target.
- These items are out of scope: a selection rectangle on the canvas, projections from other pages, and a change of the target during the tool.
