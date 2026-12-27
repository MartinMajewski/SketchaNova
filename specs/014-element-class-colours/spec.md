# Feature Specification: Element class colours and Vitrine controls

**Feature Branch**: `014-element-class-colours`

**Created**: 2026-12-22

**Status**: Implemented after plan approval on 2026-12-22. The owner selected option A, Oxanium and the soft glow in preview 01.2.

**Changed by [specification 031](../031-profile-kinds/spec.md)**, FR-001: the symbol of a circle or a polygon has the profile colour, because it is a natural profile.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: The owner wants one corporate design for all projects. The owner prefers the present Vitrine interface to the SketchCraft interface. Each element class must have a distinct colour.

## User Scenarios & Testing

### User Story 1 - Identify the class of an item (Priority: P1)

The user opens a group and a layer with similar names. The user identifies each item by its icon shape and colour.

**Why this priority** — A name alone cannot identify the class.

**Independent test** — Open a group with two layers. Expand the inactive layer. Compare its geometry with the layer and group icons.

**Acceptance scenarios**

1. A group has a violet folder. An inactive layer without a state tint has a peach file. Visible geometry has an ice blue type icon.
2. A nested group and an empty layer have the same class colours as their root equivalents.
3. When the user selects an active layer, the active tint of its name and the selection fill remain visible. Its icon stays peach.
4. When a layer tool accepts or refuses a layer, its state tint takes priority. When the tool stops, the normal colours return.
5. Hidden geometry stays dim. In monochrome, the user can still identify all three classes by shape.
6. A row hover and a canvas reference retain their different highlights. The user can still see the selection and depth borders.

### User Story 2 - Find a command category (Priority: P2)

The user finds geometry, constraints and utilities by the marks beside their category names.

**Why this priority** — The marks help the user find related commands across tabs.

**Independent test** — Open Sketch and Analyse. Decrease the width of the window until the categories collapse.

**Acceptance scenarios**

1. Draw has an ice blue mark. Constrain has a rose mark. Measure and Check have turquoise marks.
2. The marks stay with the category names in the full, icons-only and collapsed views.
3. A mark for Measure does not change the availability of its commands. The user can still identify a disabled command.
4. Other categories have no class mark. A mark never replaces the name, arrow or tooltip.

### User Story 3 - Recognize the Vitrine controls (Priority: P3)

The user changes from Vitrine to SketchCraft. The user recognizes the panel headings and the active ribbon tool.

**Why this priority** — Consistent controls help the user identify a tool state in both applications.

**Independent test** — Open the sample project. Move the pointer over Line. Select Line. Move the pointer to another tool. Cancel Line.

**Acceptance scenarios**

1. The cards have graphite surfaces. The Layers and Properties headings have uppercase ice blue letters.
2. A pointer over an available tool shows a raised graphite surface. The active tool keeps its light text and stronger graphite fill.
3. After cancellation, the active tool returns to its normal appearance. The selected project tab and layer keep their existing states.
4. The light paper, grid, axes, geometry and constraint marks retain their colours. The project has no new unsaved changes.

### User Story 4 - Find the selection and the active project (Priority: P1)

The user selects geometry and changes between two projects. A steady ice blue glow identifies the selection and the active project.

**Why this priority** — A selection must stay easy to find when another row has a hover highlight.

**Independent test** — Open two projects. Select two geometry rows. Move the pointer across the tree and change projects.

**Acceptance scenarios**

1. Each selected geometry label has a thin ice blue edge and an inner glow. A selected layer label has the same effect.
2. On hover, the outer row highlight stays separate from the selection. When the user clears the selection, the glow disappears.
3. Only the active project tab has a bright lower line with an inner glow. When the user changes projects, the line follows the active tab.
4. The headings and tab names use Oxanium without a system installation. Accents, digits, the change indicator and the close button stay legible.
5. The glow stays still. No glow appears on the sheet, icons, text strokes, hover marks or unselected controls.

### Edge Cases

- If the user selects a row under the pointer, keep the selection and the hover edge visible.
- If the user hides a parent, keep the current dim tint for its hidden geometry.
- If geometry has no special icon, use the geometry colour on the existing generic icon.
- If a category collapses, keep the mark inside the category button. Keep the command name available in the menu.
- During a drag, keep the drop mark clear of class marks. Keep the depth widths and the drop rules.

## Requirements

### Functional Requirements

- **FR-001** (changed by specification 017, FR-021) — Apply the following class colours only at the locations in this table.

| Class | Colour | Location |
| --- | --- | --- |
| Group | `#BEA2FF` | Group icon in Layers |
| Layer | `#FFBD85` | Layer icon in Layers |
| Geometry | `#9FE0FF` | Geometry icons in Layers and the Draw category mark |
| Constraint | `#FF90CF` | Constrain category mark |
| Utility | `#56E2CE` | Measure and Check category marks |

- **FR-002** — Keep the name colour separate from the class colour. If an icon has an explicit state tint, keep that tint. Keep the current priority of refused and source tints. The active layer tint applies only to the name; the icon keeps the class colour of a layer (changed after the user test on 2026-12-22).
- **FR-003** — Keep the icon shapes, type labels, visibility controls, locks, row actions, depth borders and drop marks. Keep the row hover and reference rules of specification 013.
- **FR-004** (changed by specification 017, FR-021 to FR-024) — Put one short horizontal mark beside each applicable category name. Keep the mark in all three ribbon modes. Keep command locations, availability, search results and cursor badges unchanged.
- **FR-005** — Use `#15181C` for the floating card surfaces. Keep `#0F1114` for the normal row fill. Keep the thin ice blue border and the 14-point card radius.
- **FR-006** — Show LAYERS and PROPERTIES in `#C7EEFF` in Oxanium SemiBold at 12 points with 1.5 points of letter spacing. Keep the accessible names and header controls.
- **FR-007** — Use `#1D2126` for an available ribbon tool under the pointer. Use `#C7EEFF` on `#2A3037` for the active tool. The active state takes priority over hover. Keep the disabled state separate.
- **FR-008** — Keep the blue row selection fill `#11506D`, the active layer accent `#3DB3E6` and the sheet selection `#2190C2`. Keep brand red for destructive actions and warnings.
- **FR-009** — Keep the document colours, output colours, paper and canvas states unchanged. A class colour must never change a stored stroke or a constraint on the sheet.
- **FR-010** — Keep the app independent of the website, Vitrine and the catalogue. Record the source of each new colour with the existing brand credits.
- **FR-011** — Use Oxanium SemiBold version 2.000 at 13 points for project tab names. Keep the existing fonts for other text except FR-006. If a character is missing, use the existing fallback fonts.
- **FR-012** — Give each selected layer or geometry label a 1-point inner edge in `#9FE0FF`. Keep the fill in FR-008. Give only the active project tab a 2-point lower line in the same edge colour.
- **FR-013** — Add a steady inner glow in `#3DB3E6` at 60% source opacity with a 6-point blur. On the tab, apply it only above the lower line. Keep the effect inside each control and clear of its content.
- **FR-014** — Preserve the hit areas, keyboard focus, row highlights and drag controls. Keep the sheet free of glow. Do not add a group selection action or a preference switch.
- **FR-015** — Supply the font and its licence with the application. The font must work offline on all supported systems.

### Key Entities

- **Element class** — The type of an item or the purpose of a command category.
- **Class mark** — A short coloured bar beside a category name.
- **State tint** — A colour that shows the current state of an item.

## Success Criteria

- **SC-001** — All five classes match the table. Each of the four category marks stays visible in all three ribbon modes.
- **SC-002** — Each class icon or mark has a contrast ratio of at least 3:1 on its applicable background. Each new text colour has a ratio of at least 4.5:1.
- **SC-003** — In monochrome, a reviewer identifies all three row types and all four marked categories without an error.
- **SC-004** — All six row scenarios pass. No class colour hides an active, hidden, refused or source state.
- **SC-005** — In a comparison of the same project before and after the change, no stored colour or sheet colour changes.
- **SC-006** — Both headings and all three tool states match the specified appearance at normal and double display density.
- **SC-007** — At both display densities, all selected labels and exactly one project tab show the effect. No other control has a glow.
- **SC-008** — Without a system copy of Oxanium, both headings and all project names use the specified font. No control loses its accessible name.

## Assumptions

- The design reference is the Second Brain Corporate Design Catalogue, revision 01.2, option A. The preview group selection and comparison switches are examples only.
- This specification changes the card colour of [specification 013](../013-brand-theme-layer-boxes/spec.md), FR-013. It changes FR-016 only for the two headings and project names. Existing state tints stay in effect.
- [Specification 008](../008-scene-tree-icons/spec.md) requires distinct shapes without colour. The class colours supplement those shapes.
- The [ribbon layout](../002-ribbon-structure/spec.md) and [tool icons](../009-tool-svg-icons/spec.md) stay in effect. The preview places two tabs together for comparison only.
- The proposal excludes new tools, new icons, a new logo, a dark sheet and changes to other applications.
