# Feature Specification: Sketch profiles

**Feature Branch**: `019-sketch-profiles`

**Created**: 2026-12-22

**Status**: Implemented. The user approved this specification on 2026-12-22, tested the three stages and requested the merge on 2026-12-23.

**Changed by [specification 033](../033-constraint-solver/spec.md)**. FR-009 permits a change of the sweep angle if the constraints require it.

**Changed by [specification 020](../020-layer-tree-guides/spec.md)**, FR-007 to FR-013: a profile row has a plain count and no disclosure pill. A click on the row opens and closes the profile. This changes FR-030.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-014: Delete of a profile also deletes its elements. Dissolve Profile keeps them.

**Changed by [specification 031](../031-profile-kinds/spec.md)**: a circle and a polygon are natural profiles with their own fill. This changes FR-012, FR-015, FR-029, FR-030, FR-035 and story 2, scenario 7.

**Changed by [specification 022](../022-undo-redo/spec.md)**, FR-001: Undo is the way back for each profile command, Join and Separate.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 032](../032-move-between-sketches/spec.md)**

The rows in a composed profile show the drawing order. Their grips operate.
If a drag or Remove from Profile leaves an open profile, the app asks before it dissolves the profile.
Delete keeps its own rule. This changes FR-022, FR-030, FR-032, story 3 scenario 1 and story 4 scenario 2.

**Input**: User description (2026-12-22):

> In this feature we need to think a bit more about the data structure of the sketches. E.g. lines can have a fill but they do not have an area. Multiple line elements form a profile but are not interconnected. How can multiple loose geometrical elements be modeled and semantically connected to a closed profile without the need to constraint each element with an adjacent constraint to another? We need a datatype and method to append single events to a profile defining "group". Is grouping in the layer tree a feasible way or do we need a "curve" or "shape" datatype? Can we still preserve certain base event properties, like radius, centerpoints, control points but still connect them semantically to other elements?

The user approved the proposed solution on 2026-12-22: a profile refers to the existing elements, and it owns the fill.

## Clarifications

### Session 2026-12-22

- Q: Is a tree group, a "shape" that contains its segments, or a new datatype correct? → A: A new datatype, the profile. It refers to independent elements. The elements keep their properties.
- Q: How must the layer tree show a profile and its elements? → A: Nested. The profile is a row that the user can open. Its elements are inside it and not in the layer list. An edge that two profiles share shows in both.
- Q: Must a closed outline become a profile automatically? → A: No, this is the default. The user can switch on automatic creation in the settings. The settings open from the SketchaNova menu.

- Q: The review recommends three features. Is a division necessary? → A: No. One feature with three stages:
  1. Connections and arcs (Story 1).
  2. Profiles with the tree, the file format and the SVG export (Stories 2 to 6).
  3. Settings with the automatic creation (Story 7).
- Q (2026-12-23): Must a profile have stroke and construction settings? → A: Yes. A change writes the value to all elements. If the elements have different values, the control itself shows a mixed state.
- Q: How must a connected arc react to a drag of one end? → A: The other end stays, and the arc keeps its sweep angle. The centre and the radius change.

### Independent review 2026-12-22

A model of a different family (Gemini) reviewed the first draft and reported 14 findings. This version includes the corrections. The main changes are:

- A profile has its own visibility and lock state. A change of one profile thus does not change a profile that shares an edge.
- One arc rule applies to drags, Join and typed coordinates (FR-009 to FR-011).
- The export writes a profile as one shape only if no other profile shares its elements (FR-033).
- The migration has rules for the drawing order, projected fills and arc ends (FR-035).

## Terms

- **End point**: the start or the end of a line or an arc.
- **Connected**: two elements use the same end point. Two end points at the same position are not connected until the user joins them.
- **Chain**: a series of connected elements.
- **Loop**: a chain that returns to its first end point and has an area by the even-odd rule (FR-016). A circle and a regular polygon are each a loop of one element.
- **Profile**: a named set of elements that together describe an area.
- **Front, back**: the front element is the last one that the canvas draws. It is the top row in the layers panel.
- **Closed profile**: a profile in which each element is part of a loop. All other profiles are **open**.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connect elements at their end points (Priority: P1)

A maker draws an outline from single lines and arcs. The Line tool uses an existing end point again if the maker clicks on it. For geometry that is not connected, the maker selects the elements and starts **Join**. When the maker then drags a corner, the two adjacent elements follow. No constraint is necessary.

**Why this priority**: A profile needs connected elements. The connection is also useful without a profile.

**Independent Test**: Draw a square with four lines and click on the existing ends. Drag one corner. Make sure that the square stays connected and that the sketch has no constraint.

**Acceptance Scenarios**:

1. **Given** Snap points is on and the sketch has a line, **When** the user clicks near an end of this line with the Line tool, **Then** the new line uses this end point, and a mark shows the end point before the click.
2. **Given** Snap points is off, **When** the user clicks at the same position, **Then** the new line gets its own end point.
3. **Given** four lines whose ends have the same positions but are not connected, **When** the user selects them and starts Join, **Then** the square has four end points and no position changes.
4. **Given** two selected lines with a gap of 3 mm between their nearest ends, **When** the user starts Join, **Then** the end of the line that the user selected last moves to the other end, and the lines are connected.
5. **Given** two connected lines, **When** the user selects one of them and starts Separate, **Then** the lines have separate end points at the same position. A drag of one end does not move the other line.
6. **Given** two connected arcs that are part of a closed outline, **When** the user drags one corner of the outline, **Then** all elements stay connected, and each arc passes through its two end points.
7. **Given** a chain of connected arcs, **When** the user drags one end or types a new coordinate for it in the properties panel, **Then** the far ends of the arcs stay, and each arc passes through its two end points.
8. **Given** an element that is locked, **When** a Join must move an end of this element, **Then** the app refuses the Join, gives the reason and changes nothing.

---

### User Story 2 - Create a profile with a fill (Priority: P1)

The maker selects one edge of a closed outline and starts **Create Profile**. The app follows the outline and makes a profile. The maker sets a fill in the properties panel. The lines and arcs keep their length, radius, centre, control points and constraints.

**Why this priority**: This is the purpose of the feature.

**Independent Test**: Open the Mounting plate sample. Select the bottom edge and start Create Profile. Set a fill. Make sure that the fill has the exact shape of the plate, with the round corner. Select the corner arc and change its shape with a control point. Make sure that the fill follows.

**Acceptance Scenarios**:

1. **Given** a closed outline of lines and arcs, **When** the user selects one edge and starts Create Profile, **Then** a profile with all edges of the outline exists and is the selection.
2. **Given** an outline whose ends have the same positions but are not connected, **When** the user starts Create Profile, **Then** the app joins these ends as part of the same change.
3. **Given** a closed profile, **When** the user switches on the fill, **Then** the canvas fills the area, also if the outline is not convex.
4. **Given** an outline and a circle inside it, **When** the user selects both and starts Create Profile, **Then** one profile exists, and the circle is a hole without a fill.
5. **Given** a filled profile, **When** the user drags a control point of one of its elements, **Then** the fill follows during the drag.
6. **Given** a line, **When** the user selects it, **Then** the properties panel shows no fill setting.
7. **Given** a circle without a profile, **When** the user switches on its fill in the properties panel, **Then** the circle becomes a profile of one element with this fill.
8. **Given** an end point where three elements meet, **When** the user selects one element and starts Create Profile, **Then** the app makes no profile. It asks the user to select all edges of the outline.
9. **Given** two adjacent outlines with one common edge, **When** the user makes a profile from each outline, **Then** both profiles refer to the same edge, and a change of this edge changes both areas.

---

### User Story 3 - Change a profile (Priority: P2)

The maker adds an element to a profile, removes one, or removes the profile and keeps its elements. If the outline is no longer closed, the profile stays. It shows that it is open, and it has no visible fill. When the maker closes the outline again, the fill returns.

**Why this priority**: An outline changes during the design. The name and the fill of the profile must stay.

**Independent Test**: Remove one edge from a filled profile. Make sure that the profile shows "Open" and that its fill is not visible. Add the edge again. Make sure that the fill returns with the same colour.

**Acceptance Scenarios**:

1. **Given** a filled profile, **When** the user removes one edge from it, **Then** the edge stays in the layer, the profile shows "Open", and the fill is not visible.
2. **Given** an open profile and the missing edge, **When** the user selects both and starts Add to Profile, **Then** the profile is closed, and the fill returns with the same colour.
3. **Given** a selected open profile, **When** the canvas shows it, **Then** a mark shows each open end.
4. **Given** a profile, **When** the user starts Dissolve Profile, **Then** the profile and its fill go away. All elements, connections and constraints stay.
5. **Given** a closed profile, **When** the user adds a circle that is inside it, **Then** the circle is a hole.
6. **Given** a profile whose elements have different line widths, **When** the user selects it, **Then** the width field shows "Mixed". **When** the user sets a width, **Then** all elements have this width and keep their own colours.

---

### User Story 4 - See profiles in the layer tree (Priority: P2)

The layers panel shows a profile as one row below its layer. The maker opens the row to see the elements. A click on the row selects the full profile.

**Why this priority**: The tree becomes short, and the maker sees which elements are connected.

**Independent Test**: Make a profile from five elements in a layer with eight elements. Make sure that the layer shows four rows. Open the profile and make sure that it shows five elements.

**Acceptance Scenarios**:

1. **Given** a layer with a profile, **When** the user opens the layer, **Then** the profile shows as one closed row with its name and the number of its elements. Its elements do not show in the list of the layer.
2. **Given** a profile row, **When** the user opens it, **Then** its elements show one level below it, in the sequence of the outline.
3. **Given** a profile row, **When** the user clicks it, **Then** the profile is the selection, and the canvas highlights all its elements.
4. **Given** an element that two profiles share, **When** the user opens both rows, **Then** the element shows in both. A selection of the element highlights both rows.
5. **Given** a profile row, **When** the user drags it to a different position in its layer, **Then** the drawing order of the full profile changes.
6. **Given** two profiles with a common edge, **When** the user hides or locks one of them, **Then** the other profile does not change, and the common edge stays visible.
7. **Given** a filled profile on the canvas, **When** the user clicks inside its fill and not on an element, **Then** the profile is the selection.

---

### User Story 5 - Keep existing projects and copies correct (Priority: P1)

The maker opens a project from before this feature. All drawings have the same look. A filled circle or polygon is now a profile of one element.

**Why this priority**: The fill gets a new owner. Without this story, existing projects lose their fills.

**Independent Test**: Open the format 1 sample and the start samples from before this feature. Compare the canvas and the SVG export before and after the change.

**Acceptance Scenarios**:

1. **Given** a project of format 1 with a filled polygon, **When** the user opens it, **Then** the polygon is a profile with the same fill, the same position in the drawing order and the same look.
2. **Given** a project of format 1 with a fill value on a line, **When** the user opens it, **Then** the line has no fill. The look does not change, because this fill was never visible.
3. **Given** a project with profiles, **When** the user saves, closes and opens it, **Then** all profiles, names, fills and connections are the same.
4. **Given** a selected profile, **When** the user copies and pastes it, **Then** the copy is a profile with new elements, the same fill and the same connections.
5. **Given** geometry in the clipboard from the version before this feature, **When** the user pastes it, **Then** the paste works, and a visible fill stays.
6. **Given** a damaged file whose profile refers to a missing element, **When** the user opens it, **Then** the app refuses the file with a reason. Open projects do not change.

---

### User Story 6 - Export a profile as one shape (Priority: P2)

The maker exports a profile to SVG. The file contains one closed shape with exact arcs, and not single lines. A laser program can thus cut the outline in one movement. No edge is in the file two times.

**Why this priority**: This is the main advantage for the production. The export must also not lose the fill.

**Independent Test**: Export the Mounting plate with its profile. Open the file in Inkscape. Make sure that the outline is one closed object with the correct fill and with a round corner of the exact radius.

**Acceptance Scenarios**:

1. **Given** a closed profile whose elements have the same line style, **When** the user exports it and no other profile shares its elements, **Then** the file has one closed shape with the fill, the line and all holes. The single elements are not in the file again.
2. **Given** a closed profile with different line styles, **When** the user exports it, **Then** the file has the fill as a shape without a line, and each element one time with its own line style.
3. **Given** two profiles with a common edge, **When** the user exports them, **Then** each fill is a shape without a line, and each edge is in the file one time.
4. **Given** the option Fills is off, **When** the user exports a closed profile with one line style and without shared elements, **Then** the file has one closed shape without a fill.
5. **Given** an open profile, **When** the user exports it, **Then** the file has its single elements and no fill.

---

### User Story 7 - Create profiles automatically (Priority: P3)

The maker opens **Settings** in the SketchaNova menu and switches on the automatic creation of profiles. When the maker then closes an outline with the Line tool or with Join, the app makes a profile without a fill.

**Why this priority**: It saves one step for each outline. The other stories work without it.

**Independent Test**: Switch on the setting. Draw a triangle with three connected lines. Make sure that a profile exists after the third line. Switch off the setting and draw a second triangle. Make sure that no profile appears.

**Acceptance Scenarios**:

1. **Given** the first start of the app, **When** the user opens Settings, **Then** the setting "Create a profile when an outline closes" is off.
2. **Given** the setting is on, **When** a new line closes an outline, **Then** the app makes a profile without a fill in the same change as the line.
3. **Given** the setting is on, **When** a new line gives an outline with an end point where three or more elements meet, **Then** the app makes no profile.
4. **Given** the user changed the setting, **When** the app starts again, **Then** the setting has the changed value.
5. **Given** the user switches on the setting, **When** the sketch has closed outlines already, **Then** these outlines do not change.

### Edge Cases

- **Two lines between the same two end points**: They have no area. They are not a loop.
- **A line and an arc between the same two end points**: They have an area. They are a loop.
- **Loops that cross each other or an outline that crosses itself**: The fill follows the rule of FR-016. The app does not split the elements.
- **Lines that cross without a common end point**: They are not connected. A profile from them needs the Split function of a later specification.
- **An outline that touches itself at one end point, for example the figure 8**: Four elements meet at this point. The app refuses one profile and gives the reason. Two profiles, one for each loop, are possible.
- **A profile that loses its last element**: The profile goes away.
- **Construction geometry**: It can be part of a profile. See FR-034 for the export.
- **Projected geometry**: It is read-only and cannot be part of a profile. The user cannot join it.
- **A hidden element in a visible profile**: Its line does not show. The fill shows, because it depends only on the profile.
- **A symmetric outline that crosses itself, for example a bow tie**: It has an area by the even-odd rule. It is a loop.
- **An arc end that a drag moves across the other end**: The arc turns with its ends and keeps its sweep angle.
- **A Join of the two ends of one line**: The app refuses it, because the line would have no length.
- **A drag that cannot keep an arc valid**: The outline keeps its last valid state of the drag (specification 012, FR-020).
- **A Join against a constraint, for example a distance of 5 mm between the two ends**: The app refuses the Join and names the constraint.
- **A Join of the second ends of two lines that already have a common end**: The app refuses it, because the two lines would be identical.

## Requirements *(mandatory)*

### Functional Requirements

**Connections (Story 1)**

- **FR-001**: A connection between two elements MUST be a common end point. A connection MUST NOT need or make a constraint.
- **FR-002** (changed by [specification 030](../030-circle-tool/spec.md), FR-012: the setting "Connect to existing points" must also be on): With Snap points on, a click of the Line tool within 6 screen points of an end point MUST use this end point again. This has priority over Snap grid. If Snap grid moves the cursor marker to an end point, the click MUST also use this end point (added after the user test on 2026-12-22). The end points of visible lines and arcs in the active sketch apply. An end point of projected geometry gives only its position, and the new line gets its own end point. This changes specification 005, FR-006 and FR-009.
- **FR-003**: The canvas MUST mark the end point that the next click of the Line tool uses.
- **FR-004**: Join MUST connect all end points of the selected elements that are at the same position and are not connected yet. "The same position" is a distance of 0.001 mm or less.
- **FR-005**: If exactly two elements are selected and FR-004 finds no pair, Join MUST connect their nearest two end points that no other selected element uses. The end of the element that the user selected last MUST move. If this element is an arc, FR-009 applies. Elements that are not selected and use the moved end point MUST follow. If one of them is locked, the app MUST refuse the Join.
- **FR-006**: Join MUST keep each constraint. A Coincident constraint between two joined end points MUST go away, because the connection replaces it. If a different constraint would then refer to one point two times, or to an element and its own end point, the app MUST refuse the Join.
- **FR-007**: Separate MUST give each selected element its own end points at the same positions. Constraints of the common end point MUST stay with the elements that are not selected. If all elements of the end point are selected, the constraints MUST stay with the back element.
- **FR-008**: Join and Separate MUST refuse a change of locked or projected geometry.
- **FR-009**: If a change moves one or two end points of an arc, the arc MUST keep its sweep angle. An end point that the change does not move MUST stay. The centre and the radius MUST follow. This rule applies to drags, to Join and to coordinates in the properties panel. Specification 012, FR-019, stays in effect in two cases only. In the first case, the user drags the centre of the arc. In the second case, the user drags an end of the arc, and the opposite end is not connected. This changes specification 012, FR-019.
- **FR-010**: If a drag would give an arc that does not obey FR-011, the drag MUST keep the last valid state. The app MUST refuse other such changes and give the reason. For example, two arcs can need different positions of one common centre.
- **FR-011**: After each change, each end point of an arc MUST be on the arc with a tolerance of 0.001 mm.

**Profile (Stories 2 and 3)**

- **FR-012**: A profile MUST have an identity, a name, an optional fill and its own visibility and lock state. It MUST have a position in the drawing order of its layer. It MUST have one or more elements of one sketch. The elements MUST be lines, arcs, circles or regular polygons.
- **FR-013**: A profile MUST only refer to its elements. Each element MUST keep its type, name, line style, values, control points, constraints, visibility and lock. The user MUST be able to select and edit each element as before.
- **FR-014**: One element MAY be part of two or more profiles.
- **FR-015**: A line, an arc and a point MUST NOT have a fill. Only a profile has a fill.
- **FR-016**: The fill MUST use the even-odd rule: a loop inside a loop is a hole, and a loop inside a hole has a fill again.
- **FR-017**: The app MUST calculate from the geometry if a profile is closed or open. An open profile MUST keep its fill value but MUST NOT show the fill. The fill of a closed profile MUST show if the profile and its layer are visible.
- **FR-018**: The canvas MUST show the fill for each shape of a closed profile, also for shapes that are not convex and for shapes with holes.
- **FR-019**: Create Profile MUST make one profile from the selected elements. If one line or arc is selected, the app MUST follow its chain, which includes end points at the same position (FR-004). If the chain does not close, the profile is open, and the app MUST tell the user.
- **FR-020**: Create Profile and Add to Profile MUST do the Join of FR-004 for their elements in the same change. They MUST NOT move an end point by more than 0.001 mm.
- **FR-021**: In one profile, a maximum of two elements MUST meet at each end point. If the selection or the chain does not obey this, the app MUST refuse the command and ask for a selection of the edges of one outline.
- **FR-022**: Add to Profile MUST add the selected elements to the one selected profile. The user MUST be able to select a profile and elements together with Shift. Remove from Profile MUST remove the selected elements and keep them in the layer. If a selected element is part of two or more profiles, the user MUST also select the applicable profile.
- **FR-023**: Dissolve Profile MUST remove the profile and keep its elements and connections.
- **FR-024**: If an element goes away, its profiles MUST lose it. A profile without elements MUST go away.
- **FR-025**: Each command MUST be one project change. If the selection does not agree with a command, the command MUST be disabled and its tooltip MUST give the reason (specification 002, FR-008). If the app finds the problem only after the start, the project MUST stay the same, and the app MUST give the reason.
- **FR-026**: If a layer, one of its parent groups, the profile or an element is locked, the app MUST refuse each command that changes it.

**Commands and panels (Stories 1 to 4)**

- **FR-027**: The ribbon MUST have a heading "Profile" at Sketching → Sketch → Modify. Its commands MUST be Create Profile, Add to Profile, Remove from Profile, Dissolve Profile, Join and Separate. Join moves from its current location in Modify. Specification 002 and its catalogue MUST change in the same commit. Each command MUST have a drawn icon (specification 017, FR-013).
- **FR-028**: The canvas context menu MUST show the commands of the command table for the current selection.
- **FR-029**: For a selected profile, the properties panel MUST show the name, the fill, the state (closed or open) and the number of elements. For a selected circle or polygon in no profile, it MUST show a fill setting that makes a profile. For a circle or polygon that is the only element of one profile, it MUST show the fill of this profile. If the user switches off a fill, the profile MUST stay without a fill.
- **FR-030**: The layers panel MUST show profiles as in Story 4. The type icon of a profile MUST have the class colour of Modify (added after the user test on 2026-12-22; this extends specification 014, FR-001). The profile row MUST have the type icon, the name and the disclosure pill with the element count. It MUST also have the visibility control, the lock control and the grip. The row rules of specifications 011, 015 and 017 apply. An open profile MUST show the word "Open". The count of a layer MUST be the number of its direct rows. The sequence of the elements MUST be: the outer loop, the other loops, then the open chains.
- **FR-031**: The visibility control and the lock control of a profile row MUST change only the profile, not its elements. A hidden profile hides its fill and its elements. A locked profile locks its elements. A shared element MUST show if one of its profiles is visible, and MUST be locked if one of its profiles is locked.
- **FR-032**: The canvas MUST draw a profile at its position in the drawing order: first the fill, then the lines of its elements. The canvas MUST draw a shared element one time, with its front visible profile. The grip of an element row inside a profile MUST be disabled with a tooltip. This changes specification 011, FR-008 and FR-013. A new profile gets the position of its front element.
- **FR-042**: A click on the canvas inside a visible fill MUST select the profile if no element is at the pointer. If two or more fills are there, the front one applies. A locked profile does not apply. For a selected profile, the canvas MUST show the control points of all its elements.
- **FR-044** (added by the user on 2026-12-23): The properties panel of a profile MUST have the settings Stroke (colour and width) and Construction. A change of one setting MUST write this value to all elements of the profile and MUST NOT change the other settings. The profile MUST NOT store an own value, so a later change of one element stays possible. If the elements have different values, each control MUST show a mixed state: a colour field with four quads that show up to four different colours of the elements (changed after the user test on 2026-12-23), the text "Mixed" in the width field and a dash in the checkbox. A tooltip MUST explain it. A click on a mixed checkbox MUST switch the setting on for all elements. If one element is locked, the three settings MUST be disabled with the reason.
- **FR-043**: Each new icon MUST obey specification 017, FR-014. `ATTRIBUTION.md`, `LICENSE-BRAND` and `NOTICE` MUST include the new icons. The user MUST approve the change of `LICENSE-BRAND`.

Command table. "Elements" are lines, arcs, circles and polygons that are not projected.

| Selection | Commands in the context menu |
|---|---|
| One line or arc | Create Profile, Separate |
| One circle or polygon | Create Profile |
| Two or more elements | Create Profile, Join, Separate |
| One or more elements that are in a profile | Remove from Profile, in addition to the rows above |
| One profile | Dissolve Profile |
| One profile and one or more elements | Add to Profile, Remove from Profile |
| Two or more profiles, or projected geometry | None of these commands |

**SVG export (Story 6)**

- **FR-033**: The SVG export MUST write a closed profile as one shape with its line only if its elements obey three conditions. All go into the file, all have the same line style, and none is in a different profile. For all other closed profiles, it MUST write the fill as a shape without a line, and then the elements one by one. Arcs MUST be exact. The line of each element MUST be in the file a maximum of one time, at its drawing position on the canvas.
- **FR-034**: The export MUST write the fill of a profile only if Fills is on and the profile is closed. For a hidden profile, the option Hidden layers MUST also be on. For a profile with construction geometry, the option Construction geometry MUST also be on. A hidden profile MUST stay hidden in the file.

**Files and clipboard (Story 5)**

- **FR-035**: The project file MUST get format 2. The app MUST open each file of format 1 and MUST change each fill of a circle or a polygon to a profile with one element. The profile MUST get the name, the visibility, the lock state and the drawing position of the element. The element itself is then visible and not locked. A fill of projected geometry MUST go away, because the app cannot make one. If an arc end of format 1 is not on its arc, the app MUST put it on the arc. If a different element uses this end point, the arc MUST get its own end point.
- **FR-036**: The app MUST check each profile when it opens a file. The profile has one or more elements, and all references exist. The element types are permitted, and no element is projected or present two times. The profile obeys FR-021.
- **FR-037**: A copy of a profile MUST contain its elements, its fill and its connections. A copy of only some elements MUST NOT contain the profile. Insert from Sketch MUST copy all profiles of the sketch.
- **FR-038**: The app MUST accept clipboard geometry of format 1 and change it as in FR-035.

**Settings (Story 7)**

- **FR-039**: The SketchaNova menu already has the entry Settings, which is disabled. This feature MUST enable it with the shortcut `Cmd/Ctrl+,`. It MUST open a modal settings window with the same look and the same close actions as the About window. This changes specification 003, FR-007.
- **FR-040**: The settings window MUST have the setting "Create a profile when an outline closes". The default is off. A change MUST apply immediately, and the app MUST keep it after a restart. The project file MUST NOT contain it.
- **FR-041**: With the setting on, the Line tool and Join MUST make one profile without a fill for each outline that they close. The app MUST NOT make a profile if FR-021 refuses it or if a profile with the same elements exists. If an outline can close an open profile, see [close-open-profile](../../docs/defects/close-open-profile.md).

### Key Entities

- **Profile**: A named reference to one or more elements of one sketch. It has a fill, a position in the drawing order and a calculated state (closed or open).
- **Loop**: The sequence of the elements around one closed outline in a profile. A profile can have more than one loop.
- **End point**: A position that one or more elements use. A common end point is the connection.
- **Application setting**: A value that belongs to the app of the user and not to a project.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user makes a filled profile from a closed outline of 100 elements without branches with one selection, one command and one fill setting.
- **SC-002**: An outline of 20 lines and arcs is a profile with 0 constraints. After 100 drags of different corners, all elements are connected, and no gap is larger than 0.001 mm.
- **SC-003**: Create Profile moves no point if the ends have equal positions. In all other cases, it moves no end point by more than 0.001 mm.
- **SC-004**: 100% of the format 1 samples have the same look on the canvas before and after the change. The size and position of each exported shape agree to 0.001 mm.
- **SC-005**: In the exported file, no edge of a profile is present two times.
- **SC-006**: The area of an exported profile with arcs and one hole agrees with the calculated area to 0.01%.
- **SC-007**: On a page with 1 000 elements in 100 filled profiles, each drag step takes 16 ms or less. This time includes the changed profile and its fill. The test uses an optimised build on the Mac of the user.
- **SC-008**: All refused commands leave the project unchanged.

## Assumptions

- The Mounting plate sample is the reference for outlines with arcs. Flange 01 stays the reference for the general look. Its outer edge and its bores can become one profile with holes for the tests.
- Undo does not exist yet. Dissolve Profile and Separate are thus the way back for Create Profile and Join.
- The constraint solver does not exist yet. A drag does not keep a Tangent constraint. This is the same as before this feature.
- No command deletes a single element today. FR-024 applies when a later specification adds this command.
- The tolerance of 0.001 mm is the current tolerance for positions in the specifications.
- These items are out of scope:
  - a drop of a control point on an end point as a Join
  - the area search for crossing lines, and Split
  - Offset and the boolean operations
  - the projection of a full profile as one object
  - DXF export
  - other settings than the setting of FR-040

## Change from specification 042

The [information area](../042-pin-constraint/contracts/properties-panel.md) explains open profiles, locked members and construction geometry without a fill.
