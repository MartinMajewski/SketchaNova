# Contract: Theme tokens (`crates/ui-egui/src/theme.rs`, `DARK`)

[Specification 015](../../015-interface-wide-oxanium/contracts/interface.md) defines the current tree layout and application font roles.

[Specification 014](../../014-element-class-colours/contracts/interface.md) adds class marks, selection edges and Oxanium. It changes the card surface.

Source: MartinMajewski.net Design Tokens v1.3.0 (Vitrine `assets/design-tokens.json`). Spec: FR-013, FR-015, FR-023, FR-024, token mapping table.

| Field | Value | Brand token | Test |
|---|---|---|---|
| `chrome` | `#05070a` | `core.bg` | `brand_values` |
| `panel` | `#0f1114` | `ramp.graphite.100` | `brand_values` |
| `panel_raised` | `#1d2126` | `ramp.graphite.200` | `brand_values` |
| `border` | `#c7eeff`, alpha `0x2e` (unmultiplied) | `semantic.border` | `brand_values` |
| `text` | `#f3f5f6` | `core.text` | `brand_values`, `text_contrast` |
| `text_dim` | `#b8c0c4` | `core.muted` | `brand_values`, `text_contrast` |
| `accent` | `#3db3e6` | `ramp.ice.500` | `brand_values` |
| `accent_soft` | `#11506d` | `ramp.ice.800` | `layer_highlights_differ` |
| `canvas` | `#15181c` | `ramp.graphite.150` | `brand_values` |
| `sheet`, `sheet_shadow`, `grid_minor`, `grid_major`, `axis` | unchanged | none (FR-024) | `brand_values` |
| `selection` | `#2190c2` | `ramp.ice.600` | `canvas_geometry_looks_differ` |
| `constraint` | `#c16358` (unchanged) | none | `canvas_geometry_looks_differ` |
| `card` | `#15181c` | `ramp.graphite.150` | `brand_values` |
| `card_shadow` | black, alpha `140` | `elevation.2` | `brand_values` |
| `card_gap` | `8.0` (unchanged) | `space.2` | none |
| `card_radius` | `14` | `radius.lg` | `brand_values` |
| `widget_radius` (new) | `7` | `radius.md` | `brand_values` |
| `contextual` | `#ffb43d` | `semantic.warning` | `brand_values` |
| `projected` | `#8e62d6` (unchanged) | none | `canvas_geometry_looks_differ` |
| `lost` | `#ff3333` | `semantic.danger` | `canvas_geometry_looks_differ` |
| `candidate` | `#4fd58a` | `semantic.success` | `canvas_geometry_looks_differ` |
| `danger` (new) | `#ff3333` | `semantic.danger` | `brand_values` |
| `reference_fill` (new) | `#0b3346` | `ramp.ice.900` | `layer_highlights_differ` |
| `reference_edge` (new) | `#c7eeff` | `core.line` | `layer_highlights_differ` |
| `row_hover_fill` (new) | `#2a3037` | `ramp.graphite.300` | `layer_highlights_differ` |
| `row_hover_edge` (new) | `#5a646e` | `ramp.graphite.500` | `layer_highlights_differ` |

## Rules

- `danger` is only for destructive actions and warning marks (FR-023). Today no control uses it. The plan adds no new use; the token exists for the next destructive control.
- Canvas geometry looks: each pair of selection, constraint, projected, lost, candidate and construction (`#d68420`, sample style) has a Manhattan RGB distance above `90`. Smallest pair: constraint / construction, `110`.
- Layers panel fills: each pair of `panel`, `panel_raised`, `row_hover_fill`, `reference_fill` and `accent_soft` has a distance above `40`. Smallest pair: `panel_raised` / `row_hover_fill`, `45`.
- Edges: each pair of `reference_edge`, `row_hover_edge` and `accent` (preview bar) has a distance above `90`. Smallest pair: `reference_edge` / `accent`, `222`.
- Text contrast (WCAG ratio): `text_dim` on `accent_soft` is the lowest case at `4.76`. All text and fill pairs above are at least `4.5`.
- The axis arrows on the canvas keep their literal colours (CLAUDE.md exception).
