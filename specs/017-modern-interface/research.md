# Research: Modern interface

The measurements come from a separate test program with egui 0.37.0 and the font files of this repository, on 2026-12-22.

## R1. Text position

**Decision**: Set `FontTweak::y_offset_factor` to 0.18 for Oxanium Regular and SemiBold in `theme::fonts`.

**Rationale**: The offset between the centre of the letter H and the centre of its row is:

| Factor | 11 pt, 2× | 13 pt, 2× | 14 pt, 2× | 18 pt, 2× | Range at 1× |
|---|---|---|---|---|---|
| 0 (current) | −1.75 | −2.25 | −2.75 | −3.50 | −3 to −2 |
| **0.18** | +0.25 | +0.25 | −0.25 | 0.00 | −1 to +1 |
| 0.22 | +0.75 | +0.75 | +0.25 | +0.50 | 0 to +1 |

At 1×, the renderer puts each glyph on a full pixel. No factor gives less than one pixel for all sizes. FR-007 now has this tolerance.

**Alternatives**: A change of the font file needs a new font name because of the OFL. A correction in each control is easy to forget.

**Open**: The fallback fonts keep their own position. The implementation examines a mixed line of text.

## R2. Styled controls

**Decision**: Set the edges, fills and heights in the egui style. Add `controls.rs` only for a selected checkbox, the main button, the value group and the drawn arrow.

**Rationale**: The egui style has one look for each interaction state. It has no different look for a selected checkbox or for a main button. `properties::checkbox` is already the one location for all checkboxes and moves into the new module.

**Alternatives**: A full set of own controls duplicates the keyboard and accessibility functions of egui.

## R3. Icon sizes

**Decision**: Give the size as a parameter to the paint and texture functions. Use the SVG and its pixel size as the cache key.

**Rationale**: The cache now has one size and deletes all textures when the size changes. With three sizes in one frame, it would make each texture again in each frame.

**Detail**: A change of the density or of the interface size makes new textures. The cache then deletes the textures of the old density.

## R4. Ribbon width

The width of the Sketch tab in points:

| Layout | All labels | Icons only | Available at 1440 | Available at 960 |
|---|---|---|---|---|
| Current | 1506 | 779 | 1290 | 810 |
| New sizes | 1582 | 903 | 1260 | 780 |

**Finding**: The current rule hides all labels if one label does not fit. Thus the default window of 1440 points shows no labels today, and also not with the new sizes. All labels need a window of approximately 1760 points.

**Decision of the user** (2026-12-22): Hide the labels from the right, one category at a time. At 1440 points, Draw and Modify then keep their labels. Constrain, Arrange and Insert show icons. This changes specification 002, FR-011, and FR-011 of this specification.

**Rejected**: Keep the current rule. Then the default window shows icons only.

**Correction during the implementation**: An icon button has 44 points, not 40, and the gap is 8 points, not 6. At 960 points, Draw shows its icons, and the other four categories become one button each.

At 960 points, the two alternatives are the same. Two or three categories at the right become one button each, one more than today.

## R5. Categories and pins

**Decision**: Do the migration in `RibbonState::from_prefs`. First, change the key `Align` to `Arrange`. Then find each pin that is not in its category, and use the current `pin` function to put it in the correct category.

**Rationale**: The current `promoted` function ignores an unknown label. Without the migration, a pin of Move goes away silently. The migration needs no version number, because a second run finds nothing.

**Limit**: A category shows 4 commands. If a moved pin is the fifth, the oldest pin goes away. This is the current rule of FR-006 in specification 002.

## R6. Icon source and licence

**Decision**: Use Phosphor Regular 2.1.1 where a clear icon exists. Draw the others. The [icon contract](contracts/icons.md) lists each command.

**Finding**: `LICENSE-BRAND` applies only to `assets/icons/scene-tree/arc.svg`. `AGENTS.md` requires a user decision when an icon set is added.

**Decision of the user** (2026-12-22): The new drawings get the brand licence of `arc.svg`. `LICENSE-BRAND` then lists `assets/icons/commands/`. Other products need permission to use them.

**Rejected**: MIT OR Apache-2.0, the same as the code.

The letters in the DXF and DWG icons must be lines. The rasterizer has no fonts.

## R7. Icons in the catalogue

**Decision**: Each command keeps its field `icon`, but the value becomes the name of the drawing. A test makes sure that each name exists and that no name occurs two times in a workspace.

**Change during the implementation**: The field contains the SVG itself through the macro `icon!`. Thus the compiler finds a missing file, and a table of names is not necessary. A test compares each command with `contracts/icons.md`.

**Rationale**: The label match in `Role::for_command` would grow from 12 to 83 rows, far from the command. With the field, one row contains all data of a command. `Role` stays for the panels.

## R8. Interface size

**Decision**: Use `Context::set_zoom_factor`. Save the selected size as one number in the application preferences. Set `zoom_with_keyboard` to false, and give its three keys to the View menu.

**Finding**: egui already changes the size with `Cmd/Ctrl` and `+`, `−` or `0`, from 20 % to 500 %. This function has no menu entry today. The menu commands use the same keys, thus FR-020 stays valid. The range becomes 80 % to 200 % in steps of 10 %.

**Fit**: The used size is the smaller of the selected size and the largest step that gives 960 × 600 points. The application keeps the selected size. If the window grows, the size returns. Larger Interface is disabled when the next step does not fit.

**Alternative**: The egui memory already saves the size. But it would save the reduced size of a small window.

## R9. Contrast

**Decision**: Extend the current contrast tests in `theme.rs` to all new roles.

| Role | Contrast on the card | Limit |
|---|---|---|
| Control edge `#808A93` | 5.1:1 | 3:1 |
| Separator `#C7EEFF66` | 3.3:1 | 3:1 |
| Modify, Arrange, Insert | 14.0, 6.0, 6.8:1 | 4.5:1 |
