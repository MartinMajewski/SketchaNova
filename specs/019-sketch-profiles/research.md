# Research: Sketch profiles

The measurements come from temporary crates outside the repository on 2026-12-22 (Apple Mac, optimised build).

## R1. Storage: a profile is an element type

- **Decision**: `Shape::Profile { elements: Vec<Id>, fill: Option<Rgba> }` in the list `Sketch.elements`. `Style.fill` goes away.
- **Rationale**: FR-012 needs an identity, a name, visibility, a lock and a drawing position. `Element` has all five. The selection, the row grip, the reorder, the name field and the copy also use elements. A line cannot have a fill any more, because the type has no place for it (FR-015).
- **Alternatives**:
  - A second list `Sketch.profiles`. Rejected: it needs a second drawing order across two lists, a new selection type and a second set of name, visibility and lock code.
  - A profile that contains its elements. Rejected by the specification (FR-013, FR-014).
- **Cost**: Each `match` on `Shape` needs one more case, and the compiler finds these places. It does not find code that uses all elements without a `match`. Two functions make the difference clear: `geometry()` gives elements without profiles, and `rows()` gives the direct rows of a layer. The plan names each user of the list ([data model](data-model.md#users-of-the-element-list)).
- **Checks**: `add_element` and `set_shape` check the references of a profile, because `points()` is empty for it.

## R2. Loops are calculated

- **Decision**: The file stores only the element ids. `Sketch::loops` follows the common end points.
- **Rationale**: FR-021 permits a maximum of two elements at each end point, so the sequence is always clear. A stored sequence or a stored closed state can disagree with the geometry.
- **Area test**: A loop has an area if its even-odd interior is not empty. The test looks at two scan lines between each two adjacent heights of the outline. It stops at the first interior part.
- **Measured**: A bow tie, an arc with its chord and a rectangle of 0.0008 mm height have an area. Two equal arcs, two equal lines and a folded line have none. An outline with 9 600 points takes 0.1 ms.

## R3. The arc rule

- **Decision**: The app reads the sweep angle `t` before the change. After the change, the centre is the middle of the two ends plus the left normal of `e' − s'`, multiplied by `cot(t / 2) / 2`. The two ends then have the same distance from the centre.
- **Rationale**: The sweep angle stays, and no other element must move. Thus a change never continues around the outline. The formula also corrects a small radius difference from before.
- **Measured**: A ring of 20 arcs with sweeps from 5° to 355°, 100 000 random corner drags. The largest end error is 1.4 · 10⁻¹⁴ mm. The largest sweep error is 1.2 · 10⁻¹¹ degrees.
- **Input**: `move_points` gets a list of points with their new positions. If the list contains the centre of an arc, this arc follows the list and not the formula. The drag function makes this list for the two cases of specification 012 that stay:
  - A drag of the centre moves the centre and the two ends by the same distance.
  - A drag of an end with a free opposite end lists the fixed centre and the ends of the old rule.
- **Sequence**: All new positions come from one copy of the old state. Then each arc that uses a changed point gets the check of FR-011.
- **Refused cases**: equal ends, a full turn that is not only shifted, a locked user of a changed point, and a common centre that two arcs move to different positions.
- **Alternative**: Keep the centre and move the other end (specification 012). Rejected: the change continues to the next arc. The test showed an error of 4 mm.

## R4. The fill on the canvas

- **Decision**: `lyon_tessellation` with the even-odd rule. The app makes the triangles in screen coordinates in each frame.
- **Measured**: The areas of an L shape, a hole, an island in a hole and a bow tie agree with the expected values. 100 rings with 192 points each take 3 ms. A value that is not a number gives an error and no panic.
- **Rationale**: egui fills only convex shapes. The fill uses the same line segments as the arc on the canvas, so no gap shows between them. A cache is not necessary for SC-007. `// shortcut: triangles in each frame, add a cache when a page has more than 1 000 filled profiles.`
- **Alternatives**: `earcut` (rejected: the caller must find the holes, and it does not support crossed outlines). Our own code (rejected: a robust version is large).

## R5. One drawing sequence

- **Decision**: `Sketch::drawing()` gives the items back to front: an element, or the fill of a profile and then its elements. Each item has its effective visibility and lock.
- **Rationale**: The canvas, the picking, the page bounds and the export must agree (FR-031 to FR-034). Today each one has its own loop.
- **Rule**: An element keeps its place in the list when it goes into a profile. The place has no effect until the profile goes away. Thus Dissolve Profile gives the old drawing order again.

## R6. Join and constraints

- **Decision**: Join replaces the id of the second point with the id of the first point in all elements and constraints. Then it removes each Coincident constraint of the two points. Then it checks the full result. If one check fails, nothing changes:
  - each constraint that uses a changed element or the common point, with `check_refs` and for "element with its own end point"
  - each profile that uses a changed element (FR-021)
  - locks, and lines without a length
- **Equal ends**: A point joins the first point of its group only if it is 0.001 mm or less away from this point. Thus a series of small gaps cannot add up.
- **Same check for implicit joins**: Create Profile and Add to Profile use only FR-004 and never move an end as FR-005 does.
- **Rationale**: `check_refs` already refuses the same reference two times. The operation works on a copy, as `drag_control` and `insert` do.

## R7. Migration

- **Decision**: The step 1 → 2 changes the raw JSON and does not use current types, as the module requires. The clipboard uses the same function for one sketch.
- **Rationale**: A later change of the types must not change an old step.
- **Ids**: The step refuses a file with an id that is not less than `ids.next`. It takes new ids from there with checked additions. The clipboard has no id source, so it starts above its largest id. `insert` gives new ids in each case.
- **Arc ends**: A projection in a different layer can refer to an arc end. The step thus looks for users of the point on the full page before it moves the point.

## R8. Real actions in the ribbon

- **Decision**: The app gives the ribbon the reason why each action is disabled, before it draws the ribbon. The present lock of the Line tool uses the same path. A click on an action goes to the app as the active label.
- **Rationale**: Specification 002, FR-008, needs the disabled state with a reason. The ribbon, the search and the context menu then show the same state.

## R9. Settings

- **Decision**: `Settings { auto_profile: bool }`, saved by the app storage beside the interface size. The window uses the modal look of About.
- **Rationale**: The storage exists, and a missing or damaged value gives the default.

## R10. Icons

- **Decision**: Separate uses Phosphor Regular `link-simple-horizontal-break`. Four new drawings on the 256-unit grid: profile (for Create Profile and the tree row), add, remove and dissolve. `join.svg` exists.
- **Rationale**: The profile operations have no clear Phosphor Regular icon. Check this again with the Phosphor list before the drawing starts (specification 017, FR-014). `link-break` is in use for Remove Constraints.

## R11. Automatic creation

- **Decision**: The app compares the loops at the changed elements before and after the edit. It makes one profile for each new loop without a branch. The line and the profiles are one change.
- **Rationale**: Only connected ends count here. A line that ends at an equal position without a snap does not close an outline. The manual command also accepts equal positions, because the user asks for it.

## R12. Independent review of the plan

A model of a different family (GPT) reviewed the plan on 2026-12-22 and reported 12 findings: 8 high, 3 medium and 1 low. This version includes all corrections. The review confirmed R1 with clear functions for geometry and rows.
