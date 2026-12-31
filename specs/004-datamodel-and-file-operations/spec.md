# Feature Specification: Data model and file operations

See [specification 044](../044-polygon-tool/spec.md) for format 7 and the polygon constraint.

**Feature Branch**: `004-datamodel-and-file-operations`

**Created**: 2026-12-13

**Status**: Implemented

**Changed by [specification 039](../039-dimension-constraints/spec.md)**. The format version changes, and a constraint can have a position.

**Changed by [specification 033](../033-constraint-solver/spec.md)**. The constraints in FR-001 now control the geometry. A command refuses a conflict.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-002 to FR-007: in the layers panel, the command key adds one item and Shift selects a range. This changes the selection rules of FR-064 for the panel. FR-012 to FR-017 add the deletion of groups, layers and elements.

**Changed by [specification 022](../022-undo-redo/spec.md)**, FR-001 and FR-019: Undo and Redo exist. The deletion of a page (FR-040) and the removal of a projection (FR-067) open no question.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 025](../025-page-tabs/spec.md)**, FR-001 and FR-005: the page tab of FR-038 is on the top edge of the layer panel and has a menu with Rename and Delete. FR-005b: each deletion of a page opens a question again. The removal of a projection still opens none.

**Changed by [specification 024](../024-project-selection/spec.md)**: the Project tool accepts geometry of many sketches directly in the layer tree and on the canvas. This changes User Story 8, FR-061 to FR-064, FR-070 and SC-011. The buttons Choose Sketch and Select All do not exist.

**Changed by [specification 030](../030-circle-tool/spec.md)**, FR-014: a Coincident constraint between two points has an effect now. If one point moves, the other point follows.

**Changed by [specification 026](../026-select-inactive-element/spec.md)**, FR-001 and FR-006: a click with the command key on an element of an inactive sketch makes this sketch active and selects the element. This changes FR-064, FR-065 and SC-012.

**Input**: User description: "Implement the first version of the data model that will be used to represent the sketches drawn." Revision 2: "Hold one Sketch per Layer and one Layer-graph per page, and multiple pages per project. Constraint only within one sketch but project points and lines onto other sketches on demand. […] this feature includes opening, saving and closing a project […]. Moreover, a model versioning system is needed […]. Backward compatibility is a requirement. Forward compatibility is not supported." Revision 3: layer graph confirmed. No projection across pages; in its place, a copy of sketch geometry with the clipboard and an Insert tool. An older file is written over after a warning. Revision 4: delete a page; short label for the Insert tool; Move, Scale and Rotate can stay "Coming later". Revision 5: a Project tool in the Insert category; all geometry can be projected; only the active sketch and its projected geometry can be used for snapping and constraints; other layers are visual reference.

## Context

The click-dummy (spec 001) stores each element with its own copy of its points. Two lines that meet at a corner have two separate corner points. A constraint is only a label on one element. It does not tell which elements it binds. The application cannot save a project.

This feature replaces the click-dummy model with the first real data model, and adds the project file. A project holds pages. Each page holds a layer graph. Each layer holds one sketch. A sketch holds points, elements and constraints. A sketch can show geometry of a different sketch as projected geometry. A projection stays on one page. To use geometry on a different page, the user copies it. The project file holds a format version. The application opens older versions and refuses newer versions.

`research.md` compares this model with SolidCraft, Fusion, FreeCAD and AutoCAD.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Connected geometry in a sketch (Priority: P1)

The user draws a closed outline of lines and arcs in the sketch of one layer. The elements that meet at a corner share one corner point. If the corner point moves, the ends of all elements at this corner move with it.

**Why this priority**: Closed outlines are the base of laser-cut parts. Separate corner points open the outline after the first change, and the cut path breaks.

**Independent Test**: Load the sample mounting plate. Move the corner point between the bottom edge and the right edge by a known distance. Make sure that both edges now end at the new position, and that the outline stays closed.

**Acceptance Scenarios**:

1. **Given** the sample mounting plate, **When** the corner point of two edges moves by 10 mm, **Then** both edges end at the new position.
2. **Given** a line and an arc share an end point, **When** the user asks which elements use this point, **Then** the answer is the line and the arc.
3. **Given** a closed outline, **When** the user deletes one edge, **Then** the corner points that other elements use stay, and the corner points that no element uses go away.

---

### User Story 2 - Constraints bind elements of one sketch (Priority: P1)

Each constraint refers to the points and elements of its sketch that it binds, and it holds its value. The properties panel shows each constraint of the selected element with the names of the other bound elements.

**Why this priority**: The constraint solver needs to know what each constraint binds. Without this, the product cannot be constraint-driven (constitution, principle I).

**Independent Test**: Load the sample. Select the right edge. Make sure that the Perpendicular constraint names the bottom edge. Delete the bottom edge. Make sure that the Perpendicular constraint is gone, and that all other constraints stay.

**Acceptance Scenarios**:

1. **Given** a Distance constraint between two points, **When** the user reads the constraint, **Then** it gives the two points and the value in millimetres.
2. **Given** an element with three constraints, **When** the user deletes the element, **Then** the three constraints go away, and no other constraint changes.
3. **Given** two elements in the sketches of two different layers, **When** the user adds a Parallel constraint between them, **Then** the operation fails, because a constraint binds only one sketch.
4. **Given** a constraint, **When** the layers or the elements change their sequence, **Then** the constraint still binds the same elements.

---

### User Story 3 - Projected geometry (Priority: P1)

The user projects geometry (points, lines, circles, arcs and polygons) of the sketch of layer A into the sketch of layer B. In sketch B, the projected geometry shows as a reference. The user cannot edit it, but can bind constraints to it. If the source geometry in sketch A changes, the projection in sketch B changes with it.

**Why this priority**: Layers must align to each other (for example, an engraving layer on a cut outline). Without projection, the user must copy geometry, and copies do not follow changes.

**Independent Test**: Project the left edge of the outline layer into the holes layer. Add a Distance constraint between Hole A and the projected edge. Move the left edge in the outline layer. Make sure that the projected edge in the holes layer is at the new position, and that the Distance constraint still binds it.

**Acceptance Scenarios**:

1. **Given** a line in sketch A, **When** the user projects it into sketch B, **Then** sketch B shows a projected line at the same position, and sketch A does not change.
2. **Given** a projected line in sketch B, **When** the user tries to move or delete one of its points in sketch B, **Then** the operation fails.
3. **Given** a projected line in sketch B, **When** the user adds a constraint between it and an element of sketch B, **Then** the sketch accepts the constraint, and the projected line counts as fixed.
4. **Given** a projected line, **When** its source line in sketch A moves, **Then** the projected line moves to the same position.
5. **Given** a projected line, **When** its source line in sketch A is deleted, **Then** the projected line keeps its last position and shows as lost. Its constraints stay.
6. **Given** sketch B projects from sketch A, **When** the user tries to project from sketch B into sketch A, **Then** the operation fails, because the projections would make a cycle.
7. **Given** a projected line, **When** the user removes the projection, **Then** the projected line and its constraints go away, and sketch A does not change.
8. **Given** a projected circle, **When** the radius or the centre of its source circle changes, **Then** the projected circle gets the same radius and centre.

---

### User Story 8 - Project geometry with the Project tool (Priority: P1)

The user works in the active sketch (the target). The user starts the Project tool in the Insert category of the Sketch tab and chooses a different sketch of the same page (the source). The source shows a preview of all its geometry in a colour with high contrast. The target stays as it is. The user selects the candidates to project and clicks Project or pushes Enter. The preview goes away, and only the projected geometry stays in the target, in the projected colour.

**Why this priority**: Without a command, the user cannot make a projection (US3). Only projected geometry can be used for snapping and constraints across layers (FR-066), so this tool is the only way to align one layer to another.

**Independent Test**: Make the Holes layer active. Start the Project tool, choose the Outline layer, click the Left edge and the Corner fillet, and push Enter. Make sure that the Holes sketch now holds a projected line and a projected arc at the same positions, and that the Outline sketch does not change.

**Acceptance Scenarios**:

1. **Given** an active sketch on a layer that is not locked, **When** the user clicks Project in the ribbon, **Then** the tool starts, and the properties panel shows the Choose Sketch button.
2. **Given** the active Project tool, **When** the user clicks Choose Sketch and then a layer in the layers panel, **Then** that layer becomes the source, and the canvas shows all source geometry as unselected candidates. The target shows as before.
3. **Given** the active Project tool, **When** the user points to the target layer or to a layer that would make a cycle in the layers panel, **Then** the layer shows dimmed with the reason as a tooltip, and a click does not choose it.
4. **Given** a source with candidates, **When** the user clicks a candidate curve, **Then** the element becomes a selected candidate. Its points are part of it. A second click clears it. A click near a point selects only that point.
5. **Given** selected candidates, **When** the user clicks Project or pushes Enter, **Then** the target holds one projection for each selected candidate, the preview goes away, and the tool stops.
6. **Given** geometry that is already projected into the target, **When** the source preview shows, **Then** this geometry shows in the projected colour and cannot be selected.
7. **Given** the active Project tool, **When** the user pushes Escape or clicks Cancel, **Then** the tool stops, and the project does not change.
8. **Given** an active sketch on a locked layer, **When** the user looks at the ribbon, **Then** Project and all other tools that change the active sketch are disabled, with the tooltip that the active layer is locked.

---

### User Story 4 - Copy sketch geometry to a different page (Priority: P2)

Projection works only on one page. To use geometry on a different page, the user copies it. There are two methods:

1. The user selects sketch geometry, right-clicks it and selects Copy Sketch Geometry. On the target page, the user right-clicks the page and selects Paste Sketch Geometry Here.
2. On the target page, the user starts the tool Insert from Other Page and Sketch (Sketch tab, Insert category). The properties panel shows the tool. The user clicks Choose Page and Sketch, goes to a page and clicks a sketch in the layer graph. The tool stays open. The name of the sketch shows next to the button, and the button label changes to Take This Sketch. A click on it goes back to the target sketch and inserts the geometry.

In both methods, the copy is independent of its source. It keeps the position and the size that it had in the source sketch. If it is outside the target page, it stays there, and the user moves it with the Modify tools.

**Why this priority**: Pages often share geometry (for example, a part outline and its engraving). Projection does not go across pages, so the user needs a copy.

**Independent Test**: On the Mounting plate page, select the four edges and the fillet, and copy them. On the Logo page, select the Mark layer and paste. Make sure that the Mark sketch now holds five new elements at the same coordinates as the source, with their shared corners and the constraints between them. Then do the same with the Insert tool and the full Outline sketch.

**Acceptance Scenarios**:

1. **Given** selected geometry, **When** the user right-clicks it and selects Copy Sketch Geometry, **Then** the application keeps a copy of it, and the project does not change.
2. **Given** a copy, **When** the user right-clicks a page and selects Paste Sketch Geometry Here, **Then** the active sketch of this page gets the geometry at its source coordinates, and the pasted geometry becomes the selection.
3. **Given** copied geometry with constraints, **When** the user pastes it, **Then** each constraint that binds only copied geometry comes along. Each other constraint stays behind.
4. **Given** pasted geometry, **When** the source geometry changes, **Then** the pasted geometry does not change.
5. **Given** the Insert tool is active and the user chose a sketch on a different page, **When** the user clicks Take This Sketch, **Then** the application shows the target page and the target sketch again, and the target sketch gets all geometry of the chosen sketch at its source coordinates.
6. **Given** the Insert tool is active, **When** the user goes to a different page, **Then** the tool stays active, and the properties panel still shows it.
7. **Given** the Insert tool is active, **When** the user pushes Esc, **Then** the tool stops, the application shows the target page and the target sketch again, and the project does not change.
8. **Given** the Insert tool is active, **When** the user chooses the target sketch itself, **Then** the button stays Choose Page and Sketch, and the tool tells the user to choose a different sketch.

---

### User Story 5 - Delete a page (Priority: P2)

The user can add pages, but cannot delete them. The user right-clicks a page tab in the page strip and selects Delete This Page. Or the user selects Project > Delete Current Page. A warning window opens. The user clicks Delete or Cancel.

**Why this priority**: Without delete, a wrong or old page stays in the project for ever, and it goes into each saved file.

**Independent Test**: Add a page. Right-click its page tab, select Delete This Page, and click Delete. Make sure that the page is gone. Then select Project > Delete Current Page and click Cancel. Make sure that no page is gone.

**Acceptance Scenarios**:

1. **Given** a project with two or more pages, **When** the user right-clicks a page tab, **Then** a context menu shows Delete This Page.
2. **Given** the user selected Delete This Page or Delete Current Page, **When** the warning window opens, **Then** it gives the page name, tells the user that the page and all its layers and sketches go away, and shows the buttons Cancel and Delete.
3. **Given** the warning window is open, **When** the user clicks Delete, **Then** the page goes away, and the next page becomes the current page. If no next page exists, the previous page becomes the current page.
4. **Given** the warning window is open, **When** the user clicks Cancel or pushes Esc, **Then** the window closes, and the project does not change.
5. **Given** a project with only one page, **When** the user opens the page tab context menu or the Project menu, **Then** Delete This Page and Delete Current Page are disabled.
6. **Given** the user deleted a page, **When** the user looks at the project tab, **Then** the project shows as changed (not saved).

---

### User Story 6 - Save, open and close a project (Priority: P1)

The user saves a project to a file, closes it, and opens the file again. The pages, layers, sketches, constraints and projections are the same as before.

**Why this priority**: Without a file, all work is lost when the application stops.

**Independent Test**: Save the sample project. Close it. Open the file. Make sure that the opened project is equal to the saved project.

**Acceptance Scenarios**:

1. **Given** a project with no file, **When** the user selects Save, **Then** the application asks for a file name and location, and writes the file.
2. **Given** a project with a file, **When** the user selects Save, **Then** the application writes the file at the same location with no question.
3. **Given** a saved file, **When** the user selects Open and selects the file, **Then** the project opens in a new tab, and it is equal to the saved project.
4. **Given** a project with changes that are not saved, **When** the user closes the project or quits the application, **Then** the application asks to save, to discard or to cancel.
5. **Given** a damaged file or a file that is not a SketchCraft project, **When** the user opens it, **Then** the application shows the reason, and no open project changes.
6. **Given** the file is already open in a tab, **When** the user opens it again, **Then** the application shows the open tab and does not open a second copy.

---

### User Story 7 - Older and newer file versions (Priority: P2)

The application opens files of all older format versions. It migrates them to the current format version. The next save writes the current format version. The application refuses a file of a newer format version.

**Why this priority**: Users must not lose old projects when they update the application. A newer file opened in an older application could lose data, so the application must refuse it.

**Independent Test**: Open a sample file of each older format version that the test set contains. Make sure that each opens, and that a save writes the current version. Then change the version of a file to the current version + 1 and open it. Make sure that the application refuses it with a clear message.

**Acceptance Scenarios**:

1. **Given** a file of an older format version, **When** the user opens it, **Then** the project opens, and the application tells the user that the next save writes the current format version.
2. **Given** a migrated project, **When** the user saves it for the first time, **Then** the application warns that older SketchCraft versions cannot open the file after the save. **When** the user accepts, **Then** the file holds the current format version. **When** the user cancels, **Then** the file does not change.
3. **Given** a file of a newer format version, **When** the user opens it, **Then** the application refuses it. The message gives the file version, the highest version that this application can open, and tells the user to update SketchCraft.
4. **Given** a file of the current format version, **When** the user opens it, **Then** no migration occurs.

---

### Edge Cases

- If a layer is deleted, its sketch, the projections from its sketch into other sketches and all constraints that bind them go away. Projected geometry in other sketches that came from this layer shows as lost.
- If a layer is hidden or locked, its sketch stays. Its geometry still updates the projections in other sketches.
- If two constraints conflict (for example, Horizontal and Vertical on the same line), the sketch accepts both. The solver specification detects conflicts.
- If a value is not a finite number, the operation fails.
- If a line has two equal end points, the sketch accepts it. Drawing tools and the solver decide what to do with it.
- If the save fails (for example, the disk is full), the old file stays as it was, and the project stays marked as not saved.
- If the user opens a file of an older format version and saves it, older SketchCraft versions that only know that older format cannot open the file again.
- If the user pastes into a locked layer, the paste fails, and the project does not change.
- If the copied geometry contains projected geometry, the projected geometry does not come along. Constraints that bind it stay behind.
- If the user pastes the same copy two times, the active sketch gets two independent copies with different identities.
- While the Insert tool or the Project tool is active, the user cannot delete or change a layer, a layer group or a page (FR-070). The source and the target thus stay valid until the tool stops.
- A copy in the clipboard stays usable after its source page is deleted.
- If the user chooses a different tool while the Project tool is active, the Project tool stops with no change, and the new tool starts (FR-071).
- If the user closes the project or quits while a tool is active, the tool stops with no change first. Then the normal close or quit steps follow.
- If the source layer is hidden or locked, its preview still shows, and its geometry can still be projected.
- If a selected point candidate belongs to a selected element candidate, the application makes only the element projection. The point is part of it.
- If a migration step fails, the file does not open. The application shows the format version and the reason. The file on the disk does not change.

## Requirements *(mandatory)*

### Functional Requirements

**Structure**

- **FR-001**: A project MUST hold one or more pages.
- **FR-002**: Each page MUST hold one layer graph. The layer graph holds the layers of the page in a tree (layers and layer groups, in sequence). The projections between the sketches of the page are its directed links. (User decision.)
- **FR-003**: Each page MUST have one active sketch: the sketch of the layer that the user selected last in the layers panel. A new page starts with the sketch of its first layer.
- **FR-004**: Each layer MUST hold exactly one sketch.
- **FR-005**: Each page, layer, point, element, constraint and projection MUST have an identity that does not change for its full life, also through save and open. Delete, reorder and layer changes MUST NOT change the identity of other parts.

**Sketch**

- **FR-006**: A sketch MUST support these elements: point, line, circle, arc and regular polygon. A regular polygon is one element (centre, radius, number of sides, rotation), as today.
- **FR-007**: A line MUST refer to its two end points. An arc MUST refer to its centre point and its two end points. A circle and a regular polygon MUST refer to their centre point. Two or more elements of one sketch MAY refer to the same point.
- **FR-008**: Each element MUST keep its name, its style, its construction state, its visible state and its locked state, as today.
- **FR-009**: A point that only exists as part of other elements MUST go away when no element and no constraint refers to it.
- **FR-010**: All lengths MUST be stored in millimetres, y up, with no rounding. All angles MUST be stored in degrees.

**Constraints**

- **FR-011**: A constraint MUST refer only to points and elements of its own sketch, which includes the projected geometry in this sketch.
- **FR-012**: A constraint with a value (Distance, Radius, Angle) MUST hold this value in the units of FR-010.
- **FR-013**: Each constraint kind MUST accept only these references:

  | Constraint | References |
  |---|---|
  | Fixed | 1 point or 1 element |
  | Coincident | 2 points, or 1 point and 1 line, circle or arc |
  | Horizontal, Vertical | 1 line, or 2 points |
  | Parallel, Perpendicular, Angle | 2 lines |
  | Tangent | 1 line and 1 circle or arc, or 2 circles or arcs |
  | Equal | 2 lines (length), or 2 circles or arcs (radius) |
  | Symmetric | 2 points and 1 line (the axis) |
  | Distance | 2 points, or 1 point and 1 line |
  | Radius | 1 circle or arc |

- **FR-014**: The sketch MUST reject these changes: a reference to a point or an element that is not in the sketch, references that do not agree with FR-013, a radius of 0 mm or less, a Distance value less than 0 mm, a polygon with less than 3 sides, and a value that is not a finite number.
- **FR-015**: A rejected change MUST leave the project the same as before, and MUST give the reason.
- **FR-016**: If an element is deleted, all constraints that refer to it, or to a point that goes away with it, MUST go away too.
- **FR-017**: The user MUST be able to ask for all elements and all constraints that refer to a given point or element.

**Projected geometry**

- **FR-018**: The user MUST be able to project points, lines, circles, arcs and regular polygons of one sketch into a different sketch of the same page. A projection MUST NOT go across pages. (User decision.)
- **FR-019**: A projection MUST remember its source sketch and its source point or element, and MUST hold a copy of the last source geometry: all its points and values (radius, sides, rotation).
- **FR-020**: Projected geometry MUST NOT be edited, moved or deleted on its own in the target sketch. Only removal of the full projection removes it.
- **FR-021**: Projected geometry MUST count as fixed for the constraints of the target sketch.
- **FR-022**: When the source geometry changes, all projections of it MUST update before the next display of the project.
- **FR-023**: If the source geometry goes away, the projection MUST keep its last geometry and MUST show as lost. Its constraints MUST stay.
- **FR-024**: The application MUST refuse a projection that makes a cycle between sketches.
- **FR-025**: A sketch MUST NOT project from itself.

**Copy between sketches**

> Changed by specification 041.

- **FR-026**: When geometry is selected, the canvas context menu MUST show Copy Sketch Geometry. `Cmd/Ctrl+C` MUST do the same.
- **FR-027**: A right-click on the page MUST show Paste Sketch Geometry Here. `Cmd/Ctrl+V` MUST do the same. If the clipboard holds no SketchCraft geometry, nothing happens. The paste goes into the active sketch of the current page.
- **FR-028**: A copy MUST hold the selected elements, the points that they refer to, and each constraint that binds only copied geometry. It MUST NOT hold projected geometry.
- **FR-029**: A paste and an insert MUST keep the source coordinates. Geometry outside the page MUST stay where it lands.
- **FR-030**: Each paste and each insert MUST give new identities. The result MUST NOT be linked to its source.
- **FR-031**: A copy MUST stay available until the next copy in the system clipboard. It MUST work between pages and between open projects.
- **FR-032**: The ribbon MUST get the tool with the label Insert from Sketch and the tooltip Insert from Other Page and Sketch (user decision), at one location: workspace Sketching, tab Sketch, new category Insert. The Sketch tab then has 5 categories (spec 002, FR-032). This changes spec 002 (FR-029, a new category rule) and its command catalogue contract.
- **FR-033**: The new category rule MUST be: *Insert* brings geometry from a different sketch into the active sketch, as a copy or as a linked projection.
- **FR-034**: While the Insert tool is active, the properties panel MUST show the tool: the button Choose Page and Sketch and the name of the chosen sketch. After a valid choice, the button label MUST change to Take This Sketch.
- **FR-035**: While the Insert tool waits for a choice, the user MUST be able to go to other pages, and a click on a layer in the layers panel MUST choose its sketch. The tool MUST stay active.
- **FR-036**: Take This Sketch MUST go back to the page and the sketch that were active when the tool started, insert a copy of all geometry of the chosen sketch (FR-028 to FR-030), and stop the tool. The inserted geometry becomes the selection.
- **FR-037**: The application MUST refuse a paste or an insert into a locked layer, and MUST give the reason.

**Delete a page**

- **FR-038**: A right-click on a page tab in the page strip MUST open a context menu with Delete This Page. It deletes the page of this tab.
- **FR-039**: The Project menu MUST get Delete Current Page in its own section, between two separators. It deletes the current page. It has no shortcut. This changes spec 003 (FR-004) and its menu contract.
- **FR-040**: Both commands MUST open a modal warning window with the page name and the buttons Cancel and Delete. Esc MUST do the same as Cancel. Only Delete deletes the page.
- **FR-041**: Both commands MUST be disabled when the project has only one page. A project MUST always have one or more pages.
- **FR-042**: A delete MUST remove the page with its layer graph, layers and sketches, and MUST mark the project as changed.

**Project file**

- **FR-043**: The Project menu MUST enable Open (`Cmd/Ctrl+O`) and MUST add Save (`Cmd/Ctrl+S`) and Save As (`Cmd/Ctrl+Shift+S`). This changes spec 003 (FR-004, FR-007) and its menu contract.
- **FR-044**: The project file MUST hold the full project: pages, layer graphs, layers, sketches, points, elements, styles, constraints, projections and the display unit.
- **FR-045**: Save then open MUST give a project that is equal to the saved project.
- **FR-046**: A save MUST NOT damage the old file if the save fails.
- **FR-047**: The application MUST mark a project with changes that are not saved. Close Project and Quit MUST ask to save, to discard or to cancel when a project has such changes. This changes spec 003 (Assumptions).
- **FR-048**: The application MUST treat each file as hostile input. A damaged or wrong file MUST NOT stop the application and MUST NOT change an open project.

**Format version and migration**

- **FR-049**: The project file MUST hold one format version number. The format version is independent of the application version.
- **FR-050**: The application MUST know its current format version and MUST hold one migration step for each change from one format version to the next.
- **FR-051**: When the application opens a file of an older format version, it MUST apply all migration steps in sequence, from the file version to the current format version.
- **FR-052**: A save MUST always write the current format version.
- **FR-053**: The application MUST refuse a file with a format version that is higher than its current format version. The message MUST give both version numbers.
- **FR-054**: Before the first save over a file of an older format version, the application MUST warn that older SketchCraft versions cannot open the file after the save. The user accepts or cancels. The application MUST NOT keep a copy of the old file. (User decision.)
- **FR-055**: Each migration step MUST have a test with a sample file of its older format version. The sample files MUST stay in the repository for all later versions.
- **FR-056**: The first format version of this feature is version 1. The click-dummy had no file, so no older version exists yet.

**Current user interface**

- **FR-057**: The sample projects MUST use the new model: one sketch for each layer, the mounting plate outline closed with shared corner points, and each sample constraint bound to the correct elements.
- **FR-058**: The canvas, the layers panel and the properties panel MUST show the same content as before. The properties panel MUST also name the other elements that each constraint binds. Projected geometry MUST show in its own colour.
- **FR-059**: The page extent MUST give the same result as before. Picking follows FR-064.

**Project tool**

- **FR-060**: The ribbon MUST get the tool with the label Project and the tooltip Project Geometry from Other Sketch (user decision), at one location: workspace Sketching, tab Sketch, category Insert, after Insert from Sketch. This changes the spec 002 command catalogue contract.
- **FR-061**: While the Project tool is active, the properties panel MUST show the tool: the button Choose Sketch, the name of the chosen source, the number of selected candidates, the buttons Select All, Clear, Project and Cancel. Project MUST be disabled while no candidate is selected.
- **FR-062**: Only the layers of the current page MUST be choosable as the source. The target layer and each layer that would make a cycle (FR-024) MUST show dimmed in the layers panel, with the reason as a tooltip.
- **FR-063**: While a source is chosen, the canvas MUST show:
  - the target sketch as it is;
  - each unselected candidate in the colour `candidate`, thin, at 60 % opacity;
  - each selected candidate in the colour `candidate`, full opacity, thicker, with a soft glow;
  - each candidate that is already projected into the target in the projected colour, not selectable;
  - all other layers as outside the tool (FR-065).
  The preview MUST replace the normal drawing of the source layer, also when the source layer is hidden or locked. The candidate looks MUST differ from the target geometry, the selection, the constraint, the construction, the projected and the lost looks.
- **FR-064**: A click MUST select only geometry of the active sketch, with its projected geometry. While the Project tool has a source, a click MUST select only candidates: a click on a curve selects or clears the element (its points are part of it); a click near a point selects or clears only that point. No modifier key is needed. A click on an element in the layers panel MUST make its layer active and select the element, except while a layer tool is active (FR-070).
- **FR-065**: Layers that are not active MUST show dimmed (50 % opacity) and are visual reference only. Their geometry MUST NOT react to a click. When the pointer is on their geometry, a tooltip MUST give the layer name, and the layers panel MUST underline that layer, or its group when the group is collapsed.
- **FR-066**: Snapping and the constraint tools MUST use only the geometry of the active sketch and its projected geometry. Geometry of other layers MUST NOT be a snap target or a constraint reference.
- **FR-067**: Projected geometry MUST be selectable in its target sketch as a reference. The properties panel MUST show it read-only, with the source or the lost source in the [information area](../042-pin-constraint/contracts/properties-panel.md). The layers panel MUST underline the source layer, or its group when the group is collapsed. Delete MUST remove the full projection after a confirmation (FR-020).
- **FR-068**: Project and Enter MUST make one projection for each selected candidate, in one change, then stop the tool. Escape and Cancel MUST stop the tool with no change.
- **FR-069**: When the active layer is locked (or a locked group holds it), all ribbon tools and commands that change the active sketch MUST be disabled, with the tooltip "The active layer is locked." This includes all tools and commands of the Sketch tab (Draw, Modify, Constrain, Align and Insert) and Paste Sketch Geometry Here.
- **FR-070**: While a tool that depends on the layer tree is active (Insert from Sketch, Project), the application MUST disable all commands that delete or change a layer, a layer group or a page: delete, lock and unlock, rename, move in the tree, add or delete a page, and Delete This Page. A click in the layers panel MUST NOT change the active layer or the selection. The disabled commands MUST show the tooltip "Stop the active tool first." Visibility toggles stay enabled, because they do not change the result of the tool. While the Project tool is active, the page tabs of other pages MUST be disabled too, because a projection stays on one page (FR-018). The user MUST stop the tool (finish or cancel) before these commands work again.
- **FR-071**: A click on a different tool while a tool is active MUST stop the active tool with no change and start the new tool.

### Key Entities

- **Project**: The full document. It holds pages and the display unit. It is the content of one project file.
- **Page**: One sheet with its size. It holds one layer graph.
- **Layer graph**: The layers of one page in a tree, and the projection links between their sketches.
- **Layer**: A named part of a page with visible and locked states. It holds exactly one sketch.
- **Sketch**: Points, elements, constraints and projected geometry of one layer.
- **Point**: A position in millimetres. Elements and constraints of the same sketch refer to it.
- **Element**: A drawn part of a sketch: point, line, circle, arc or regular polygon. It has a name, a style and states (construction, visible, locked).
- **Constraint**: A rule between points and elements of one sketch, with an optional value.
- **Projection**: Read-only geometry in a target sketch that copies a point or an element of a source sketch, and follows it.
- **Candidate**: A point or an element of the source sketch that the Project tool shows and that the user can select for projection.
- **Sketch geometry copy**: Elements, points and constraints that the user copied. It holds no link to its source.
- **Format version**: A number in the project file that tells which migration steps the file needs.
- **Migration step**: A change of a file from one format version to the next version.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Both sample pages show the same geometry before and after this feature, at the same zoom. Only the layers that are not active show dimmed (FR-065).
- **SC-002**: After any sequence of 1 000 random add, delete, move and project operations, 100% of the constraints and projections refer to points and elements that are in the project, or show as lost.
- **SC-003**: 100% of the rejected operations leave the project equal to its state before the operation.
- **SC-004**: Save then open gives an equal project for 100% of the test projects, the samples included.
- **SC-005**: A project with 10 000 elements saves and opens in less than 1 second.
- **SC-006**: 100% of the sample files of older format versions open, and save as the current format version.
- **SC-007**: 100% of the files with a newer format version are refused, and no open project changes.
- **SC-008**: A copy from one page to a different page takes a maximum of 5 clicks with the context menu and a maximum of 5 clicks with the Insert tool. The click on the page tab counts (user decision).
- **SC-009**: The user deletes a page with a maximum of 3 clicks.
- **SC-010**: When a source line moves, its projections show the new position in the same frame.
- **SC-011**: The user projects one line from a different layer with a maximum of 4 clicks and 1 key: Project, Choose Sketch, the layer, the line, then Enter.
- **SC-012**: 100% of the clicks on geometry of a layer that is not active select nothing (FR-064, FR-065).

## Assumptions

- The constraint solver is a later specification. In this feature, a constraint does not move geometry. A move of a point does not obey or check the constraints.
- Undo and redo come with the command engine (layer L4) in a later specification.
- New drawing tools and snapping to geometry are later specifications. They follow FR-066. Today the canvas snaps only to the grid.
- Open Recent keeps "No recent projects" (spec 003, FR-005). A later specification fills the recent list.
- Box selection of candidates is not in this version.
- "Break link" (projected geometry becomes normal geometry) is not in this version.
- The copy goes to the system clipboard as text (plan decision 6). Copy and paste thus also work between two SketchCraft windows. Text that is not SketchCraft geometry does not paste.
- Spec 002 (FR-027) puts copy and paste also into the application menu. The menu bar has no Edit menu yet. A later specification adds the Edit menu. In this feature, copy and paste use the context menu and the shortcuts.
- The Modify tools (move, scale, rotate) stay "Coming later" in this feature (user decision). Until they work, the user cannot move pasted geometry that lands outside the page.
- Undo does not exist yet, so a page delete cannot be undone. The warning window tells the user this.
- Ellipses, splines, text and images are not in this version.
- The file is one file on the local disk. No cloud storage, no shared editing.
- Over-constraint and conflict detection belong to the solver specification.
