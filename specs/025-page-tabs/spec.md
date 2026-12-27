# Feature Specification: Page tabs on the layer panel and clear snap icons

**Feature Branch**: `025-page-tabs`

**Created**: 2026-12-27

**Status**: Implemented. The user approved this specification and the merge on 2026-12-27.

**Changed by [specification 027](../027-page-tab-scroll-buttons/spec.md)** (FR-004, FR-005c and FR-006). If the tabs do not fit, Scroll back and Scroll forward show at the ends of the tabs (FR-001). The page list button and Add page always show at the right end, in this sequence (FR-011). A click on a page tab selects its page. A second click or Enter starts Rename. Command+Backspace opens the question to delete the selected page (FR-015 to FR-020).

**Input**: User description (2026-12-27):

> 1. The page list is not optimal. I would rather use a more visual and process driven approach: We have projects at the very top as tabs. We have layers underneath in the layer tree. Pages should sit in-between to symbolize the hierarchy of the file structure. Perhaps the page selector should be a tab or scroller on top of the layer panel so that the user sees that those layers belong to that page.
> 2. When the snap buttons shrink to the icons only version, it is hard to tell which magnet glyph does what. A grid and a point should be part of the snapping icon. This way the larger versions can be omitted entirely.

## Clarifications

### Session 2026-12-27

- Q: Where do the pages go? → A: Page tabs on the top edge of the layer panel. The active tab joins the panel ([study](evidence/study-page-place-a1.webp), option A).
- Q: Which snap icons? → A: A magnet above its target: a grid or a point ([study](evidence/study-snap-icons-a1.webp), option 1).

- Q: (User test) How does the user delete a page? → A: With an X on its tab, as on a project tab. A question confirms the deletion. The menu entry must look like a button.
- Q: (User test) Where is Add page? → A: Directly beside the last page tab, as for the project tabs.
- Q: (User test) How does the user add sketches and groups? → A: The title row of the layer panel has a sketch symbol with a plus and a group symbol with a plus.

- Q: (Second user test) Is an X on each page tab correct? → A: No. The user changes pages often, so a click on the X by accident is too probable. A downward arrow opens a menu with Rename and Delete.
- Q: (Second user test) How must the entries of a context menu look? → A: Like buttons, also Rename for groups, sketches and elements.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds two terms:

- A **page tab** is the tab of one page on the top edge of the layer panel.
- The **view bar** is the card at the bottom with the zoom, the grid, the snap settings and the coordinates. Its earlier name is page strip. The pages are not in it any more.

## User Scenarios & Testing

### User Story 1 - See and change the page above its layers (Priority: P1)

The user reads the structure of the file from top to bottom: project, page, layers. The user changes the page directly above the layer tree.

**Why this priority**: This is the main request of the user.

**Independent Test**: Open Structure sample. Click each page tab and compare the layer tree and the canvas.

**Acceptance Scenarios**:

1. **Given** a project with three pages, **When** the user looks at the layer panel, **Then** three page tabs are on its top edge, and the active tab and the panel are one surface.
2. **Given** the page tabs, **When** the user clicks a different tab, **Then** the layer tree and the canvas show this page, and its tab joins the panel.
3. **Given** the page tabs, **When** the user clicks Add page, **Then** a new page is active and its tab is visible.
4. **Given** two or more pages, **When** the user selects Delete in the menu of a tab, **Then** a question asks for a confirmation. Delete removes the page, and Undo brings it back. Cancel and Esc change nothing.
4a. **Given** a page tab, **When** the user selects Rename in its menu, **Then** the name on the tab becomes a text field with the full text selected. Enter accepts the name, and Esc restores the old name.
5. **Given** a project with one page, **When** the user looks at the layer panel, **Then** its one page tab and Add page show.

### User Story 2 - Find a page in a project with many pages (Priority: P2)

**Independent Test**: Add pages until there are 30. Go to page 1, page 15 and page 30 in a window of 960 × 600 points.

**Acceptance Scenarios**:

1. **Given** more tabs than the panel can show, **When** the pointer is on the tabs and the user scrolls, **Then** only the tabs move. Add page and the page list button stay visible.
2. **Given** more tabs than the panel can show, **When** the user clicks the page list button, **Then** a list shows all pages, with a mark at the active page. A click on a name shows this page.
3. **Given** a change of the active page from any place, for example the page list or a command, **When** the page shows, **Then** its tab scrolls into view.
4. **Given** sufficient space for all tabs, **When** the user looks at the tabs, **Then** the page list button does not show.

### User Story 3 - Know each snap setting from its icon (Priority: P1)

**Independent Test**: Show the two snap buttons without a label to a person who does not know them. The person says which one is for the grid.

**Acceptance Scenarios**:

1. **Given** the view bar, **When** the user looks at the snap buttons, **Then** one icon shows a magnet above a grid and one shows a magnet above a point.
2. **Given** each window width, **When** the user looks at Grid, Snap grid and Snap points, **Then** they show only their icons. A tooltip gives the name.
3. **Given** a window of 960 × 600 points, **When** the pointer moves on the canvas, **Then** no control and no coordinate in the view bar overlaps.

### Edge Cases

- **Long page name**: the tab shows a shorter name with "…" at its end. The tooltip gives the full name.
- **Page without a name**: the tab shows "Page" with its number, so that the user can click it.
- **Active Project tool**: the tabs of the other pages are disabled with the present reason. The list shows the same.
- **Active Insert from Sketch tool**: the user can change the page, but cannot add or delete one, as today.
- **Only one page**: Delete is disabled with the present reason.
- **Narrow layer panel** (240 points): one full tab, the page list button and Add page always have space.
- **Closed or very short layer panel**: the tabs keep their height. The tree gets the remaining space.
- **Undo of an added or deleted page**: the tabs follow the project at once.

## Requirements

### Functional Requirements

**Page tabs**

- **FR-001**: The layer panel MUST have one tab for each page on its top edge, in the sequence of the pages. The view bar MUST NOT show pages.
- **FR-002**: The active tab MUST have the same fill as the panel, without a line between them. It MUST have the ice blue line of the active project tab. The other tabs MUST have a quiet look. The state MUST NOT depend on the colour alone.
- **FR-003**: The page tabs MUST look like a lower level than the project tabs: they MUST be smaller and only as wide as the layer panel.
- **FR-004**: A click on a tab MUST show its page. Tab, Enter and Space MUST also operate the tabs.
- **FR-005**: Add page, Delete and the reasons for a disabled command MUST keep their present rules (specification 004, FR-038 and FR-070).
- **FR-005a**: Each tab MUST have a downward arrow at its right end. It MUST open a menu with Rename and Delete for this page. A right-click on the tab MUST open the same menu. The menu MUST NOT change the active page.
- **FR-005e**: Rename MUST replace the name on the tab with a text field, with the rules of specification 021, FR-018 and FR-020. The Name field in the properties panel MUST follow the same rules, so a page cannot lose its name.
- **FR-005b**: Each deletion of a page (the menu of the tab, Delete Current Page) MUST open a question with the page name, Delete and Cancel.
- **FR-005c**: Add page MUST be directly beside the last tab. If the tabs scroll, the page list button and Add page MUST be at the right end.
- **FR-005d**: Each entry of the context menus of a page tab, the layer tree and the canvas MUST have a visible button frame. Rename and Delete MUST have a symbol.
- **FR-006**: If the tabs do not have sufficient space, they MUST scroll. A page list button with a list symbol MUST then show. Its list MUST contain all pages and scroll if it is too high.
- **FR-007**: The tab of the active page MUST scroll into view after each change of the page and of the panel width.
- **FR-008**: A page name MUST NOT make a tab wider than 160 points or wider than the space between the edge and the buttons.
- **FR-009**: The layer panel MUST keep its present functions, its width limits and its edge. The tabs MUST move with the width of the panel.

**Title row of the layer panel**

- **FR-009a**: The title row MUST have two buttons: Add sketch with the sketch symbol and a plus, and Add group with the group symbol and a plus. Each symbol MUST have its class colour.
- **FR-009b**: Add group MUST add an empty group in front of the other rows, with the first free name "Group N", as one step. The user MUST be able to drag sketches into it.

**View bar**

- **FR-010**: Snap grid and Snap points MUST have two new icons: a magnet above a grid and a magnet above a point. The drawings MUST use the 256-unit grid with a 16-unit line and round ends.
- **FR-011**: Grid, Snap grid and Snap points MUST show only an icon at each window width. Each one MUST have a tooltip and an accessible name with its label.
- **FR-012**: At 960 × 600 points, no control and no coordinate MUST overlap a different one, and no control MUST be outside the window.

**Terms**

- **FR-013**: The glossary and the Glossary window MUST contain the terms page tab and view bar.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 001 | FR-006, page tabs in the bottom strip | FR-001 moves them to the layer panel |
| 004 | FR-038, page tab in the page strip | The menu stays; the tab is on the layer panel |
| 022 | FR-019, no question for the deletion of a page | FR-005b asks a question. Undo stays the way back. The other deletions do not change. |
| 017 | FR-011, rule of 2026-12-27 for the page strip | FR-006 and FR-011 replace it |

The temporary correction on the branch `fix-page-strip-overlap` becomes a part of this feature. Its test for the overlap stays.

## Success Criteria

- **SC-001**: The user goes to each visible page with one click, and to each other page with two clicks.
- **SC-002**: At 960 × 600 and 1440 × 900 points, with 1, 3 and 30 pages, no control overlaps a different control and no control is outside the window.
- **SC-003**: At 960 × 600 points, the layer tree loses a maximum of 36 points of height.
- **SC-004**: Without a label or a tooltip, the user can tell Snap grid and Snap points apart at 18 points, at 1× and 2×.

## Assumptions

- The project file does not change.
- The name, the width and the height of a page stay in the properties panel.
- The function of Snap points does not change. It stays a placeholder.
- The two icons are original drawings in `assets/icons/commands/`. Part 2 of `LICENSE-BRAND` covers all files of this folder.
- These items are out of scope: pictures of the pages, a new sequence of the pages by drag, and a copy of a page.
