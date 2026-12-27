# Feature Specification: Modern interface

**Feature Branch**: `017-modern-interface`

**Created**: 2026-12-22

**Status**: Implemented. The user approved this specification with the interface size on 2026-12-22.

**Changed by [specification 020](../020-layer-tree-guides/spec.md)**, FR-005 to FR-008 and FR-011: each level of the layer tree has an indent of 12 points. The count is plain text beside the eye. The count pill does not exist. This changes FR-009 and FR-012.

**Changed by [specification 021](../021-layer-tree-editing/spec.md)**, FR-024: the edge of the Layers card has a hit area of 12 points. This is an exception to FR-009.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Input**: User description (2026-12-22), with two screenshots of the Exporting workspace:

> We need to work on the overall look and feel of SketchCraft
>
> Issues:
> - Icons are too small
> - margins wrong, or non existent. Everything is cramped or misplaced
> - poor overall contrast, checkboxes nearly invisible, separator lines, e.g. between the tabs and categories, nearly invisible
> - small interaction boxes on high dpi screens.
> - the corp design rules are not carried out over the entire application
>
> Goal: Make the UI more modern and according to the color and style rules of my corperation. Plus: Propose better solutions, graphics, icons, etc. which can be incorporated into the application and the SecondBrain information.

A second description (2026-12-22):

> Also propose identifying colors for "Modify", "Align", and "Insert". In an earlier UI work I asked for colors that make components of the app easier distinguishable and recognizable. Current components like geometry, constraints, layers, groups, utilities, etc. already have those identity colors. If necessary, recategorize the list of components (e.g. the modify section might be a container for more utility categorized elements).

**Decisions of the user** (2026-12-22):

- Modify is lime, Arrange is indigo and Insert is copper.
- The Sketch tab has the categories Draw, Modify, Constrain, Arrange and Insert. Six commands get a new location.
- The class colour shows on the category marks and on the ribbon icons.
- The application gets a new name after this feature. The user selects the name at the start of specification 018.
- The labels of the ribbon go away from the right, one category at a time.
- The new icon drawings get the brand licence.

**Design source**: Corporate Design 01.5 in the Second Brain (`10 Attachments/Corporate Design 01.5.html`). The approval of this specification also approves it.

## Findings in the current interface

The contrast values use the WCAG formula and the tokens in `crates/ui-egui/src/theme.rs`.

| Issue | Finding |
|---|---|
| Small icons | All icons have a size of 16 points. The ribbon icons of Vitrine have 24 points. |
| Unclear icons | Most commands show a text character. Its size and position depend on the font. |
| Misplaced text | The Oxanium file has a line gap of 25 %. The text layout puts this gap below the text. Capital letters are thus 2.3 points too high at 13 points. This occurs in each control. |
| Cramped layout | The cards have a padding of 8 points. Lists have 4 points between two rows. Section labels have 9 points, but the smallest corporate size is 11 points. |
| Invisible checkbox | An empty checkbox has a contrast of 1.1:1 to the card and no edge. |
| Weak separators | A separator has a contrast of 1.7:1 to the card. |
| No card edge | The card and the canvas have the same colour (`#15181C`). Specification 013 requires the corporate border on a card, but the card has no border. |
| Small targets | An icon button measures 22 × 20 points. WCAG 2.2, criterion 2.5.8, requires 24 × 24 or sufficient space. |
| Buttons without a shape | Export, Cancel and the number fields look like plain text. |

## User Scenarios & Testing *(mandatory)*

### User Story 1 - See each control (Priority: P1)

A maker opens the SVG export. The maker sees each checkbox, field, button and separator immediately, and identifies the main action.

**Why this priority**: A user cannot use a control that is not visible. This story also corrects the text position in all controls.

**Independent Test**: Open Flange 01. Compare the Properties panel, the SVG export, the page strip and a menu with revision 01.5.

**Acceptance Scenarios**:

1. **Given** the SVG export, **When** an option is off, **Then** its checkbox shows an edge with a contrast of 3:1 or more.
2. **Given** an option that is on, **When** the user compares it with an option that is off, **Then** the fill and the check mark show the difference, also in monochrome.
3. **Given** a panel with an action, **When** it shows, **Then** exactly one button has the main look. The other buttons have an edge.
4. **Given** the ribbon, **When** two categories are adjacent, **Then** a visible separator is between them.
5. **Given** a button, a tab or a field, **When** it shows text, **Then** the capital letters are in the vertical centre.
6. **Given** a card on the canvas, **When** it shows, **Then** its fill and its edge separate it from the canvas.

---

### User Story 2 - Hit each control easily (Priority: P1)

A maker works on a high-density screen. The maker hits each icon, row and option at the first attempt, and the groups have clear space between them.

**Why this priority**: The sizes apply to each action in the application.

**Independent Test**: Measure the hit areas and the distances at 960 × 600 and 1440 × 900 points, at 1× and 2×.

**Acceptance Scenarios**:

1. **Given** any control in the window, **When** the pointer is in its hit area, **Then** the hit area has the minimum size in FR-009.
2. **Given** a checkbox, **When** the user clicks its label or the space between, **Then** the option changes.
3. **Given** a side card, **When** it shows two sections, **Then** a separator and 16 points of space are between them.
4. **Given** a window of 960 × 600 points, **When** the ribbon has no space for all labels, **Then** the reduction rules of FR-011 apply and no control overlaps another control.
5. **Given** the layers panel, **When** the user drags a row, **Then** the drag and drop rules stay the same.

---

### User Story 3 - Identify commands from their icons (Priority: P2)

A maker finds Tangent, Offset or DXF from the icon. All icons have the same line width, the same size and the same style.

**Why this priority**: The icons have the largest effect on the modern look. The controls must be visible first.

**Independent Test**: Open each category menu in the two workspaces. Compare each icon with the icon set in revision 01.5.

**Acceptance Scenarios**:

1. **Given** the ribbon, a category menu, the search or the workspace button, **When** a command or a workspace shows, **Then** it shows a drawn icon and no text character.
2. **Given** two different commands, **When** they show in the same workspace, **Then** their icons are different.
3. **Given** a command that comes later, **When** it shows, **Then** its icon has the class colour with less strength, and its label is grey.
4. **Given** the page strip, **When** it shows Zoom, Fit, Grid and Snap, **Then** these controls show drawn icons.
5. **Given** the Sketch tab, **When** it shows, **Then** each of its five categories has a mark and icons in its class colour.
6. **Given** a tool that is active, **When** it shows, **Then** its state colour replaces the class colour.
7. **Given** a user who wants to move an element, **When** the user opens Arrange, **Then** Move is in the ribbon and Rotate, Scale and Copy are in the menu.

---

### User Story 4 - Change the interface size (Priority: P3)

A maker with a large or dense screen makes the complete interface larger or smaller.

**Why this priority**: The new sizes solve the reported problem. This story helps with unusual screens and with low vision.

**Independent Test**: Set each size. Close and open the application. Export the same page before and after.

**Acceptance Scenarios**:

1. **Given** the View menu, **When** the user selects Larger Interface, Smaller Interface or Standard Interface Size, **Then** all text, icons and controls change together.
2. **Given** a changed size, **When** the user opens the application again, **Then** the size is the same.
3. **Given** a changed size, **When** the user exports a page, **Then** the file is the same as before.

### Edge Cases

- If a layer name is too long for its row, the name is cut. The controls stay visible.
- If a window is too low for a side card, the card content scrolls.
- If a font is missing a character, the fallback character stays on the same baseline.
- If a selected row is also under the pointer, the selection look has priority.
- If an interface size makes the window too small for the layout, the application uses the largest size that fits.

## Requirements *(mandatory)*

### Functional Requirements

**Contrast and corporate design (Story 1)**

- **FR-001**: Each checkbox, field, list button and secondary button must have an edge with a contrast of 3:1 or more to its card.
- **FR-002**: Each separator must have a contrast of 3:1 or more to its card.
- **FR-003**: The area around the sheet must use the corporate viewport background. Each card must have the corporate border.
- **FR-004**: A selected checkbox must have an ice blue fill and a dark check mark.
- **FR-005**: A panel must have a maximum of one main button. It has an ice blue fill and dark text. Brand red stays for destructive actions and warnings (specification 013, FR-023).
- **FR-006**: Two or more exclusive values must show in one frame, so that they look like one setting.
- **FR-007**: Capital letters must be in the vertical centre of each one-line control, with a tolerance of 0.5 points at 2× and one pixel at 1×. The text renderer puts each glyph on a full pixel at 1×.
- **FR-008**: All interface parts must use the values in the tables below. Menus, popups, dialogs, tooltips and search results are included.

**Size and space (Story 2)**

- **FR-009**: Each hit area must measure 28 × 28 points or more. Three controls have an exception: the count pill (22 points high), the row grip (22 points wide) and the scroll bar (10 points wide, the wheel has the same function).
- **FR-010**: The sizes and distances must agree with the size table.
- **FR-011**: The window must stay usable at 960 × 600 points. If the ribbon does not have space for all labels, it must hide them from the right, one category at a time. Only then does it change categories into single buttons. This changes specification 002, FR-011. If the page strip does not have space, it must hide the word "Pages" and the labels of Grid, Snap grid and Snap points. Then only the pages scroll (`docs/defects/page-strip-overlap.md`).
- **FR-012** (extended after the user test on 2026-12-22): Each level of the layer tree must keep the indentation of 4 points (specification 015, FR-013). A row must agree with the study of revision 01.5: the count pill is at the right end beside the grip, the visibility and lock controls have no gap, and the row has round corners. A long name must become shorter before the pill moves. A group name is upright. The tooltip of an element shows its type.

**Icons (Story 3)**

- **FR-013**: Each command and each workspace of the catalogue must have a drawn icon. No text character stays as an icon.
- **FR-014**: An icon must come from Phosphor Regular if a clear one exists. If not, it must be a new drawing on the same 256-unit grid, with a 16-unit line and round ends.
- **FR-015**: Menus and selection lists must use a drawn arrow in place of the character `▾`.
- **FR-016**: The licence records must include each new icon. `LICENSE-BRAND` must include the new drawings.

**Class colours and categories (Story 3)**

- **FR-021**: The class colours in the table below must apply to the category marks and to the ribbon icons. The labels keep the text colour. This changes specification 014, FR-001 and FR-004.
- **FR-022** (changed after the user test on 2026-12-22): The active state must have priority over the class colour. The icon of a "Coming later" command must have its class colour at 65 % strength, and its label must be grey. A disabled command must keep its class colour with the fade of all disabled controls.
- **FR-023**: Icons in a category menu must have the class colour of their category. Icons in the search results must have it also.
- **FR-024**: Align must get the name Arrange. Move, Rotate, Scale and Copy must go from Modify to Arrange. Reference Image and Import Drawing must go from Draw to Insert. This changes specification 002, FR-004 and FR-029.
- **FR-025**: The promoted commands of Arrange must be Move, Mirror, Linear Pattern and Circular Pattern. The command Align goes into the menu, below the heading Position, with Distribute and Place Next To.
- **FR-026**: The catalogue code and the catalogue contract of specification 002 must change in the same commit.
- **FR-027**: The search must find Move, Rotate, Scale, Copy, Reference Image and Import Drawing at the new location. A saved pin must stay with its command.
- **FR-028**: The categories of the Exporting workspace must keep the standard icon colour. They have no class.

**Interface size (Story 4)**

- **FR-017**: The View menu must have the three commands of Story 4. The range is 80 % to 200 %.
- **FR-018**: The application must keep the interface size after a restart. The project file must not contain it.

**No change**

- **FR-019**: The sheet, the document colours, the export output, the five approved class colours, the selection glow and the fonts must stay the same.
- **FR-020**: Keyboard commands and accessible names must stay the same. Only the locations in FR-024 and FR-025 change.

### Colour roles

| Role | Current | Proposed | Corporate token |
|---|---|---|---|
| Area around the sheet | `#15181C` | `#05070A` | `color.viewport.background` |
| Card | `#15181C`, no edge | `#15181C`, edge `#C7EEFF2E` | `color.core.surface`, `color.semantic.border` |
| Separator | `#C7EEFF2E` (1.7:1) | `#C7EEFF66` (3.3:1) | **new**: `color.semantic.border-strong` |
| Control edge | none | `#808A93` (5.1:1) | **new role**: `color.semantic.border-control`, value of `graphite.600` |
| Field fill | `#05070A` or none | `#05070A` | `color.core.bg` |
| Main button | none | `#9FE0FF`, text `#05070A` | `ice.300` |
| Label of a command that comes later | 4.3:1 | `#808A93` (5.1:1) | `graphite.600` |

### Class colours

| Class | Location in the ribbon | Colour | Contrast on the card |
|---|---|---|---|
| Geometry | Draw | `#9FE0FF` | approved |
| **Modify** (new) | Modify: changes the shape | `#D2F24A` | 14.0:1 |
| Constraint | Constrain | `#FF90CF` | approved |
| **Arrange** (new) | Arrange: changes the position or repeats elements | `#7D8DF9` | 6.0:1 |
| **Insert** (new) | Insert: brings content into the sketch | `#C99478` | 6.8:1 |
| Utility | Measure, Check: examines the sketch | `#56E2CE` | approved |

### Sizes

| Item | Current (points) | Proposed (points) |
|---|---|---|
| Ribbon icon | 16 | 24 |
| Workspace icon | 16 | 32 |
| Panel, menu and strip icon | 16 | 18 |
| Ribbon button with label | 58 × 44 | 60 × 60 or wider |
| Ribbon button without label | 34 × 44 | 44 × 60 |
| Icon button | 22 × 20 | 28 × 28 |
| Checkbox | 14 | 18, row height 30 |
| Field and secondary button | 20 high | 30 to 32 high |
| Layer row | 26 high | 32 high |
| Section label | 9 | 11 |
| Card padding, gap between cards | 8 | 12 |
| Space before a section | 4 | 16 |
| Menu bar, tab bar, page strip | 24, 34, 36 | 32, 40, 48 |

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: All control edges and separators have a contrast of 3:1 or more. All text of enabled controls has 4.5:1 or more.
- **SC-002**: All hit areas have the size in FR-009 at 1× and 2×.
- **SC-003**: The catalogue has no command and no workspace without a drawn icon.
- **SC-004**: At 960 × 600 and 1440 × 900 points, no control overlaps another control and no control is outside the window.
- **SC-005**: The export of Flange 01 is identical before and after this feature.
- **SC-006**: The user compares six Flange 01 screenshots with revision 01.5 and accepts them.
- **SC-007**: Each command of the Sketch tab has one location, and the catalogue tests pass.

## Assumptions

- The preview shows the target look. Small differences from the text renderer of the application are acceptable.
- After the approval, the corporate token file gets the two new border roles and the three new class colours first. Then SketchCraft copies the values.
- Vitrine stays the same in this feature. The new roles are also available to Vitrine later.
- The feature adds no light theme and no motion.
- Specification 018 will change the name and the mark. This feature does not change the name and adds no mark.
- Use [Flange 01](../../assets/samples/README.md) for the plan, the previews, the review and the tests.
