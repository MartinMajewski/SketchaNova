# Feature Specification: Brand theme and Layers panel box refinements

**Feature Branch**: `013-brand-theme-layer-boxes`

[Specification 014](../014-element-class-colours/spec.md) changes FR-013 for the card surface and FR-016 for side card titles and project tabs.

**Created**: 2026-12-17

**Status**: Implemented. The user approved this specification on 2026-12-17.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 028](../028-selected-row-highlight/spec.md)**, FR-001 and FR-010: a closed row that contains a selected item has the selection look on its full box. A closed lock is red, which adds a use of red to FR-023. FR-012: the row of an element also gets the reference highlight.

**Input**: User description (2026-12-17), with a screenshot of the Layers panel. The screenshot shows three root layers: "Construction" (locked, `+2`), "Holes" (`+4`, selected, blue) and "Outline" (`+5`, name underlined on hover). Each layer is a box with a thin left border.

1. "Give the topmost layers also a wider left border line and increment it as before on each lower level."
2. "When hovering over a sketch element change the underlining into a highlighting of the entire group box."
3. "Use www.martinmajewski.net and my project /Users/martinmajewski/Developer/Private/Coding/Vitrine to inherit the design guidelines (colors, iconography, etc.) so the corp. design is consistent."

## Clarifications

### Session 2026-12-17

- Q: Which brand colour is the accent and the selection colour? → A: Brand ice blue for the accent and the selection. Brand red is only for destructive actions and warning marks. The constraint colour and the lost colour stay different from each other and from the selection.
- Q: Does the drawing sheet change? → A: No. The light paper sheet and its grid stay. Only the area around the sheet takes the brand dark colour.
- Q: Does a hover over a row in the Layers panel also get the box highlight? → A: Yes. A hover over a row in the Layers panel highlights the full box of that row. This row-hover highlight has a different tint from the canvas-hover highlight (the reference highlight). Both highlights stay different from the selection look, the active sketch tint, the candidate tint and the drag preview bar.
- Q: Which iconography does this feature adopt? → A (user text, after a side-by-side comparison of the SketchCraft SVGs and the Phosphor regular SVGs): "Replace realistic looking icons like the eye or lock glyph with phosphor. Use our SVGs for icons where Phosphor does not have an equivalent but adjust the size and style to match the phosphor design language. Replace system glyphs with phosphor but keep the systems setting for e.g. coloring (I have a green mouse pointer and the ph-hand should have a green filling, too)." The spec uses this interpretation. The user can correct it before the plan:
  1. Panel and control glyphs become Phosphor regular icons. These are show (eye), hide (eye-slash), lock, unlock (lock-open), add, the drag handle and the other emoji or text glyphs of the panels.
  2. Each geometry and tree icon with a Phosphor equivalent uses that Phosphor icon: Point → dot-outline, Line → line-segment, Circle → circle, Polygon → hexagon, generic Geometry → shapes, Layer → file, Group → folder.
  3. Arc has no Phosphor equivalent. The SketchCraft arc SVG stays and is redrawn in the Phosphor design language: a 256-unit grid, a 16-unit stroke, round caps and joins, and the same optical size. The same rule applies to each other SketchCraft SVG without a Phosphor equivalent.
  4. The system cursors that SketchCraft sets (Grab and Grabbing of spec 011 and spec 012, the pointing hand, and each other system cursor shape that SketchCraft replaces) become Phosphor hand shapes that the app paints. Their fill and outline follow the pointer colour setting of the operating system. The user has a green pointer fill, so the Phosphor hand must show a green fill. The standard arrow pointer stays the system cursor.
  5. Phosphor (MIT) gets an `ATTRIBUTION.md` row and a `NOTICE` line. The redrawn arc SVG stays under `LICENSE-BRAND`.
- Q: Which ribbon glyphs change in this feature? → A (user decision, 2026-12-17): Only the 6 colour emoji glyphs of the ribbon become Phosphor regular icons. All other ribbon glyphs stay and move to a later spec.

## User Scenarios & Testing

### User Story 1 - See a depth border on root rows (Priority: P1)

The user wants each root row in the Layers panel to show a wide left border. Each lower level adds the same width step as today.

**Why this priority**: The root rows look different from all other rows. A depth border on every row makes the hierarchy easy to read.

**Current state** (`crates/ui-egui/src/layers.rs`, spec 011 FR-004): The width step `x` is `4` points. A root row (depth `0`) has the thin `1`-point left border in the border colour. A row at depth `d >= 1` has a left border of `d * 4` points in the high-contrast colour.

**Independent Test**: Open a page with root layers, a root group, a nested group at depth `2` and an open layer with geometry rows. Measure the left border of each row.

**Acceptance Scenarios**:

1. **Given** a root group or a root layer, **When** the Layers panel shows it, **Then** its left border is `4` points wide in the high-contrast depth colour.
2. **Given** a row at depth `d`, **When** the Layers panel shows it, **Then** its left border is `(d + 1) * 4` points wide. Depths `0`, `1`, `2` and `3` give `4`, `8`, `12` and `16` points.
3. **Given** an open layer at depth `d`, **When** its geometry rows show, **Then** each geometry row has a left border of `(d + 2) * 4` points.
4. **Given** a drag in the Layers panel, **When** the preview bar shows, **Then** its left edge aligns with the content edge of the target depth.

---

### User Story 2 - Highlight the whole box of the row under the pointer (Priority: P1)

The user moves the pointer over geometry on the canvas. The Layers panel shows which layer owns that geometry with a highlight of the whole row box, not with an underline of the name. The user also moves the pointer over a row in the Layers panel. The full box of that row gets a highlight in a different tint.

**Why this priority**: An underline is small and hard to see. A highlight of the full box is easy to find in a long tree.

**Current state**: The canvas sets the hover layer when the pointer is on geometry of a layer that is not active (spec 004, FR-065). Geometry of the active sketch does not set the hover layer. The Layers panel underlines the name of that layer. If the layer is inside a collapsed group, the panel underlines the name of the outermost collapsed group that holds it. The panel also underlines the source layer of a selected projected element (spec 004, FR-067). The hover of a row inside the Layers panel does not underline a name.

**Scope decision**: This story has two highlights:

- **Reference highlight**: "Sketch element" means geometry on the canvas, as the code shows. The highlighted box is a layer row or a collapsed group row. Geometry rows do not get this highlight. It replaces every underline in the Layers panel, also the FR-067 source mark.
- **Row-hover highlight**: The pointer is on a row box in the Layers panel. Every row type gets it: group rows, layer rows and geometry rows. Its tint is different from the reference highlight.

**Independent Test**: Make layer "Holes" active. Move the pointer over geometry of layer "Outline" on the canvas. Then collapse a group that holds "Outline" and do the same again. Then select a projected element. Then move the pointer over a group row, a layer row and a geometry row in the Layers panel.

**Acceptance Scenarios**:

1. **Given** the pointer is on geometry of a layer that is not active, **When** the Layers panel shows that layer row, **Then** the full box of that row has the reference highlight and the name has no underline.
2. **Given** that layer is inside a collapsed group, **When** the pointer is on its geometry, **Then** the box of the visible collapsed group that holds it has the reference highlight.
3. **Given** a selected projected element, **When** the Layers panel shows its source layer, **Then** the box of the source layer (or of its visible collapsed group) has the reference highlight.
4. **Given** the pointer is on a group row, a layer row or a geometry row in the Layers panel, **When** the next frame shows, **Then** the full box of that row has the row-hover highlight. The row-hover tint is different from the reference tint.
5. **Given** a highlighted row is also the selected row or the active sketch, **When** the panel shows it, **Then** the user can see both the highlight and the selection look at the same time.
6. **Given** the pointer leaves the geometry or the row, **When** the next frame shows, **Then** the highlight disappears.
7. **Given** a box with either highlight, **When** the panel shows it, **Then** its depth border width, its collapsed bottom border width, its controls and its grab area stay the same.

---

### User Story 3 - Use the MartinMajewski.net corporate design (Priority: P2)

The user wants SketchCraft to use the same corporate design as www.martinmajewski.net and Vitrine: colours, radii, font and iconography.

**Why this priority**: The user publishes several apps under one brand. The apps must look like one family. This story changes the look of every part of the window, so it comes after the two small Layers panel changes.

**Source of truth**: Vitrine `assets/design-tokens.json`, "MartinMajewski.net Design Tokens" v1.2.0, dark mode. Its source is https://www.martinmajewski.net/styles.css. The site variables `--bg #05070a`, `--panel rgba(15,17,20,0.92)`, `--text #f3f5f6`, `--muted #b8c0c4`, `--line #c7eeff`, `--red #e50000` and `--radius 14px` agree with the token file (checked on 2026-12-17). Vitrine `crates/theme/src/lib.rs` shows how the same author maps the tokens to the user interface.

**Independent Test**: Start SketchCraft with the sample project. Compare the menu bar, the cards, the Layers panel, a popup menu and the canvas with Vitrine and with the website. Check each theme token against the mapping table below.

**Acceptance Scenarios**:

1. **Given** the app starts, **When** the window shows, **Then** each theme token has the brand value in the token mapping table.
2. **Given** the app shows text, **When** the user reads the primary text and the secondary text, **Then** the colours are brand text `#f3f5f6` and brand muted `#b8c0c4`.
3. **Given** a card, a menu or a popup, **When** it shows, **Then** it uses the brand panel colour, the brand hairline border and the brand large radius.
4. **Given** the app looks for the brand font, **When** Arial is not installed, **Then** the app uses its default font and starts without an error.
5. **Given** the canvas geometry, **When** the canvas shows selection, constraints, projected geometry, lost geometry and candidates, **Then** each look stays different from all other looks.
6. **Given** the Layers panel, **When** it shows the show, hide, lock, unlock, add and drag handle controls, **Then** each control shows its Phosphor regular icon and no emoji or text glyph.
7. **Given** a group, a layer and Point, Line, Circle, Polygon and Arc rows, **When** the user compares the icons, **Then** six icons are Phosphor icons and the Arc icon has the same stroke width, caps, joins and optical size.
8. **Given** the pointer is on a grab area, a drag or a clickable control that today sets a system hand cursor, **When** the pointer shows, **Then** the app paints the Phosphor hand shape. Its fill and outline are the pointer colours of the operating system setting.
9. **Given** the operating system has a green pointer fill, **When** the app paints a Phosphor hand, **Then** the hand has a green fill.
10. **Given** the pointer is on a part of the window without a special cursor, **When** the pointer shows, **Then** it is the standard system arrow.

**Token mapping table** (SketchCraft theme token → brand token → proposed value):

| SketchCraft token | Current value | Brand token | Proposed value |
|---|---|---|---|
| `chrome` (menu bar, tab bar) | `#16181c` | `core.bg` | `#05070a` |
| `panel` | `#1e2126` | `ramp.graphite.100` | `#0f1114` |
| `panel_raised` | `#282c33` | `ramp.graphite.200` | `#1d2126` |
| `border` | `#343942` | `semantic.border` | `#c7eeff` at alpha `0x2e` |
| `text` | `#dee2e8` | `core.text` | `#f3f5f6` |
| `text_dim` | `#88919e` | `core.muted` | `#b8c0c4` |
| `accent` | `#328bd3` | `ramp.ice.500` | `#3db3e6` |
| `accent_soft` | `#213e5c` | `ramp.ice.800` | `#11506d` |
| `selection` (canvas) | `#328bd3` | `ramp.ice.600` | `#2190c2` |
| `canvas` (area around the sheet) | `#2c2f35` | `ramp.graphite.150` | `#15181c` |
| `sheet`, `sheet_shadow`, `grid_minor`, `grid_major`, `axis` | light paper | none | keep the current values |
| new: `danger` (destructive actions, warning marks) | none | `semantic.danger` | `#ff3333` |
| `card` | `#1e2126` | `ramp.graphite.100` (opaque `core.panel`) | `#0f1114` |
| `card_shadow` | black, alpha 110 | `elevation.2` | black, alpha 140 |
| `card_radius` | `10` | `radius.lg` | `14` |
| widget radius | `5` | `radius.md` | `7` |
| `contextual` | `#d6a03a` | `semantic.warning` | `#ffb43d` |
| `projected` | `#8e62d6` | none | keep `#8e62d6` |
| `lost` | `#a85454` | `semantic.danger` | `#ff3333` |
| `candidate` | `#26a69a` | `semantic.success` | `#4fd58a` |
| `constraint` | `#c16358` | none | keep `#c16358` |
| new: reference highlight fill (Story 2) | none | `ramp.ice.900` (stronger than `semantic.hover`, see research Decision 5) | `#0b3346` |
| new: reference highlight edge (Story 2) | none | `core.line` | `#c7eeff` |
| new: row-hover highlight fill (Story 2) | none | `ramp.graphite.300` | `#2a3037` |
| new: row-hover highlight edge (Story 2) | none | `ramp.graphite.500` | `#5a646e` |
| depth border colour (Story 1) | `text_dim` | `core.muted` | `#b8c0c4` |

**Iconography scope** (Clarifications, Q1):

| Use | Current | New |
|---|---|---|
| Show / hide toggle | emoji `👁`, text `–` | Phosphor `eye`, `eye-slash` |
| Lock / unlock toggle | emoji `🔒`, text `·` | Phosphor `lock`, `lock-open` |
| Lock badge beside the pointer (spec 012) | emoji `🔒` | Phosphor `lock` |
| Add layer, new project tab | text `+` | Phosphor `plus` |
| Close project tab | text `×` | Phosphor `x` |
| Card drag handle | text `⠿` | Phosphor `dots-six-vertical` |
| Row grab area (spec 011) | painted dots | Phosphor `dots-six-vertical` |
| Group row | SketchCraft SVG | Phosphor `folder` |
| Layer row | SketchCraft SVG | Phosphor `file` |
| Generic geometry | SketchCraft SVG | Phosphor `shapes` |
| Point | SketchCraft SVG | Phosphor `dot-outline` |
| Line | SketchCraft SVG | Phosphor `line-segment` |
| Circle | SketchCraft SVG | Phosphor `circle` |
| Polygon | SketchCraft SVG | Phosphor `hexagon` |
| Arc | SketchCraft SVG | SketchCraft SVG, redrawn in the Phosphor design language |
| Ribbon command Insert from Sketch | emoji `📥` | Phosphor `download-simple` |
| Ribbon command Measure | emoji `📏` | Phosphor `ruler` |
| Ribbon command Ruler | emoji `📐` | Phosphor `pencil-ruler` |
| Ribbon command Gear | emoji `⚙` | Phosphor `gear` |
| Ribbon command Trim | emoji `✂` | Phosphor `scissors` |
| Ribbon command Fix | emoji `⚓` | Phosphor `anchor` |
| Grab, Grabbing, pointing hand cursors | system cursors | Phosphor `hand`, `hand-grabbing`, `hand-pointing`, painted by the app in the system pointer colours |
| Standard arrow pointer | system cursor | no change |
| Tool cursor badges (spec 009) | SketchCraft SVGs | the same icons as the rows above |

The disclosure pill text (`+k`, `−`) is a count, not a glyph. It keeps its text.

---

### Edge Cases

- A row at a large depth (for example depth `8`) gets a `36`-point left border. The box must still show the name, the controls and the grab area. If the panel is too narrow, the name is cut, not the controls.
- The highlights and the preview bar of a drag must not look the same. While a drag is active, the preview bar stays visible over a highlighted box.
- If the pointer is on geometry of two layers at the same point, the reference highlight follows the layer that the canvas hit test gives (spec 004 rule). Only one box has the reference highlight.
- If the hovered layer is on a different page or is hidden, no box has the reference highlight.
- A selected projected element keeps the reference highlight on its source layer. If the pointer is then on that same row in the Layers panel, the row-hover highlight shows on that box. The reference highlight comes back when the pointer leaves the row.
- A geometry row inside the box of an open layer gets the row-hover highlight only on its own box, not on the layer box.
- If a layer tool waits for a sketch (spec 004, FR-062), the candidate tint and the refused tint stay visible inside a highlighted box.
- The brand border token is translucent. On each card colour, the border must stay visible.
- Text on the white sheet (dimension labels, tooltips) must keep a contrast ratio of at least 4.5:1 after the theme change.
- A theme token that the brand tokens do not cover keeps its current value. The spec records this in the mapping table.

## Requirements

### Functional Requirements

**Story 1: depth border**

- **FR-001**: Each box container in the Layers panel must have a left border of `(d + 1) * x` points, with depth `d` (root `= 0`) and step `x = 4`.
- **FR-002**: The left border of each box container must use the high-contrast depth colour at every depth, also at depth `0`.
- **FR-003**: The top, right and bottom thin borders, the collapsed bottom border rule (spec 011, FR-005 and FR-006) and the grab area must stay the same.
- **FR-004**: The preview bar of a drag must align with the content edge of its target depth under the new widths. The drop rules of spec 011 must stay the same.
- **FR-005**: This feature amends spec 011 FR-004, its acceptance scenario 1.3 and its SC-001. Spec 011 must get a note that points to this feature.

**Story 2: hover highlight**

- **FR-006**: When the canvas reports a hover layer (spec 004, FR-065), the Layers panel must give the reference highlight to the full box container of that layer row. The name must not have an underline.
- **FR-007**: If the hover layer is inside a collapsed group, the panel must highlight the box of the outermost visible collapsed group that holds the layer.
- **FR-008**: The source layer of a selected projected element (spec 004, FR-067) must get the same box highlight under the same rules as FR-006 and FR-007. The panel must not underline any name.
- **FR-009**: Each highlight must fill the full box area and colour the thin box edges. A highlight must not change the border widths, the controls, the pill or the grab area.
- **FR-010**: Both highlights must look different from the selection look, the active sketch tint, the candidate tint and the drag preview bar. If a row has the selection look and a highlight, the user must see both.
- **FR-011**: At most one box container has the reference highlight and at most one box container has the row-hover highlight in each frame. A highlight must update in the frame after the hover changes.
- **FR-012**: The colours of both highlights must come from theme tokens.
- **FR-020**: When the pointer is on a group row, a layer row or a geometry row in the Layers panel, the panel must give the row-hover highlight to the full box container of that row.
- **FR-021**: The row-hover highlight must use a different tint from the reference highlight. If one box has both, the box must show the row-hover highlight.
- **FR-022**: While a drag in the Layers panel is active, the panel must not show the row-hover highlight. The preview bar is the only drop mark.

**Story 3: corporate design**

- **FR-013**: Every theme token must take the value in the token mapping table. A token without a brand equivalent keeps its current value.
- **FR-023**: The accent and the selection must use brand ice blue. Brand red (`danger`) must be used only for destructive actions and warning marks.
- **FR-024**: The light paper sheet, its shadow, its grid and its axis must keep their current colours. Only the area around the sheet takes the brand dark colour.
- **FR-014**: The brand token values must be copied into SketchCraft theme tokens. SketchCraft must not depend at build time or run time on the Vitrine project or the website.
- **FR-015**: The card radius, the menu radius and the widget radius must use the brand radius tokens.
- **FR-016**: The app must use Arial as the brand font if the system has it. If the system does not have Arial, the app must use its default font without an error.
- **FR-017**: On the canvas, the looks of selection, constraint, projected, lost, candidate and construction geometry must stay different from each other. The theme tests must check this.
- **FR-018**: The iconography must follow the iconography scope table in Story 3.
- **FR-025**: Each panel and control glyph in the iconography scope table must use its Phosphor regular icon. The Layers panel, the cards and the project tab bar must show no emoji glyph.
- **FR-026**: Each geometry and tree icon with a Phosphor equivalent must use that Phosphor regular icon. This applies to the Layers panel rows, the ribbon commands and the tool cursor badges (spec 008 and spec 009).
- **FR-027**: A SketchCraft SVG without a Phosphor equivalent must stay and must be redrawn in the Phosphor design language: a 256-unit grid, a 16-unit stroke, round caps, round joins and the same optical size as the Phosphor icons. Today this applies to Arc.
- **FR-028**: All icons must take their colour from theme tokens and keep the row state tints of spec 008 (selected, hidden, locked, inactive).
- **FR-029**: Where SketchCraft sets a system hand cursor today (Grab, Grabbing, pointing hand), the app must hide the system cursor and paint the Phosphor hand shape at the pointer. Its hot spot must be at the same point as the system cursor hot spot.
- **FR-030**: The fill and the outline of a painted hand cursor must use the pointer fill colour and the pointer outline colour of the operating system setting. On macOS, this is the Accessibility pointer colour setting. If the platform has no such setting, or the app cannot read it, the fill is black and the outline is white.
- **FR-031**: The app must read the pointer colour setting at start. A change of the setting while the app runs can need a restart of the app.
- **FR-032**: The standard arrow pointer and the text cursor must stay system cursors. The tool cursors of spec 006 and the lock badge of spec 012 keep their current rules and use the new icons.
- **FR-019**: The licence files must be updated:
  - `ATTRIBUTION.md`: a row for Phosphor Icons (MIT, Copyright (c) 2020-2021 Phosphor Icons) that lists the files that use it. The brand tokens get a row that names Vitrine and the website.
  - `NOTICE`: a line for Phosphor Icons and its MIT licence.
  - The redrawn arc SVG stays under `LICENSE-BRAND`. The Phosphor-based icons are not brand artwork.
  - `NOTICE`: a note about the brand colours of MartinMajewski.net and about each third-party font.
  - `LICENSE-BRAND`: a review of the covered files and the holder.
  - `THIRD-PARTY-LICENSES.txt`: no hand edit. The script regenerates it only when `Cargo.lock` changes.

### Key Entities

- **Box container**: The full-width frame around one row in the Layers panel (spec 011). This feature changes its left border width and adds the reference highlight and the row-hover highlight.
- **Hover layer**: The layer that owns the canvas geometry under the pointer, or the source layer of a selected projected element. At most one hover layer exists in a frame. Its box gets the reference highlight.
- **Hovered row**: The row box in the Layers panel under the pointer. Its box gets the row-hover highlight.
- **Theme token**: One named colour, size or radius value. Every colour that the user interface draws comes from a theme token.
- **Brand token**: One value of the MartinMajewski.net design tokens v1.2.0. Brand tokens are the source for theme token values.

## Success Criteria

### Measurable Outcomes

- **SC-001**: At depths `0` to `3`, 100% of rows have a left border of `(d + 1) * 4` points in the depth colour. No row has a `1`-point left border.
- **SC-002**: When the pointer is on geometry of a layer that is not active, the box of that layer (or of its visible collapsed group) shows the highlight in the next frame. Zero names show an underline.
- **SC-007**: When the pointer is on any row in the Layers panel, its full box shows the row-hover highlight in the next frame. In a screenshot, the row-hover tint, the reference tint and the selection look are three different colours.
- **SC-008**: 100% of the glyphs in the iconography scope table show their new icon. Zero emoji glyphs show in the panels and cards.
- **SC-009**: With a green pointer fill in the operating system setting, 100% of the painted hand cursors show a green fill. Without a setting, they show a black fill and a white outline.
- **SC-003**: In a test session, a user finds the layer of the geometry under the pointer in less than 2 seconds in a tree of 20 rows.
- **SC-004**: 100% of the theme tokens in the mapping table have the brand value. A side-by-side comparison with Vitrine shows the same background, panel, text, border and radius values.
- **SC-005**: Every pair of canvas geometry looks (selection, constraint, projected, lost, candidate, construction) has a colour distance above the threshold of the current theme test.
- **SC-006**: Primary text and secondary text on the panel colour have a contrast ratio of at least 4.5:1.

## Assumptions

- The other ribbon glyphs (text and symbol glyphs that are not colour emoji) are out of scope. They move to a later spec. The ribbon, the search and the tool cursor badge show the 6 new icons through the icon texture path of specs 008 and 009.
- The width step stays `x = 4` points. The user asked for the same increment as before.
- "Topmost layers" means all rows at depth `0`: root layers and root groups.
- "Group box" in item 2 means the box container of the highlighted row. The highlighted row is a layer row, or a collapsed group row that holds the layer.
- The row-hover highlight uses neutral graphite tints. The reference highlight uses the brand ice blue line colour. The selection uses the ice blue accent fill. The plan checks that these three looks are different.
- Contextual ribbon tab marks are not warning marks. They keep an amber tint (`semantic.warning`).
- The brand tokens are the user's own brand material. Vitrine is the user's own project (MIT OR Apache-2.0). The copied values get an `ATTRIBUTION.md` row.
- The brand red and the ice blue are brand colours, not a logo. This feature adds no logo, no app icon and no brand icon set. Before an agent adds a brand logo or a brand icon, the coordinator must ask the user. Then `LICENSE-BRAND` and `NOTICE` must get an update with the user.
- The Phosphor icons (MIT, Phosphor Icons) are not a crate, so `THIRD-PARTY-LICENSES.txt` does not list them. The MIT licence text goes into `NOTICE` or into a licence file beside the icon files.
- The plan chooses the Phosphor format (font file as in Vitrine, or SVG files). The user compared the Phosphor regular SVGs.
- The SketchCraft SVGs that Phosphor icons replace can be deleted. Their rows in `ATTRIBUTION.md` and the file list of `LICENSE-BRAND` must then follow.
- The painted hand cursor follows the pointer size of the app scale, not the Accessibility pointer size setting.
- The website stylesheet was only read. No data was sent to the website.
- The app keeps one dark theme. A light theme is out of scope.

