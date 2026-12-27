# Feature Specification: UI click-dummy

**Feature Branch**: `001-ui-click-dummy`
**Created**: 2026-12-10
**Status**: Implemented
**Input**: User description: "Create a UI layout with mocked/placeholder content for the first click-dummy: project tabs on top, a ribbon with workflow categories, layers on the left, properties on the right, the sketch plane on a grid in the centre, and a page control strip at the bottom. Look and feel leaning on SolidCraft."

**Changed by [specification 025](../025-page-tabs/spec.md)**, FR-001 and FR-011: the page tabs of FR-006 are on the layer panel. The bottom strip is the view bar.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Navigate the workspace (Priority: P1)
A user opens the app and sees two sample projects as tabs, switches between them, opens a new empty project and closes one.

**Why this priority**: The tabbed multi-project shell frames every other feature.
**Independent Test**: Launch, click tabs, `+` and `×`; the active project changes accordingly and the app never ends up with zero tabs.

**Acceptance Scenarios**:
1. **Given** the app started, **When** the user clicks "Logo study", **Then** its pages and layers are shown.
2. **Given** one tab open, **When** the user closes it, **Then** an empty "Untitled" project replaces it.

### User Story 2 - Inspect a sketch (Priority: P1)
The user sees a page with grid and sample geometry, pans and zooms, clicks an element and sees it highlighted, with its geometry, style and constraints in the properties panel and a dimension label on the canvas.

**Why this priority**: Validates the core sketching surface and the panel interplay.
**Independent Test**: Click the centre bore on "Mounting plate": layers list, canvas and properties all show it selected.

**Acceptance Scenarios**:
1. **Given** a page, **When** the user scrolls / pinches / middle-drags, **Then** the view pans and zooms around the cursor.
2. **Given** an item, **When** the user edits its radius in the properties panel, **Then** the canvas updates immediately.
3. **Given** a locked or hidden layer, **When** the user clicks its geometry, **Then** it is not selected.

### User Story 3 - Page strip and ribbon (Priority: P2)
The user switches and adds pages, changes zoom, grid spacing and snap toggles, and browses ribbon categories and tools (placeholders).

**Independent Test**: Add a page, switch to it (view fits), change grid to 10 mm, pick "Circle" in the ribbon (canvas hint says placeholder).

### Edge Cases
- Closing the last project tab; switching to a page with no items; zoom limits (0.05–400 pt/mm); grid too dense is not drawn.

## Requirements *(mandatory)*

### Functional Requirements
- **FR-001**: Top-most row shows one tab per open project, plus "new" and "close".
- **FR-002**: Ribbon shows categories Sketch, Constrain, Modify, Pattern, Arrange, Export; each has tool groups; one active tool.
- **FR-003**: Left panel lists layers (top = front) with visibility and lock toggles and their items with visibility toggles; clicking an item selects it.
- **FR-004**: Right panel shows page/project properties without selection, otherwise the item's name, editable geometry in project units, stroke/fill/construction style and constraints.
- **FR-005**: Centre shows the page sheet with a minor/major grid, origin axes, geometry, hover and selection highlight and a cosmetic dimension label.
- **FR-006**: Bottom strip has page tabs + add page, zoom −/%/+/Fit/100 %, grid toggle + spacing, snap toggles and cursor coordinates (snapped).
- **FR-007**: All content is placeholder data; tools other than Select do nothing.

### Key Entities
- **Project** (name, unit, pages) → **Page** (name, size mm, layers) → **Layer** (name, visible, locked, items) → **Item** (name, entity, style, constraints, visible, locked).

## Success Criteria *(mandatory)*
- **SC-001**: The app starts and shows all five layout regions on a 1440×900 window.
- **SC-002**: Selection is consistent across canvas, layers and properties.
- **SC-003**: `cargo clippy -D warnings` and `cargo test` pass.

## Assumptions
- Dark theme only; no persistence, undo, drawing, solver or export in this feature.

![Click-dummy](screenshot.png)
