# Feature Specification: Natural and composed profiles

See [specification 044](../044-polygon-tool/spec.md) for the composed profile of the Polygon tool and its separate construction circle.

**Feature Branch**: `031-profile-kinds`

**Created**: 2026-12-27

**Status**: Implemented. The user approved the merge on 2026-12-28.

**Input**: User description (2026-12-27):

> I circle is a closed loop and therefor a profile by nature. However, it is shown as an geometrical element in the layer tree. As soon as the fill property is checked, a circle gets wrapped in a profile container. This seems to be doubled.
>
> We need to introduce profile categories:
> 1. A composed profile: consists of geometrical elements that cannot be profiles on their own, like lines, arcs, open splines, points, open polygons. The current profile glyph is shown and tells the user that at least two separate shapes closed the loop to create a profile.
> 2. A natural profile: consists of geometrical elements that are profiles by design, like circles, closed polygons, ellipses, slots, text, closed splines. They do not need additional closing elements. Their glyph should be the element's own symbol but colored in the profile identity color.
>
> Therefore, a sketch can have composed profiles made out of a list of elements, natural profiles made out of self-closing/looping elements, and open elements.

## Clarifications

### Session 2026-12-27

- Q: Can two circles be one composed profile, for example a ring? → A: Yes, as a loose composition, but the rule must be general. It must also apply to similar cases, for example two closed polygons, or an arc in a box whose ends are on the edges of the box.
- The user also named two other types of ring. Two circles at different positions in the drawing order are two independent natural profiles. The result of a Boolean operation, or of a Ring tool with its own control points, is a composed profile with locked rules. This concept does not exist yet.
- Q: Can a circle that is a hole in a composed profile have its own fill? → A: Yes. The two fills are independent.
- Q: Which colour has the symbol of a circle that is construction geometry? → A: The geometry colour. It is a natural profile again when Construction is off. A stored fill stays in the project.

## Terms

These terms go into the [glossary](../../docs/glossary.md):

| Term | Meaning |
|---|---|
| **Natural profile** | A sketch element that is closed by its shape, for example a circle or a polygon. It has its own fill. |
| **Composed profile** | A sketch element that connects two or more other elements to one area. It has its own fill. |
| **Open element** | A sketch element that has no area of its own, for example a line, an arc or a point. |

"Profile" is the name for both types.

## Present state

Only a separate profile element can have a fill (specification 019, FR-015). If the user switches on the fill of a circle, the app makes a profile with the circle as its only element. The layer tree then has two rows for one shape.

## User Scenarios & Testing

### User Story 1 - Fill a circle without a second row (Priority: P1)

The user selects a circle or a polygon and switches on its fill. The shape keeps its one row.

**Independent Test**: Draw a circle. Switch on its fill. The layer tree has one row for the circle, and the canvas shows the fill.

**Acceptance Scenarios**:

1. **Given** a circle, **When** the user switches on the fill, **Then** the circle has the fill, and the number of rows does not change.
2. **Given** a filled circle, **When** the user clicks inside its fill, **Then** the circle is the selection.
3. **Given** a filled circle, **When** the user switches off the fill, copies the circle, or uses Undo, **Then** the circle has the expected fill, and no other element appears.
4. **Given** one selected circle, **When** the user looks at Create Profile, **Then** the command is not available. The reason is: this shape is a profile already.

### User Story 2 - See the type of each element in the layer tree (Priority: P1)

The symbol shows the shape. Its colour shows if the element is a profile.

**Independent Test**: Make a sketch with a line, a circle and a composed profile. Compare the three symbols.

**Acceptance Scenarios**:

1. **Given** a circle or a polygon, **When** the layer tree shows it, **Then** it has the symbol of its shape in the profile colour, with or without a fill.
2. **Given** a composed profile, **Then** it has the present profile symbol in the profile colour, the number of its elements, and rows below it.
3. **Given** a line, an arc or a point, **Then** it has its symbol in the geometry colour.
4. **Given** a circle that is construction geometry, **Then** its symbol has the geometry colour, and the canvas shows no fill. **When** the user switches Construction off, **Then** the profile colour and the stored fill return.

### User Story 3 - Combine shapes to one area (Priority: P1)

The user selects two or more elements and starts Create Profile. The geometry decides which part is an area and which part is a hole. The rule is the same for each type of element.

**Independent Test**: Make a composed profile from two circles, from two polygons, and from a rectangle of lines with a circle. Give each one a fill. Each one has one hole.

**Acceptance Scenarios**:

1. **Given** a small circle inside a large circle, **When** the user makes a composed profile and fills it, **Then** the canvas shows a ring.
2. **Given** the same command with two polygons, or with an outline of lines and arcs and a polygon inside it, **Then** the inner shape is a hole.
3. **Given** a composed profile with a circle as a hole, **When** the user fills this circle, **Then** the circle has its own fill, and the composed profile keeps its hole.
4. **Given** two filled circles that are not in one composed profile, **When** they overlap, **Then** the front one covers the other one. The app makes no hole.
5. **Given** a ring from two circles, **When** the user removes one circle from the composed profile, **Then** the composed profile goes away. The other circle gets its fill if it has no fill of its own.

### User Story 4 - Open existing projects (Priority: P1)

The user opens a project from before this feature. The drawing has the same look, and the double rows are gone.

**Independent Test**: Open a project with a filled circle from the present version. One row shows the circle with its fill.

**Acceptance Scenarios**:

1. **Given** a profile with one circle or one polygon as its only element, **When** the app opens the file, **Then** the shape has the fill of the profile, and the profile is gone.
2. **Given** such a circle that is also a hole in a different profile, **Then** it keeps its place in that profile and gets the fill.
3. **Given** clipboard text from the earlier version, **When** the user pastes it, **Then** the same rules apply.

### Edge Cases

- **Name**: If the profile and its circle have different names, the name of the profile stays, because the user saw it on the outer row.
- **States**: The circle is visible only if the profile was visible. It is locked if the profile or the circle was locked. If only the line was hidden, the fill stays visible and the line stays invisible.
- **Filled construction circle in an old file**: The fill value stays in the project, but the canvas no longer shows it. This is the only permitted difference of the look.
- **Projected circle or polygon**: It has no fill of its own, as before. Its row does not change.
- **Composed profile that loses all but one line or arc**: It stays as an open profile, as before.
- **Delete of one circle of a ring**: The rule of story 3, scenario 5 applies.
- **Older version of the application**: It cannot open a new file and gives the reason.

## Requirements

### Functional Requirements

**Types**

- **FR-001**: The app MUST calculate the type of an element from its shape: natural profile, composed profile or open element. The user cannot set the type.
- **FR-002**: Circles and regular polygons MUST be natural profiles. Each later element that is closed by its shape, for example an ellipse, a slot, a closed spline or a text, MUST also be one.
- **FR-003**: A natural profile MUST own its fill. A fill MUST NOT make a different element.
- **FR-004**: Lines, arcs and points MUST have no fill, as before.
- **FR-005**: Construction geometry MUST NOT be a natural profile. Its fill value MUST stay in the project, and the canvas and the export MUST NOT show it.

**Composed profiles**

- **FR-006**: A new composed profile MUST have two or more elements. The elements can be lines, arcs and natural profiles in each combination. The other rules of specification 019 stay.
- **FR-007**: The app MUST calculate areas and holes only from the closed loops, with the even-odd rule. The type of the elements MUST have no effect on this rule.
- **FR-008**: The elements of a composed profile MUST stay independent. The user can move, edit and style each of them, and the area follows.
- **FR-009**: The fill of a composed profile and the fills of its elements MUST be independent. The canvas MUST draw the fill of the composed profile first.
- **FR-010**: If only one natural profile stays in a composed profile, the composed profile MUST go away in the same step. Its fill MUST go to this element if the element has no fill.
- **FR-011**: Create Profile MUST NOT be available for one natural profile, and the app MUST give the reason. The app MUST refuse a composed profile as an element of a composed profile, as before.

**User interface**

- **FR-012**: The layer tree MUST show a natural profile with the symbol of its shape in the profile colour. It MUST show a composed profile with the present profile symbol. An open element MUST have the geometry colour. The present rules for hidden, locked and active rows have priority.
- **FR-013**: The profile colour MUST be the present colour of the profile symbol. The colour of the drawing on the canvas and the symbols of the ribbon MUST NOT change.
- **FR-018** (added by the user on 2026-12-28): The row of each natural profile MUST have the lock control, as the row of a composed profile. Other elements MUST show it only if they are locked.
- **FR-014**: The properties panel of a natural profile MUST show its fill setting, also if the element is part of a composed profile. For construction geometry, it MUST explain why the fill does not show.
- **FR-015**: A click inside a visible fill MUST select the element that owns the fill. An element at the pointer has priority, as before.

**Files and export**

- **FR-016**: The project file and the clipboard MUST get a new version. The app MUST open all earlier versions with the rules of story 4.
- **FR-017**: The SVG export MUST write a natural profile as one shape with its line and its fill. The options of specification 019 for fills, construction geometry and hidden elements apply. If a natural profile is a part of a composed profile and has its own fill, the file MUST have both fills and each line one time.

### Changes to earlier specifications

- Specification 019, FR-012: a composed profile has two or more elements when the user makes it.
- Specification 019, FR-015: a natural profile now also has a fill.
- Specification 019, FR-029 and story 2, scenario 7: the fill of a circle makes no profile.
- Specification 019, FR-035: the new file version replaces the profiles with one natural element.
- Specification 014, FR-001 and specification 019, FR-030: the profile colour now also applies to natural profiles.
- Glossary: the new terms, and the rule "A profile is the only sketch element with rows below it" now names the composed profile.

## Success Criteria

- **SC-001**: No sketch has two rows for one circle or one polygon, in new and in opened projects.
- **SC-002**: The canvas and the SVG export of each test project have the same look before and after the change of the file. The exception is the filled construction circle.
- **SC-003**: The same steps make a ring from two circles, from two polygons, and from lines with a polygon.

## Out of scope

- **An arc in a box whose ends are on the edges of the box.** The ends of the arc are not end points of the edges. The app must first find these contacts and use only a part of an edge. This function also applies to lines that cross each other. It needs its own specification, "Areas from contacts and crossings". The user decided on 2026-12-27 that this feature comes after the draw tools. The model of this feature permits it: such an area is also a composed profile.
- **Boolean operations and a Ring tool.** Their results are composed profiles with locked rules. This concept needs its own specification.
- Ellipses, slots, splines, text and open polygons. FR-002 applies when they exist.

## Assumptions

- The layer tree keeps the drawing order. It does not sort the rows by type.
- A new circle has no fill, as before.
- The setting "Create a profile when an outline closes" applies only to lines and arcs, as before.

## Change from specification 037

[Specification 037](../037-constraint-list/spec.md) gives new composed profiles numbered names in each sketch.
