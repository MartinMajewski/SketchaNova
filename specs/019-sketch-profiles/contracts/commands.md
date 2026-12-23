# Contract: commands, panels and settings

For the layer tree, the [contract of specification 020](../../020-layer-tree-guides/contracts/layers-panel.md) replaces the conflicting rows.

## Ribbon: Sketching → Sketch → Modify, heading "Profile"

The [command catalogue](../../002-ribbon-structure/contracts/command-catalogue.md) and `catalogue.rs` change in the same commit.

| Command | Kind | Synonyms | Enabled if | Reason in the tooltip |
|---|---|---|---|---|
| Create Profile | Action | outline, region, area, closed path | 1 or more elements, no profile | "Select one edge of an outline, or all its edges." |
| Add to Profile | Action | append | 1 profile and 1 or more elements that are not in it | "Select one profile and the elements to add. Hold Command or Ctrl to select more." |
| Remove from Profile | Action | detach | 1 or more elements that are only in one common profile, or elements and their applicable profile | "Select elements of a profile." or "These elements are in more than one profile. Select the profile also." |
| Dissolve Profile | Action | ungroup, explode | 1 profile | "Select one profile." |
| Join | Action | merge, weld, connect | only lines or arcs, 2 or more | "Select two or more lines or arcs, and nothing else." |
| Separate | Action | disconnect, unweld | only lines or arcs, with a common end point | "Select only lines and arcs that are connected." |

All conditions use the full selection, not only its first element. A locked layer, profile or element has priority over these reasons. The context menu shows the commands of the table in the specification.

## Messages after the start

| Case | Text |
|---|---|
| The same elements are a profile already | "These elements are a profile already." |
| Branch (FR-021) | "More than two edges meet at one point. Select all edges of one outline." |
| Open result (FR-019) | "The profile is open. The canvas marks its open ends." |
| Constraint (FR-006) | "The constraint "…" does not permit this connection." |
| Locked (FR-008) | "The element "…" is locked." |

Messages use the notice text of the ribbon, as the other commands do. No window opens.

Create Profile from one edge follows only elements with the same construction state. A centre line at a corner is thus not a branch.

## Canvas

- **End point snap**: With Snap points on, an end point within 6 screen points gets a ring in the accent colour. The next click uses it. The app looks for it at the pointer position before the grid snap. An end point of projected geometry gives only its position.
- **Open ends**: For a selected open profile, each open end gets a ring in the warning colour with a gap in the ring. The shape shows the state without the colour.
- **Highlight**: A selected profile highlights the lines of all its elements.
- **Fill pick**: A locked profile does not react. First the element pick with its tolerance, then the front visible fill at the pointer.

## Properties panel for a profile

| Row | Content |
|---|---|
| Name | text field |
| State | "Closed" or "Open" |
| Elements | the number |
| Appearance: Fill, Stroke, Construction | Fill belongs to the profile. Stroke and Construction show and change the values of all elements (FR-044). |

Mixed state: the colour field has four quads with up to four different colours, in the sequence of the elements. Adjacent quads always differ. If there are more than four colours, the first four show. The width field shows "Mixed". The checkbox shows a dash. Tooltip: "The elements have different values. A change applies to all."

A locked profile, element or layer disables the fields. If the app refuses a typed coordinate, the old value returns and the notice line gives the reason.

For a circle or a polygon, the Fill row has the rules of FR-029. If the element shares its profile with other elements, or has two profiles, the row has no control. It shows the name of the front profile. A line, an arc and a point have no Fill row.

## Layers panel

- A profile row looks like a geometry row with the disclosure pill of a layer row. It also has the lock control.
- An open profile shows "Open" in front of the pill.
- The rows of its elements are one level below it. Their grip is disabled: "The profile gives the drawing order."
- An element that two profiles share has one row in each of them. Each row has its own identity in the panel.
- The app closes the profile rows at the start, as the layer rows.

## Settings window

- The entry Settings in the SketchaNova menu, `Cmd/Ctrl+,`. The menu contract of specification 003 changes in the same commit.
- Modal, with the look of About. Esc, a click outside and the Close button close it.
- One heading "Drawing" with one checkbox "Create a profile when an outline closes".
- Text below it: "If a new line or Join closes an outline, SketchaNova creates a profile without a fill. Existing outlines do not change."
