# Feature Specification: Canvas tool cursor

**Feature Branch**: `006-canvas-tool-cursor`

**Created**: 2026-12-14

**Status**: Implemented on 2026-12-14

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: Show the standard pointer for idle work and selection. Show a precision cross and the active tool's icon during a tool operation.

## User Scenarios & Testing

### User Story 1 - Select geometry with the standard pointer (Priority: P1)

The user wants to see when a canvas click will select geometry.

**Why this priority** — The cursor must distinguish selection from an active tool operation.

**Independent Test** — Open a sketch with a line. Move the pointer across empty canvas and over the line. Select the line, then clear the selection.

**Acceptance Scenarios**

1. With no active tool, the standard pointer appears over both empty canvas and geometry.
2. A click on the line selects it. The standard pointer stays visible before and after the click.
3. When the user clears the selection, the standard pointer stays visible. Grid snap does not change this cursor.

### User Story 2 - Identify the active tool at the cursor (Priority: P1)

The user wants to identify the active tool and see the position that the tool will use.

**Why this priority** — The user can keep their attention on the sketch.

**Independent Test** — Start Line with grid snap on. Place the first point, then move the cursor and place the second point. Repeat with grid snap off. Start Line again and press Escape.

**Acceptance Scenarios**

1. When Line starts, the canvas shows one precision cross with the Line icon beside it. The icon matches the icon in the ribbon.
2. After the first point, the preview ends at the centre of the precision cross. With grid snap on, the cross moves between grid positions. With grid snap off, it follows the free position.
3. When the user completes the line or presses Escape, the standard pointer returns. The change occurs without more pointer movement.
4. When Project asks the user to select source geometry on the canvas, the cursor shows the Project icon. The Line icon disappears.
5. When the pointer moves onto a card, menu or dialog, that control uses its usual cursor. When the pointer returns to the canvas, the cursor reflects the active tool.
6. During the Line preview, pan and zoom keep the first point fixed in the sketch. The page strip shows the same position as the cross.

### Edge Cases

- Near a canvas edge, the icon stays visible where there is room. The centre of the cross stays at the tool position.
- If the Line tool waits for approval to show a hidden layer, the precision cross appears only after Line starts.
- If a command is disabled or is a placeholder, the canvas uses the standard pointer.
- If a tool waits for input from a panel, the canvas uses the standard pointer until the tool accepts canvas input.

## Requirements

### Functional Requirements

- **FR-001** — The canvas must show the standard pointer when no tool accepts canvas input. This applies before, during and after a selection click.
- **FR-002** — When a tool accepts canvas input, the canvas must show one precision cross at the tool point. The canvas must show the tool's existing icon beside the cross wherever it fits. If no adjacent position has sufficient space, the canvas must omit only the icon. A standard pointer must not appear at the same time.
- **FR-003** — The centre of the precision cross must show the position that the tool uses. For Line, the cross must agree with the preview, grid snap and point placement.
- **FR-004** — Cursor feedback must change when a tool starts, changes, completes or stops. The user must not need to move the pointer to see the change.
- **FR-005** — The cross and icon must appear only where the canvas accepts input for the tool. Cards, menus and dialogs must use their usual cursors.
- **FR-006** — The icon must stay beside the cross and clear of its centre. At a canvas edge, the icon must stay inside the canvas when space permits.
- **FR-007** — The cursor display must preserve selection, point placement, grid snap, pan, zoom and coordinate readout behaviour.

## Success Criteria

### Measurable Outcomes

- **SC-001** — The standard pointer appears over empty canvas, over selectable geometry, after selection and after the user clears the selection.
- **SC-002** — For a Line test with grid snap on and a test with it off, the cross, preview and second point agree in both tests.
- **SC-003** — The icon matches the current tool during the Line test and when a second tool accepts canvas input.
- **SC-004** — Completion, Escape and a tool change show the correct cursor without more pointer movement.
- **SC-005** — The cursor follows the canvas rules at a canvas edge and the usual control rules over a card, a menu and a dialog.

## Assumptions

- Use the existing tool icons. The feature adds no new icons.
- Ordinary selection is the idle canvas state. A selection that a tool requests is part of that tool operation.
- [Spec 005](../005-line-tool/spec.md) defines Line placement and grid snap. This feature changes the cursor display.
- Spec 012, FR-012 and FR-013, add the `Grab` and `Grabbing` cursors over editable control points. They apply only when no tool accepts canvas input. Over a non-editable control point, FR-014 adds a lock badge beside the standard pointer. It uses the badge placement of FR-006.
