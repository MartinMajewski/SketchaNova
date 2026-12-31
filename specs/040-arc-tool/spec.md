# Feature Specification: Arc tool and tool modes

See [specification 044](../044-polygon-tool/spec.md) for the To Corner and To Side modes of the Polygon tool.

**Feature Branch**: `040-arc-tool`

**Created**: 2026-12-29

**Status**: Implemented. The user approved this specification, its terms and the merge on 2026-12-29.

**Input**: User description (2026-12-29):

> remove both worktrees, then start with the Arc tool

> (Answer on 2026-12-29) Both, the choice is made by a long-click dropdown on the Arc icon in the ribbon band (a chevron shows that there are multiple modes). After a long click, a dropdown appears with one specific icon as button for each mode.

## Clarifications

### Session 2026-12-29

- Q: How does the user draw an arc? → A: In two modes: start, end and a point on the arc, or centre, start and end.
- Q: How does the user select the mode? → A: With a long click on the Arc button in the ribbon. A chevron shows that the button has modes. The menu has one icon button for each mode.
- Q: What happens after an arc? → A: The tool starts again with the first point of a new arc, as Circle does.
- Q: What happens if an arc closes an outline? → A: The same as for Line. The setting for automatic profiles applies, and the app asks before it closes an open profile.

## Terms

This feature adds these terms to the [glossary](../../docs/glossary.md). The user approved them on 2026-12-29.

| Term | Meaning |
|---|---|
| **Tool mode** | One of the ways in which a tool draws its element. |
| **Mode menu** | The menu of a ribbon button that shows the tool modes of this tool. |

The two tool modes of Arc have the names **Three Points** and **From Centre**.
A **long click** is a press of the primary button for 0.5 seconds on the same ribbon button.

## Present state

The ribbon shows Arc in the category Draw, but the command is a placeholder. A project can already contain arcs. The user can select an arc, drag its control points, connect it with Join, use it in a composed profile and give it a dimension. No ribbon button has more than one mode.

## User Scenarios & Testing

### User Story 1 - Draw an arc through three points (Priority: P1)

The user clicks the start, the end and a point on the arc.

**Why this priority**: This is the usual way to connect two existing ends with an arc.

**Independent Test**: Start Arc. Click (0, 0), (20, 0) and (10, 10) mm. The active sketch has one arc with the centre (10, 0), a radius of 10 mm and an angle of 180 degrees.

**Acceptance Scenarios**:

1. **Given** an editable active sketch, **When** the user starts Arc for the first time, **Then** the ribbon marks Arc, and the prompt asks for the start point.
2. **Given** a start point, **When** the user moves the pointer, **Then** the canvas shows a straight line from the start to the pointer.
3. **Given** a start and an end, **When** the user moves the pointer, **Then** the canvas shows the arc through the pointer with its radius and its angle. The project does not change.
4. **Given** this preview, **When** the user clicks, **Then** the app adds the arc. Its ends are at the two clicked positions. Arc stays active and asks for the next start point.
5. **Given** the pointer on the other side of the line between start and end, **When** the user clicks, **Then** the arc is on this side.

### User Story 2 - Draw an arc from its centre (Priority: P1)

The user clicks the centre, the start and the end.

**Why this priority**: Technical drawings often give the centre and the radius.

**Independent Test**: Select the mode From Centre. Click (0, 0) and (10, 0) mm. Move the pointer counter-clockwise and click (0, 25) mm. The arc has a radius of 10 mm, an angle of 90 degrees and its end at (0, 10) mm.

**Acceptance Scenarios**:

1. **Given** the mode From Centre, **When** the user clicks the centre and moves the pointer, **Then** the canvas shows the radius as a line and as a value.
2. **Given** a centre and a start, **When** the user turns the pointer around the centre, **Then** the preview arc goes from the start in the direction of this turn. It shows its radius and its angle.
3. **Given** a preview arc, **When** the user turns the pointer back over the start, **Then** the arc continues on the other side of the start.
4. **Given** a preview arc, **When** the user clicks beside the circle, **Then** the click gives only the direction. The end is on the circle, at the position that the preview shows.

### User Story 3 - Select the tool mode in the ribbon (Priority: P1)

The user holds the primary button on Arc and selects a mode.

**Why this priority**: The user requested this control. Later tools can use it, for example Rectangle, Circle and Polygon.

**Independent Test**: Press Arc for 0.5 seconds. The mode menu opens below the button with two icon buttons. Click From Centre. The tool asks for the centre. Restart the app and click Arc: the mode is still From Centre.

**Acceptance Scenarios**:

1. **Given** the ribbon, **When** the user looks at Arc, **Then** a chevron shows that Arc has modes. The other buttons have no chevron.
2. **Given** a closed mode menu, **When** the user clicks Arc for less than 0.5 seconds, **Then** Arc starts in the current mode or stops if active. With the menu open, this click only closes it.
3. **Given** a long click on Arc, **When** 0.5 seconds are over, **Then** the mode menu opens, also while the user still holds the button. The release does not start the tool and does not close the menu.
4. **Given** the open menu, **When** the user clicks a mode, **Then** the menu closes, and the tool starts in this mode. The Arc button shows the icon of this mode.
5. **Given** the open menu, **When** the user presses Escape or clicks outside, **Then** only the menu closes. The mode and the active tool do not change.
6. **Given** the ribbon, **When** the user presses the chevron, **Then** the menu opens or closes immediately. The release has no effect.
7. **Given** a small window in which Draw is one button, **When** the user opens its menu, **Then** the row of Arc also has the chevron and the mode menu.

### User Story 4 - Connect an arc to existing geometry (Priority: P1)

The user starts and ends an arc on the ends of lines.

**Why this priority**: Rounded outlines and slots need arcs that are connected to lines.

**Independent Test**: Draw two parallel lines. Connect their ends with two arcs. The four elements make a closed outline. Drag one common end: the line and the arc stay connected.

**Acceptance Scenarios**:

1. **Given** "Connect to existing points" is on, **When** the start or the end of a new arc is on an existing end point, **Then** the arc uses this end point.
2. **Given** the setting is on, **When** the centre is on an existing point, **Then** the centre gets a Coincident constraint, as for Circle.
3. **Given** the setting is off, **When** the user clicks an existing point, **Then** the arc uses only its position.
4. **Given** the setting for automatic profiles is on, **When** an arc closes an outline, **Then** the app makes one composed profile.
5. **Given** an open profile, **When** an arc closes its outline, **Then** the app asks to close this profile, as for Line.
6. **Given** a completed arc, **When** the user clicks its end as the start of the next arc, **Then** the two arcs use one common end point.

### User Story 5 - Cancel and correct (Priority: P1)

The user removes the points, stops the tool or removes the arc.

**Independent Test**: Click a start and an end. Press Escape two times. The first Escape removes both points. The second Escape stops the tool. The project does not change.

**Acceptance Scenarios**:

1. **Given** one or two points, **When** the user presses Escape, right-clicks the canvas or uses Undo, **Then** all points of the arc in progress go away, and the tool asks for the first point.
2. **Given** no point, **When** the user presses Escape or right-clicks the canvas, **Then** Arc stops.
3. **Given** a completed arc and no point, **When** the user uses Undo, **Then** the arc goes away in one step.

### Edge Cases

- **The three points are on one straight line**: The app adds nothing. Start and end stay, and the prompt asks for a point beside the line.
- **A point is at the position of the point before it**: The app adds nothing, keeps the points and asks for a different position.
- **The end has the same direction as the start (From Centre)**: The app adds nothing, because an arc of 360 degrees is a circle.
- **The end click is on an existing point that is not on the circle (From Centre)**: The point gives only the direction. The arc is not connected there. The mark for a connection does not show.
- **The third point is on an existing point (Three Points)**: Only the position applies. The arc goes through it without a constraint.
- **Start and end are the two ends of one line or one arc**: The arc is possible and closes the outline.
- **The start or the end is on an end of projected geometry**: Only the position applies, as for Line.
- **The centre is on a point of projected geometry**: The centre gets the Coincident constraint, as for Circle.
- **A change of the mode during an arc**: The points go away. The tool continues in the new mode.
- **The pointer leaves the button before 0.5 seconds**: No menu opens, and no tool starts.
- **Arc shows "Coming later" or a tool without modes gets a long click**: The present behaviour stays.
- **A locked, hidden or missing active sketch, and a change of the tool, the sketch, the page or the project**: The rules of Circle apply (specification 030, FR-009).

## Requirements

### Functional Requirements

**Arc**

- **FR-001**: Arc MUST add one arc to the active sketch from three clicks in each of the two modes.
- **FR-002**: In the mode Three Points, the clicks MUST be the start, the end and a point on the arc. The start and the end MUST be exactly at the clicked positions.
- **FR-003**: In the mode From Centre, the clicks MUST be the centre, the start and the direction of the end. The start MUST give the radius.
- **FR-004**: In the mode From Centre, the arc MUST follow the direction in which the user turns the pointer around the centre. Its angle MUST be less than 360 degrees.
- **FR-005**: The canvas MUST show a preview after each click. The preview of the arc MUST show its radius and its angle and MUST be equal to the result of the next click. A preview MUST NOT change the project.
- **FR-006**: Two positions with a distance of 0.001 mm or less MUST count as the same position. In the mode Three Points, a third point with this distance or less from the line through start and end MUST NOT make an arc.
- **FR-007**: The full arc MUST be one step with the name "Arc". If a part fails, the project MUST NOT change, and the app MUST give the reason.
- **FR-008**: A new arc MUST have the standard style and the next numbered name of the sketch, for example "Arc 1" (specification 037).
- **FR-009**: The tool MUST stay active after each arc. Escape, a right-click and Undo MUST first remove all points of the arc in progress. The rules of Circle for the target MUST apply.
- **FR-010**: The prompt MUST show the next action and the effect of Escape for each state.

**Positions and connections**

- **FR-011**: Snap grid and Snap points MUST apply to each click. Snap points has priority. Only the click for the centre MUST also use the centres of existing shapes.
- **FR-012**: With "Connect to existing points" on, the start and the end MUST use an existing end point at the clicked position. The centre MUST get a Coincident constraint. With the setting off, only the position applies.
- **FR-013**: In the mode From Centre, the end MUST connect to an existing end point only if this point is on the circle with a tolerance of 0.001 mm.
- **FR-014**: If a new arc closes an outline, the rules of Line MUST apply (specification 019, FR-041, and the defect record close-open-profile).
- **FR-015**: Existing geometry MUST NOT move when the user adds an arc.

**Tool modes in the ribbon**

- **FR-016**: The button of a tool with modes MUST show a chevron. A button without modes MUST NOT show it.
- **FR-017**: With the menu closed, a click MUST start the tool in the current mode or stop the active tool of this command. With the menu open, a short click MUST only close it. A long click MUST open the menu or keep it open. A press on the chevron MUST open or close the menu. The release MUST have no effect.
- **FR-018**: The mode menu MUST have one button with its own icon for each mode. The tooltip MUST give the name and the clicks of the mode. The menu MUST mark the current mode. All mode icons MUST have the class colour of their category, for Arc the colour of Draw. If the tool is active, the icon on the ribbon button MUST have the present colour of an active command (requested by the user on 2026-12-29).
- **FR-019**: The selection of a mode MUST close the menu, make this mode the current mode and start the tool. The ribbon button MUST then show the icon of this mode. Its label MUST stay "Arc".
- **FR-020**: The app MUST keep the current mode after a restart. The project file MUST NOT contain it. The first mode MUST be Three Points.
- **FR-021**: The mode menu MUST be available in each form of the category: with labels, with icons only, and as a row in the category menu. The command search MUST start the tool in the current mode.
- **FR-022**: The user MUST be able to open the mode menu and select a mode with the keyboard only.
- **FR-023**: While Arc is active, the properties panel MUST show the name of the current mode.
- **FR-024**: Arc MUST keep its location in the category Draw and MUST get the status "Implemented".

### Changes to earlier specifications

- Specification 002: a ribbon button can have tool modes (FR-016 to FR-022). A tool with modes stays one command in the catalogue.
- Specification 030, FR-004: the snap to centres also applies to the click for the centre of an arc.

## Success Criteria

- **SC-001**: n arcs need 3n clicks and one start of the tool. A change of the mode needs one long click and one click.
- **SC-002**: In 10,000 random arcs, both ends are on the arc with a tolerance of 0.001 mm. In the mode Three Points, the third point is also on it.
- **SC-003**: Two lines and two arcs make a slot without a gap, and the slot can have a fill.
- **SC-004**: After each cancellation, the project has no new point, element or constraint.
- **SC-005**: After save and open, each arc has the same geometry and the same connections.

## Assumptions

- The project file format does not change, because it already contains arcs.
- The feature needs two new original icons. `LICENSE-BRAND` already covers the folder `assets/icons/commands/`, thus its text does not change. The user examines the icons together with the plan.
- The icon of an arc in the layer tree does not change.
- The user sets an exact radius with Radius / Diameter after the drawing.
- These items are not in this feature: an arc that is tangent to a line, a series of arcs, input of numbers during the drawing, and modes for other tools.
- A press, a movement to a mode and a release as one gesture is also not in this feature. The user clicks the mode after the long click.
