# Feature Specification — Oxanium and glow across SketchCraft

**Feature Branch**: `015-interface-wide-oxanium`

**Created**: 2026-12-22

**Status**: Draft for owner review. See Corporate Design 01.3 in the Second Brain.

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

## Success criteria

- **SC-001** — At 1× and 2×, all surfaces in FR-001 and FR-002 use the specified weights without a system installation. All test symbols remain legible.
- **SC-002** — At 960 × 600 and 1440 × 900 points, no previously visible control becomes inaccessible. No new overlap occurs.
- **SC-003** — Every state in FR-004 and FR-006 has one bounded glow. No inactive or disabled control retains it after a state change.
- **SC-004** — All three story tests pass at both densities. Keyboard focus remains identifiable in monochrome. Normal text retains at least 4.5:1 contrast on normal surfaces.
- **SC-005** — Equal-length numeric samples retain their width. A visual state change leaves the saved sample and its exported drawing unchanged.

## Assumptions and dependencies

The proposal extends [014](../014-element-class-colours/spec.md) and supersedes its font and glow scope, including the Arial rule of specification 013.
It applies to SketchCraft first. The catalogue shows the reusable direction for other projects.
The preview compares styles. Its controls do not edit a document.
