# Data Model: Sketch profiles

This document changes the data model of [specification 004](../004-datamodel-and-file-operations/data-model.md). All lengths are millimetres. "Tolerance" is 0.001 mm.

## Types

### `Shape` (L1, changed)

| Variant | Fields | Rule |
|---|---|---|
| `Profile` (new) | `elements: Vec<Id>`, `fill: Option<Rgba>` | 1 or more elements, no id two times. Only lines, arcs, circles and polygons of the same sketch without a projection link. A maximum of two of them at each end point. |

`Shape::points()` gives no points for a profile. `Sketch::resolve` gives `None`, because a profile has no geometry of its own.

### `Style` (L1, changed)

`fill` goes away. The other fields stay.

### `Element` (L1, no new field)

For a profile, `name`, `visible` and `locked` are the state of the profile. `link` is always `None`. The line style has no effect.

### Calculated types (L1, not in the file)

| Type | Content |
|---|---|
| `Edge` | element id, `reversed: bool` (the loop goes from the end to the start) |
| `Loops` | `closed: Vec<Vec<Edge>>`, `open: Vec<Vec<Edge>>`. The loop with the largest bounds is first. |
| `Drawn` | `Fill(profile)` or `Element(element)`, with `visible` and `locked` |

A profile is closed if `open` is empty and each loop has an area (R2).

### `Settings` (L5)

`auto_profile: bool`, default `false`. A damaged or missing value gives the default.

## Operations

All operations return `Result<_, SketchError>`. They check all input first. If a check fails, nothing changes.

| Operation | Effect | Refused if |
|---|---|---|
| `join(&[Id])` | FR-004, then FR-005 for exactly two elements | nothing to join; locked or projected; a constraint does not permit it (R6); two lines would be identical |
| `separate(&[Id])` | New end points for the selected elements (FR-007). It needs the id source. The old id stays with the elements that are not selected, or with the back element. | no common end point; locked or projected |
| `move_points(&[(Id, Point)])` | Moves points and applies the arc rule (R3). Drags, Join and the properties panel use it. | an affected element is locked; an arc fails FR-011 |
| `create_profile(ids, &[Id])` | Joins equal ends and adds the profile directly in front of its front element | wrong type; branch (FR-021); locked; a join is not possible (R6) |
| `add_to_profile(profile, &[Id])` | Joins equal ends and adds the elements | as above; an element is in the profile already |
| `remove_from_profile(profile, &[Id])` | Removes the ids. An empty profile goes away. | an element is not in the profile |
| `delete_element(profile)` | This is Dissolve Profile. The elements stay. | locked |
| `delete_element(element)` | As before. The id also goes away from its profiles. | as before |
| `loops(profile)` | Calculates `Loops` | — |
| `rings(profile, segments)` | The closed loops as point lists, for the fill and the fill pick | — |
| `drawing()` | The drawing sequence (R5) | — |

`extract` with a profile id also takes its elements. `extract` with only elements does not take the profile. `insert` first gives all new ids and then adds the elements in their original sequence. Thus the copy has the same drawing order. It copies a shared element one time. `reorder_element` counts only the rows of the layer: elements in no profile, and profiles.

## Users of the element list

| User | List |
|---|---|
| Canvas, pick, page bounds, SVG with its progress and its check for an empty export | `drawing()` |
| Layers panel, layer count, `reorder_element` | `rows()` |
| Project tool: candidates, Select All, nearest candidate | `geometry()` |
| Constraints and projection sources | refuse a profile |
| Control points | the elements of each selected profile and the selected elements, each point one time, in drawing order |
| Insert from Sketch, `extract`, `insert`, validation, ids | all elements |

## Effective state

| Question | Rule |
|---|---|
| Is the fill visible? | layer visible, profile visible, profile closed, fill set |
| Is an element visible? | layer visible, element visible, and: in no profile, or one or more of its profiles are visible |
| Is an element locked? | layer or group locked, element locked, or one of its profiles locked |
| Where is a shared element drawn? | with its front visible profile |

## State of a profile

```text
Create Profile ──► closed ◄──── Add to Profile, Join ──── open
                     │                                     ▲
                     └── Remove, Separate, delete ─────────┘
closed or open ── Dissolve Profile, or the last element goes away ──► removed
```

The fill value stays in the two states.
