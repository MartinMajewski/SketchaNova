# Feature Specification: SVG icons for drawing tools

**Feature Branch**: `009-tool-svg-icons`

**Created**: 2026-12-16

**Status**: Implemented. The user approved reuse of the five existing geometry SVGs on 2026-12-16.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: Use the SVG icons in the ribbon and next to the cursor when a drawing tool is active.

## User Scenarios & Testing

### User Story 1 - Recognize a drawing tool in the ribbon (Priority: P1)

The user recognizes a tool by the same drawing that identifies its geometry in the Layers panel.

**Independent test** — Compare the Line icon in the Layers panel with Line on the Sketch ribbon. Reduce the window width. Open the Draw menu and search for Line.

1. The Line button shows the segment and its two endpoints in both full and compact layouts.
2. The Draw menu and ribbon search show the same image beside the Line label.
3. The tool retains its tooltip, active mark and access rules. Clicking either the image or its button starts the tool when it is available.
4. Each other command with matching geometry artwork shows its own image wherever the ribbon displays its command icon.

### User Story 2 - Identify the active drawing tool at the cross (Priority: P1)

The user can follow the active tool from the ribbon to the point where it will draw.

**Independent test** — Start Line. Place the first point. Move the pointer with grid snap on, then off. Place the second point. Repeat and cancel.

1. At both point prompts, the Line SVG appears beside the precision cross wherever space permits.
2. The preview ends at the cross centre. The icon stays clear of that centre and the placed point agrees with the preview.
3. After completion or cancellation, the standard pointer returns without further pointer movement. Ordinary selection uses the standard pointer.

### Edge Cases

- At a canvas edge or card corner, the icon uses available space beside the cross. If space is insufficient, only the cross appears.
- Cards, menus and dialogs retain control of the pointer over their input regions.
- An unavailable tool can show its SVG in the ribbon. It gains no canvas operation from its icon.

## Requirements

- **FR-001** — Reuse the existing Point, Line, Circle, Arc and Polygon artwork for the corresponding Draw commands.
- **FR-002** — Use the matching SVG on promoted and pinned buttons, in compact layouts, in category menus and in ribbon search results.
- **FR-003** — Keep each icon identifiable at normal and double display density. Keep the command name available through the existing label or tooltip.
- **FR-004** — When a drawing tool with matching artwork accepts canvas input, show its SVG beside the precision cross under the cursor rules in Spec 006.
- **FR-005** — Preserve the tool position, grid snap, preview, pointer ownership and immediate cursor transitions. Preserve command status, selection and click behaviour.
- **FR-006** — Commands without matching artwork retain their current symbol. This includes Project during candidate selection.

## Success Criteria

- **SC-001** — All five mapped commands show their corresponding scene tree artwork in the Draw menu and in ribbon search.
- **SC-002** — A promoted Line button, a compact Line button and the active Line cursor show the same recognizable segment with endpoints at both display densities.
- **SC-003** — With snap on and off, a completed Line ends at the cross position. Completion and cancellation both restore the standard pointer.
- **SC-004** — A locked layer prevents Line activation. No active drawing cursor appears after a refused command or an ordinary selection.

## Assumptions

- This feature reuses the geometry artwork from [Spec 008](../008-scene-tree-icons/spec.md). New artwork for tools such as Rectangle is outside this revision.
- Line is the first implemented drawing tool for desktop verification. [Spec 006](../006-canvas-tool-cursor/contracts/canvas-cursor.md) defines the cursor behaviour.
