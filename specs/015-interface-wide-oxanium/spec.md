# Feature Specification — Oxanium and glow across SketchCraft

**Feature Branch**: `015-interface-wide-oxanium`

**Created**: 2026-12-22

**Status**: Implemented and verified on macOS. The owner approved revision 01.4 on 2026-12-22, including group selection. See Corporate Design 01.3 and 01.4 in the Second Brain.

**Changed by [specification 020](../020-layer-tree-guides/spec.md)**, FR-004, FR-005 and FR-013: the guide lines of the layer tree have a glow. Each level has an indent of 12 points. A click on the row replaces the disclosure button and the double-click. This changes FR-007, FR-012 and FR-013.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-005: the user can select groups and layers together. This changes FR-014.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: “I like it. Can we use Oxanium and the glow for the entire UI?”

## User scenarios and tests

### User story 1 — Read a consistent interface (P1)

As a designer, I want one type family for commands, names and measurements.

**Priority and independent test** — Text appears in every task. Open a sample without a system copy of Oxanium. Examine each surface in FR-001.

1. Given the sample, when I open a menu or dialog, its labels and shortcuts use Oxanium.
2. Given a field, when I replace 111.00 with 888.00, the digits retain their width.
3. Given a changed project, when I switch tabs, the project name and the change symbol remain complete.

### User story 2 — Identify active controls (P1)

As a designer, I want the selection light to show my current tool, page and options.

**Priority and independent test** — Persistent states guide the next action. Activate Line, change a page and switch Grid on and off.

1. Given an active tool, when I move the pointer away, the tool retains its glow until I cancel it.
2. Given several active options, when I clear one, only that option loses its glow.
3. Given two selected elements, when I switch the active page, each visible control reflects its current state.

### User story 3 — Identify the input focus (P2)

As a keyboard user, I want to identify the control that receives my next input.

**Priority and independent test** — Focus must remain distinct from selection. Move focus through search and editable properties.

1. Given a selected element, when I focus a field, the element retains its selection and the field retains a separate focus outline.
2. Given an open menu, when I move focus with the keyboard, the focus cue follows the current entry.
3. Given a disabled control, when I move the pointer over it, it stays dim without a glow.

### User story 4 — Select a complete tree row (P1)

As a designer, I want to select an item anywhere in its box and identify its depth from its position.

**Priority and independent test** — Open [Flange 01](../../assets/samples/README.md). Expand Profile and Holes. Click each row near its right edge, beside the grip.

1. When I click a type icon, label, blank area or padding, the entire row shows the same selection.
2. When I click the eye, lock or disclosure button, only that control acts. A grip press does not select the row.
3. When I collapse a parent, the count appears in the disclosure button. When I expand it, the previous selection returns.
4. When I select a group, only its own box lights up. No child layer becomes active.
5. When I drag the grip, the temporary drop mark aligns with the target depth. A drag elsewhere cannot move a row.

### Edge cases

- Preserve missing glyphs through font fallback. Check umlauts, Ø, ±, °, −, ● and command symbols.
- Keep the existing overflow behaviour for long names. Keep the close button and unsaved indicator accessible.
- If focus and selection coincide, show one glow and the focus outline.
- Keep warnings, destructive actions, lock states, hidden items and projection states distinct. Do not mask their colours.

## Functional requirements

- **FR-001** — Use Oxanium Regular 400 for all application text. Include menus, dialogs, tooltips, search, ribbon commands, tree labels, values, page controls, coordinates and on-screen annotations.
- **FR-002** — Use Oxanium SemiBold 600 for headings, project names and emphasized text. Preserve size, case and spacing rules for the two side titles.
- **FR-003** — Supply both fonts and their licence for offline use. Preserve existing fallback glyphs. Keep numeric columns stable at fixed precision.
- **FR-004** — Extend the [014 selection effect](../014-element-class-colours/contracts/interface.md#selection--fr-008-fr-009-and-fr-012-to-fr-014) to active workspaces, ribbon tabs, tools, pages, toggles, selected list entries and checked controls.
- **FR-005** — Keep the 1-point inner edge and steady ice blue glow within each control. Keep the 2-point lower line on the active project tab. Preserve current fills.
- **FR-006** — Show the glow on focused inputs and keyboard focus targets. Retain the distinct focus outline. Remove the focus effect when focus moves.
- **FR-007** — Keep hover alone, disabled controls, inactive controls, text strokes, icons and sheet content free of glow. Preserve all class and state colours.
- **FR-008** — Preserve control positions where space permits, click targets, keyboard actions, accessible names and command availability. Keep controls accessible at the minimum window size.
- **FR-009** — Keep document text, geometry, stored styles, export output and native system dialogs unchanged. No new preference or motion is necessary.

- **FR-010** — Make the whole visible box of each group, layer and geometry item selectable. Apply one selection fill, inner edge and glow across that box, behind all controls. Remove the separate label effect.
- **FR-011** — Reserve each control's entire hit area, including disabled controls. Preserve the existing grip drag rules, including the selection change on an actual drag. Keep keyboard access.
- **FR-012** — Remove grey depth strips, horizontal separators and collapsed bottom bars, including the bottom bar action. Retain the disclosure button, child count and double-click action on the row body.
- **FR-013** — Replace the root strip with 4 points of space. Move each child box 4 points farther right than its parent. Move the controls with the box. Keep right edges and grips aligned. Leave the indentation outside the hit area.
- **FR-014** — Preserve layer activation, modifier selection, context menus, tool restrictions and geometry selection for the entire row body. A group selection identifies only the group. It supplies no layers to Group Layers.
- **FR-015** — Keep hover, reference and temporary drop cues distinct from selection. Keep the existing drag thresholds and drop rules. Collapse hides a descendant's selection effect without transfer to the parent.

## Success criteria

- **SC-001** — At 1× and 2×, all surfaces in FR-001 and FR-002 use the specified weights without a system installation. All test symbols remain legible.
- **SC-002** — At 960 × 600 and 1440 × 900 points, no previously visible control becomes inaccessible. No new overlap occurs.
- **SC-003** — Every state in FR-004 and FR-006 has one bounded glow. No inactive or disabled control retains it after a state change.
- **SC-004** — All four story tests pass at both densities. Keyboard focus remains identifiable in monochrome. Normal text retains at least 4.5:1 contrast on normal surfaces.
- **SC-005** — Equal-length numeric samples retain their width. A visual state change leaves the saved sample and its exported drawing unchanged.

- **SC-006** — At depths 0 through 3, the left offsets are 4, 8, 12 and 16 points. All right edges align. No permanent divider remains.
- **SC-007** — At both densities, each body test selects exactly its target. Each control test produces zero extra row clicks. All five scenarios in story 4 pass.

## Reference project

Use [Flange 01](../../assets/samples/README.md) for the plan, previews, review and tests.
Compare the same view with the [014 baseline](../014-element-class-colours/flange-01-baseline.png).
Use a copy for edits. Use additional samples for deeper nesting and other states.

## Assumptions and dependencies

The row rules replace the conflicting border and disclosure rules of specification 011 and the depth borders of 013.
They replace the label-only selection and group exclusion of 014. The owner approved selection of the group alone.
The proposal extends [014](../014-element-class-colours/spec.md) and supersedes its font and glow scope, including the Arial rule of specification 013.
It applies to SketchCraft first. The catalogue shows the reusable direction for other projects.
The preview compares styles. Its controls do not edit a document.
