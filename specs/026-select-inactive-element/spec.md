# Feature Specification: Select an element of an inactive sketch

**Feature Branch**: `026-select-inactive-element`

**Created**: 2026-12-27

**Status**: Implemented. The user approved this specification and the merge on 2026-12-27.

**Changed by [specification 028](../028-selected-row-highlight/spec.md)**, FR-007 and FR-008: a click without the command key on an element of an inactive sketch keeps the selection. The command key on a locked element makes its lock flash.

**Input**: User description (2026-12-27):

> In SketchaNova a sketch element that does not belong to the currently active sketch, cannot be selected in any way
>
> Feature: Show a tooltip "Control+Click to select element and sketch" with the implementation of modifier-clicking on an element of inactive sketch makes the sketch active and selects the element.

## Clarifications

### Session 2026-12-27

- Q: Which key does the user hold on macOS? → A: Command. On Windows and Linux, the key is Control. On macOS, Control+Click is the standard click for the context menu.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds no term. In this specification:

- An **inactive sketch** is a visible sketch of the current page that is not the active sketch.
- The **command key** is Command on macOS and Control on Windows and Linux.
- The **line** of an element is its drawn curve, without the fill of a profile.

## Present state

- On the canvas, a click on an element of an inactive sketch selects nothing (specification 004, FR-064 and FR-065). The tooltip shows only the name of the sketch.
- In the layer tree, a click on an element already makes its sketch active and selects the element. The user must first find the element in the tree.

## User Scenarios & Testing

### User Story 1 - Select an element of an inactive sketch on the canvas (Priority: P1)

The user sees an element on the canvas and wants to work on it. The user does not know its sketch or does not want to look for it in the layer tree. One click with the command key makes the sketch active and selects the element.

**Why this priority**: This is the request of the user.

**Independent Test**: Open Flange 01 with Guide as the active sketch. Hold the command key and click the outer circle. Profile is the active sketch, and the circle is the only selected element.

**Acceptance Scenarios**:

1. **Given** Guide is active and no tool is active, **When** the user clicks the outer circle of Profile with the command key, **Then** Profile becomes the active sketch and only this circle is selected.
2. **Given** selected elements in Guide, **When** the user does the same click, **Then** the selection contains only the circle.
3. **Given** the same start, **When** the user clicks the circle without a key or with Shift only, **Then** the active sketch does not change and the circle is not selected.
4. **Given** the circle is now selected, **When** the user clicks a different element of Profile with the command key, **Then** this element is added to the selection, as today.

### User Story 2 - Learn the click from the tooltip (Priority: P1)

**Why this priority**: Without the tooltip, the user cannot find the function.

**Independent Test**: Put the pointer on an element of an inactive sketch and read the tooltip.

**Acceptance Scenarios**:

1. **Given** no tool is active, **When** the pointer is on an element of Profile and Profile is inactive, **Then** the tooltip shows "Profile" and below it "Command+Click to select element and sketch" on macOS.
2. **Given** the same state on Windows or Linux, **Then** the second line is "Control+Click to select element and sketch".
3. **Given** the pointer is on an element that this click cannot select, **Then** the tooltip shows only the name of the sketch.

### Edge Cases

- **Locked element, sketch or group**: the click selects nothing and the active sketch does not change. This is the present rule for the canvas.
- **Hidden element or sketch**: there is no tooltip and no selection.
- **Lines of the active and an inactive sketch at the same position**: the active sketch has priority. The user can select the other element in the layer tree.
- **Line of an inactive sketch on a fill of the active sketch**: the click with the command key selects the line. A click without a key selects the profile with the fill, as today.
- **Lines of two or more inactive sketches at the same position**: the nearest line that is not locked wins. At an equal distance, the present sequence applies.
- **Fill of an inactive sketch**: only the line reacts. The fill shows no tooltip, as today.
- **Active tool** (for example Line, Project or Insert from Sketch): the present rules of the tool apply. The second line of the tooltip does not show.
- **Control point of the selection below the pointer**: the control point has priority, as today.

## Requirements

### Functional Requirements

- **FR-001**: If no tool is active, a click with the command key on the line of an element of an inactive sketch MUST make this sketch active and select the element.
- **FR-002**: After this click, the selection MUST contain only this element. No group and no sketch MUST stay selected in the layer tree.
- **FR-003**: A click without the command key on an element of an inactive sketch MUST NOT select it and MUST NOT change the active sketch.
- **FR-004**: This click MUST NOT select a locked or hidden element. This includes an element in a locked or hidden sketch or group.
- **FR-005**: The priority below the pointer MUST be: a control point, a line of the active sketch, a line of an inactive sketch, a fill of the active sketch. The third item applies only with the command key.
- **FR-006**: If FR-001 can select the element below the pointer, the tooltip MUST show the name of its sketch and a second line. The second line MUST be "Command+Click to select element and sketch" on macOS and "Control+Click to select element and sketch" on Windows and Linux.
- **FR-007**: If FR-001 cannot select the element, the tooltip MUST show only the name of the sketch, as today.
- **FR-008**: This click MUST NOT change the project and MUST NOT add an undo step.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 004 | FR-064, a click selects only geometry of the active sketch | FR-001 adds the click with the command key |
| 004 | FR-065, geometry of other sketches does not react to a click | FR-001 and FR-006 add the exception and the second line |
| 004 | SC-012, 100 % of the clicks select nothing | It applies to clicks without the command key |

## Success Criteria

- **SC-001**: The user selects a visible, unlocked element of an inactive sketch with one click, if no line of the active sketch covers it.
- **SC-002**: 100 % of the clicks without the command key on elements of inactive sketches keep the active sketch.
- **SC-003**: The tooltip shows the second line for each element that the click can select, and for no other element.

## Assumptions

- The tooltip keeps the name of the sketch, because the user must know which sketch becomes active.
- A selection contains elements of one sketch only (specification 021). Thus this click replaces the selection and does not add to it.
- The click in the layer tree does not change.
- These items are out of scope: a change of the key in the settings, a selection from two or more sketches, and the selection of an inactive sketch through its fill.
