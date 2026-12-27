# Implementation Plan: Circle tool and connection to existing points

**Branch**: `030-circle-tool` | **Date**: 2026-12-27 | **Spec**: [spec.md](spec.md)

**Status**: Approved. The user approved this plan on 2026-12-27.

## Summary

The Line tool becomes a common draw tool with the kinds Line and Circle. `Geometry` gets a function for a new circle, and its one function for moves lets coincident points follow. The project file does not change.

## Constitution Check

All principles pass. `sketch` (L1), `doc` (L2) and `ui-egui` (L5) change. There is no new dependency and no new colour. The constraint now has an effect, as principle I requires.

## Design decisions

1. **One draw tool**: `LineTool` gets the name `DrawTool` and a kind. The start, the target, the lock rules, Escape, Undo of a point and the prompts are common. Only the preview and the new element are different. The next draw tools can use the same code.
2. **New circle**: `Geometry::add_circle` adds the centre point, the circle and, if necessary, the Coincident constraint. On an error, it changes nothing.
3. **Coincident points**: `Geometry` moves points at one place (`move_in`). Points that constraints connect directly or through other points are one group. This place first finds the groups that follow, until no new point appears. Join combines the groups of two joined points. It refuses a connection that also moves the point that stays. An arc or a line that uses a follower then moves as for a direct move. If two rules give different positions for one point, the app refuses the move.
4. **Locks**: the check for a drag uses the same list of followers. A control point that cannot move thus shows the lock badge before the drag.
5. **Projections**: if a projected point moves because of its source, its coincident points follow. If such a point is locked, or its sketch is locked, it stays, because the source is in a different sketch and cannot wait for it. All followers of one sketch move together, after all its projections. A sketch waits until its source sketches are up to date. If one connected shape cannot follow, it stays as a whole, and the other shapes follow.
6. **Snap**: `Page::snap_end` gets an option for all points of an element. Circle uses it. It includes Point elements, because they are also existing points.
7. **Setting**: `Settings` gets `connect_points`, with the default on. The app storage keeps it. The properties panel shows it above the usual content while a draw tool is active.
8. **Line with the setting off**: a click uses only the position. The start of the present series is an exception: it closes the outline, because the lines of a series always connect.
9. **Preview**: the circle has the look of the line preview. The diameter uses the present dimension label.

## Limits

- Only Coincident between two points has an effect. A point on a line or on a circle waits for the solver.
- In an old file, two coincident points can have different positions. They come together at the first move of one of them.

## Project Structure

| File | Change |
|---|---|
| `crates/sketch/src/connect.rs`, `index.rs` | Followers of a moved point |
| `crates/sketch/src/model.rs` | `add_circle` |
| `crates/doc/src/lib.rs`, `projection.rs` | Snap option, followers of a projected point |
| `crates/ui-egui/src/line_tool.rs` → `draw_tool.rs` | Common draw tool |
| `crates/ui-egui/src/lib.rs`, `canvas.rs`, `properties.rs`, `settings.rs` | Placement, preview, checkbox |
| `crates/ui-egui/src/catalogue.rs`, `specs/002-ribbon-structure/contracts/command-catalogue.md` | Circle becomes available |
| `docs/architecture.md`, specifications 004 and 019 | References |

Research, a data model, contracts and a quickstart are not necessary.

## Tests

| Test | Requirement |
|---|---|
| Two clicks give the exact circle, one step and an active tool | FR-001, FR-007 |
| The preview shows the circle and its diameter and does not change the project | FR-002 |
| Snap to a centre for Circle, but not for Line | FR-003, FR-004 |
| Escape and a right-click, a zero radius, a full id range, a hidden and a locked sketch | FR-006, FR-008, FR-009 |
| The checkbox shows for Line and Circle, and the setting stays after a restart | FR-011 |
| On and off for Line and Circle, and a closed series with the setting off | FR-012, FR-013 |
| Followers: circle, line, arc, a chain, a locked point and a projected point | FR-014 |
