# Implementation Plan: Arc tool and tool modes

**Branch**: `040-arc-tool` | **Date**: 2026-12-29 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan and the two icons on 2026-12-29, and asked for the identity colours of the draw tools (decision 17).

## Summary

`Geometry` gets one function that adds an arc as one change, and one function that calculates the arc through three points. The common draw tool gets the kind Arc with two modes and a third click. The catalogue can give a command tool modes, and the ribbon shows them in a mode menu. The project file does not change.

## Constitution Check

| Principle | Result |
|---|---|
| I. Precision | Pass. The clicked ends are stored without a change. The centre is a result only in the mode Three Points. |
| II. Spec before code | Pass. The user approved the specification on 2026-12-29. |
| III. Layers | Pass. The geometry is in `sketch` (L1). Input, ribbon and preview are in `ui-egui` (L5). |
| IV. Never crash | Pass. `add_arc` works on a copy and gives a `Result`. |
| V. Tested logic, lean code | Pass. The mode menu is data in the catalogue. Only Arc uses it now. |
| VI. Clean-room | Pass. The two icons are original drawings. There is no new dependency. |

## Design decisions

### Geometry (`crates/sketch/src/model.rs`)

1. **New arc**: `Geometry::add_arc(ids, center, start, end)` gets three `LineEnd` values. It stores the arc counter-clockwise from `start` to `end`, as the present model does. The centre is always an own point. A shared centre gives the position and a Coincident constraint, as in `add_circle`. A shared start or end uses the point again, as in `add_line`.
2. **Refusals**: equal positions (`SAME_MM`), an end that is not on the circle (`check_arc`), missing points and a full id range. The sketch and the ids then stay the same.
3. **Three points**: `arc_through(start, end, third)` gives the centre and the direction, or nothing if the third point is at most `SAME_MM` from the line through start and end. It calculates the centre from the middle of the chord, so that both ends have the same distance to it. If the arc is clockwise, the tool exchanges start and end.

### Tool (`crates/ui-egui/src/draw_tool.rs`)

4. **Kind**: `DrawKind::Arc(ArcMode)`. The ribbon gives the kind from the label and the current mode. The app already starts the tool again if the kind changes. A change of the mode thus removes the points without additional code.
5. **Third click**: the tool keeps a second position and refreshes its point as the first one. The third click completes the arc. Line, Rectangle and Circle do not change.
6. **Direction (From Centre)**: the tool adds the small angle changes of the pointer around the centre from the start. The sign gives the direction. A turn back over the start changes the sign. At a full turn, the angle starts again at the start. If there was no movement, the shorter way applies, and half a circle goes counter-clockwise.
7. **One calculation**: the preview and the click use the same function. The result thus always agrees with the preview.
8. **End (From Centre)**: the end is on the ray through the position after the snap. It uses the existing point only if this point is on the circle (0.001 mm). If not, the canvas shows no mark at that point.
9. **Snap**: only the click for the centre uses centres (`snap_end` with `all`).
10. **Outlines**: `auto_profiles` and the question to close an open profile run for Line and Arc.

### Preview (`crates/ui-egui/src/canvas.rs`)

11. The line between two points or the arc has the look of the present previews. The label shows the radius, and with an arc also the angle, for example "R 10.00 mm · 90.0°". It must not be below the tool badge.

### Tool modes (`crates/ui-egui/src/{catalogue,ribbon}.rs`)

12. **Data**: `Command` gets `modes`, a list with name, icon and description. An empty list means no modes. The current mode of a command is in `RibbonPrefs` by its name. An unknown or missing name gives the first mode. Old settings thus stay valid.
13. **Button**: a tool with modes has two parts without a gap: the present button, and a chevron button at its right with a width of 24 points and the same height. The calculation of the ribbon width includes this part. The chevron is a separate control for the keyboard and for accessibility tools, with the name "Arc modes".
14. **Long click**: the ribbon measures the time of the press on the button. At 0.5 seconds it opens the menu and asks for a new frame at this time. egui counts a press of up to 0.8 seconds as a click. Thus the release after a long click must neither start the tool nor close the menu.
15. **Mode menu**: a card below the button with one icon button of at least 44 × 44 points for each mode. The current mode has the present mark for an active command. The first focus is on the current mode. Tab moves the focus, Enter selects, and Escape closes only the menu.
16. **Category menu**: the row of Arc has the same two parts. The selection of a mode closes both menus.
17. **Icons**: the ribbon button, the row, the search result and the tool badge at the pointer show the icon of the current mode. The layer tree keeps its icon.
    The colours come from the present function `tints`: `T.geometry_icon` for Draw, `T.reference_edge` for the active tool, and the present look of a disabled command. The icons in the mode menu use the class colour, and the current mode also has the mark. No new colour is necessary.
18. **Properties**: the present section of the active draw tool shows "Mode: Three Points" or "Mode: From Centre".

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/model.rs` | `add_arc`, `arc_through` |
| `crates/ui-egui/src/draw_tool.rs` | Kind, modes, third click, direction, prompts |
| `crates/ui-egui/src/{lib,canvas,properties}.rs` | Placement, outline, snap, preview, badge, mode name |
| `crates/ui-egui/src/{catalogue,ribbon}.rs` | Tool modes, chevron, long click, mode menu, settings |
| `crates/ui-egui/src/tests/arc.rs` | New: tests of the tool and of the menu |
| `crates/ui-egui/src/glossary.rs`, `docs/glossary.md` | Tool mode, Mode menu |
| `assets/icons/commands/`, `ATTRIBUTION.md`, `scene_tree_icons.rs` | Two icons from [the command icon folder](../../assets/icons/commands/), counts |
| `specs/002-ribbon-structure/` (specification, catalogue), specification 030 | Status, modes, references |
| `docs/architecture.md`, `README.md` | References |

A data model and contracts are not necessary, because no file format and no interface to other programs changes.

## Tests

| Test | Requirement |
|---|---|
| Three Points: both sides, exact ends, a point on a straight line, equal positions | FR-001, FR-002, FR-006 |
| From Centre: both directions, turn back over the start, more than 180 degrees, click beside the circle, no movement | FR-003, FR-004 |
| 10,000 random arcs in each mode (a smaller number in the normal test run) | SC-002 |
| The preview is equal to the result and changes nothing | FR-005 |
| An error changes nothing; one step, one Undo, numbered name, save and open | FR-007, FR-008, SC-005 |
| Escape, right-click and Undo with one and two points; hidden and locked sketch; change of mode, sketch and page | FR-009, FR-010, SC-004 |
| Connection of start, end and centre with the setting on and off; projected geometry; end on and beside the circle | FR-011 to FR-013, FR-015 |
| Slot from two lines and two arcs with automatic profile; question for an open profile; line and arc with two common ends | FR-014, SC-003 |
| Press of 0.3 s, of 0.6 s with release, of 1 s; pointer leaves the button; click on the chevron; Escape; click outside | FR-016 to FR-019 |
| Colours of the mode icons: normal, active and disabled, on the button, in the menu and in the row | FR-018 |
| Mode after a restart, with old settings and with an unknown name | FR-020 |
| Ribbon with labels, with icons and as one button at 960 × 600; keyboard only; search | FR-021, FR-022 |
| Catalogue and glossary tests; placeholder tests use Polygon in place of Arc | FR-023, FR-024 |

The [quickstart](quickstart.md) contains the checks in the app.

## Risks

- **Long click**: the present input queue keeps the time of each event. The tests must send real press and release events through it, not call the function directly.
- **Menu in a menu** (decision 16): egui can close the category menu when the mode menu opens. If this occurs, the row shows the modes inside the category menu, below the row. This also meets FR-021.
- **Ribbon width**: 24 additional points can hide labels earlier in a small window. The screenshots at 960 × 600 show the result.

## Work

Gemini wrote T001 to T003 and most of T004. On 2026-12-29, the user selected Codex to continue from T004.

1. **Phase 1**: geometry, tool, preview, connections (stories 1, 2, 4, 5). Until phase 2, tests select the mode directly.
2. **Phase 2**: tool modes in the ribbon, icons, terms, catalogue, documents (story 3).
3. **Review**: Claude Opus 5.6 examines the full change, because the authors must be of a different model family. At this time, you get a test version with test steps, as the Definition of Done requires.
4. **Corrections**, then your test and your merge approval.

The workers do phases 1 and 2 in sequence, because both change `lib.rs` and `canvas.rs`. I examine each phase and run all checks before the next one starts.
