# Feature Specification: Reorder layer tree items

**Feature Branch**: `011-reorder-layer-tree`

**Created**: 2026-12-16

**Status**: Implemented. The user approved this specification on 2026-12-16 and approved the disclosure and border refinement on 2026-12-17.

**Changed by [specification 019](../019-sketch-profiles/spec.md)**, FR-030 to FR-032: a profile has a row with its elements below it. The grip of an element row inside a profile is disabled. This changes FR-008 and FR-013.

**Changed by [specification 020](../020-layer-tree-guides/spec.md)**, FR-001 to FR-013: guide lines connect an open parent with its children. The grip is first in the row, and the eye is last. A click on the row replaces the disclosure pill and the double-click. The drop depth follows the horizontal movement. This changes FR-002, FR-007 and FR-008.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: a "layer" of this specification has the name "sketch" now.

**Changed by [specification 032](../032-move-between-sketches/spec.md)**

An element grip can move a selection between unlocked sketches of one page.
A composed profile also accepts a drop. A group and the page root do not accept elements.
This changes FR-008, FR-013, story 4 and SC-005.

**Input**: User description: "Reordering layers, i.e. moving groups, sketches, geometry features through (up and down) the layer tree. Groups move their entire subtrees with them, even outside its parents, becoming siblings of their parents, or children of former siblings. Sketches can move in or our groups, taking all their geometry with them. Geometry can be reordered within a sketch. UI changes needed: 1. Do not use the generic tree symbols, like lines, and sideways, or downways pointing chevrons. Draw a rectangular box container around each tree item. 2. A level is indicated by a broader border on the left. Root level has no thick boarder on the left, 1. level has a boarder of x. 2. level has 2x. 3. level has 3x and so forth. A collapsed group has a thicker border on the bottom. The thickness is determined by the count of 1. level children. 3. Each item's rectangular box container stretches all the way to the right of the layers panel. 4. On the far right (trailing side) introduce a grab area where the user can start the reordering action. Action: The user can point, click, and hold the grab area and move the item with its children (no need to expand the children if not already expanded) anywhere under the root level. A mouse release action places the grabbed item to its new place. An ESC button hit cancels the moving action. The new position is reviewed by a horizontal bar in a highlight color. As soon as the action is complete, the scene redraws respecting the new layer tree."

## User Scenarios & Testing

### User Story 1 - Inspect hierarchy depth and collapsed items in box containers (Priority: P1)

The user wants to read the hierarchy of groups, layers and geometry items from rectangular box containers without generic tree lines or chevrons.

**Why this priority**: Every visible row in the Layers panel uses this container layout. The user needs clear visual cues for hierarchy depth, collapsed group or layer content and disclosure before any move action starts.

**Independent Test**: Open a page with root layers, nested groups at three depths and geometry in one layer. Test the `+k` and `−` pills, a collapsed bottom border click and a label double-click, then inspect each border.

**Acceptance Scenarios**:

1. Every visible group, layer and listed geometry item appears inside a rectangular box container. Each box container reaches the right edge of the Layers panel.
2. The Layers panel displays no tree connector lines and no sideways or downward chevron symbols.
3. At root depth `0`, a box container has `0` extra left border thickness beyond its standard thin border. At any depth `d >= 1`, the left border thickness equals `d * x` in high contrast against thin box edges. Depths `1`, `2` and `3` therefore use `1 * x`, `2 * x` and `3 * x`. Amended by spec 013 FR-001: the root depth also has a depth border; the width is `(d + 1) * x`.
4. When a group or layer is collapsed and has `k >= 1` direct children, its bottom border uses high contrast and width `2 + min(k, 8)` points. A single click on that thick bottom border opens the collapsed group or layer. When a group or layer is open or empty, its bottom border uses the standard `1`-point thin width.
5. Every group or layer with `k >= 1` direct children shows a bordered disclosure pill button (`+k` when collapsed, `−` when open). A single click on the pill toggles disclosure without a change to the active sketch or layer selection. A double-click on the label area of a group or layer also toggles its open or collapsed state.
6. A single click on a layer label activates its sketch, and a modifier click toggles multi-layer selection. Every reorderable box container displays a grab area at its right edge, distinct from row controls, icons and pills.

---

### User Story 2 - Move groups with their subtrees across the page tree (Priority: P1)

The user wants to move a group and its entire subtree up, down, into other groups or out to outer levels.

**Why this priority**: Complex technical work organizes sketches into nested groups. Users must restructure group branches without manual recreation of groups or layers.

**Independent Test**: Create two root groups where the first group holds a nested child group and a layer. Drag the nested group by its grab area to the page root, then into the second root group.

**Acceptance Scenarios**:

1. When the user points to a group grab area, holds the primary mouse button and moves the pointer, a move action starts. A collapsed group moves with all its descendants and does not require prior expansion.
2. While the move action is active, a horizontal preview bar in a highlight colour marks the target slot and target depth.
3. When the user releases the mouse button at a valid outer slot, the group moves there with its full subtree. The moved group can become a sibling of its former parent or a root item.
4. When the user releases the mouse button into another group, the moved group becomes a direct child of that target group. All child depths and left borders update to match the new hierarchy.
5. If the user moves the pointer over the grabbed group itself or one of its descendants, the panel refuses placement inside that subtree.
6. When the user presses `Esc` before mouse release, the move action cancels and the layer tree and canvas remain unchanged. When a valid move completes, the canvas redraws at once in the new draw order.

---

### User Story 3 - Move layers in and out of groups and reorder sketches (Priority: P1)

The user wants to move a layer and its complete sketch between groups, out to the page root or up and down among siblings.

**Why this priority**: Layer sequence controls front-to-back overlap on the canvas, and group membership organizes related sketches.

**Independent Test**: Use a page with an active sketch that has projected geometry and two visible layers that cross each other. Drag one layer into a collapsed group, then drag it to the top of the page root.

**Acceptance Scenarios**:

1. When the user drags a layer grab area and releases at a new valid slot, the layer moves with its entire sketch. All sketch geometry, constraints and projections stay intact.
2. The moved layer can enter an open or collapsed group, leave a group to reach an outer level or change order among siblings.
3. The move preserves the layer visibility state, the layer lock state and the active sketch status. All page projections to or from that sketch continue to resolve.
4. After mouse release, the canvas redraws at once so higher visible layers in the tree draw in front of lower visible layers.

---

### User Story 4 - Reorder geometry items inside a sketch (Priority: P2)

The user wants to reorder listed geometry items up and down inside one open layer so intra-sketch list order and canvas overlap match.

**Why this priority**: Users need control over the list sequence and front-to-back draw order of elements inside a single sketch without movement across sketch boundaries.

**Independent Test**: Expand a layer that contains three listed geometry items. Drag the bottom geometry item to the top of that layer, then drag it toward another layer.

**Acceptance Scenarios**:

1. When a layer at depth `d` is open, each listed geometry item shows a box container with left border thickness `(d + 1) * x`. Each geometry box container reaches the right edge of the Layers panel and shows a right-side grab area.
2. When the user drags a geometry grab area, the preview bar appears only at candidate slots inside that same parent layer.
3. If the pointer moves over another layer, a group or the page root, the panel offers no drop target outside the parent layer.
4. When the user releases the mouse button at a new slot in the same layer, the geometry list and canvas redraw at once. The top geometry item in the list draws in front of lower items in that sketch, and all constraints and projections stay valid.

---

### Edge Cases

- If the user releases an item at its original slot and parent, no project change occurs and the project modification state does not change.
- If the user presses `Esc` before mouse release, the preview bar disappears and the move action stops with zero changes.
- When the user moves the last child out of a group, the empty group shows no disclosure pill and uses the `1`-point bottom border.
- An empty layer with `0` listed items shows its `0` item count with no disclosure pill and uses the `1`-point bottom border.
- When the user drops an item into a collapsed group, the item enters that group and the `+k` pill and bottom border update at once.
- If a collapsed group or layer exceeds the child-count cap (`8`), its bottom border stops at `10` points while `+k` shows the full count.
- While an active tool locks layer tree edits, all grab areas are disabled, show the active-tool lock tooltip and refuse move actions.
- If a layer or an ancestor group is locked, the user can still reorder the layer or group in the tree. Geometry grab areas inside that locked sketch remain disabled until the user unlocks the path.
- If multiple layers are selected when the user starts a grab-area drag, the application clears the multi-selection and moves only the single grabbed item.
- If the held pointer drifts horizontally outside the Layers panel, vertical slot preview continues until the user releases the button or presses `Esc`.

## Requirements

### Functional Requirements

- **FR-001**: The Layers panel must draw a rectangular box container around every visible group, layer and listed geometry item. Each box container must stretch to the right edge of the Layers panel.
- **FR-002**: The Layers panel must not draw generic tree connector lines or sideways and downward chevron disclosure symbols.
- **FR-003**: Each box container must retain the item's current controls and labels inside the box:
  - Type icon and item name label, with a disclosure hint in the hover tooltip when non-empty
  - Visibility toggle control
  - Lock toggle control on groups and layers
  - Bordered `+k` or `−` disclosure pill button on groups and layers with `k >= 1` direct children
  - Dim item count on open or empty layers, and geometry type label on geometry items
- **FR-004**: The left border thickness of each box container must show its hierarchy depth `d` below the page root (`d = 0` at root level). At depth `0`, the container must have `0` extra left border thickness beyond the standard `1`-point thin border. At depth `d >= 1`, the left border thickness must equal `d * x` in high contrast against the thin edges. Amended by spec 013 FR-001: the root depth also has a depth border; the width is `(d + 1) * x`.
- **FR-005**: When a group or layer is collapsed and holds `k >= 1` direct children, draw a high-contrast bottom border of `2 + min(k, 8)` points. That `3`-to-`10`-point border must brighten on hover, show a hand cursor with tooltip `"Show contents"` and open the node on single click.
- **FR-006**: When a group or layer is open or holds `0` direct children, its box container must draw the standard `1`-point thin bottom border. Geometry box containers must always draw the standard `1`-point thin bottom border.
- **FR-007**: Every group or layer with `k >= 1` direct children must display a single-click bordered disclosure pill button with zero chevron symbols. When collapsed, the pill must display `+` and `k` (`+k`) with tooltip `"Show contents"`. When open, the pill must display `−` with tooltip `"Hide contents"`; open layers also show their dim count `k`, and empty nodes omit the pill. A single click on the pill must toggle disclosure without a change to the active sketch or layer selection. A double-click on a group or layer label must remain a disclosure shortcut alongside Spec 004, Spec 007 and Spec 010 click rules.
- **FR-008**: Every visible box container must display a dedicated grab area at its right edge. When the user holds the primary mouse button on a grab area and moves, a move action must start.
- **FR-009**: Pointer clicks or pointer movement outside the grab area must not start a tree move action. If a multi-layer selection is active when a grab-area move action starts, the application must clear the multi-layer selection and move only the grabbed item.
- **FR-010**: A move action on a group must move the group together with its entire subtree, whether the group is open or collapsed. The user must be able to place the group at any valid position under the page root:
  - Higher or lower among siblings under the same parent
  - Outside its parent group as a sibling of its parent, an outer ancestor or a root item
  - Inside another open, collapsed or empty group as a direct child
- **FR-011**: The application must forbid placement of a group inside itself or inside any of its own descendants. When the pointer targets the grabbed group or its subtree, the panel must offer no drop slot inside that subtree.
- **FR-012**: A move action on a layer must allow placement of that layer and its sketch anywhere under the page root. The layer can move into any group, out of any group or among siblings, and must preserve:
  - Sketch points and geometry elements
  - Sketch constraints and projections
  - Projection links to and from other sketches on the same page
  - Layer visibility state, layer lock state and layer disclosure state
  - Active sketch status
- **FR-013**: A move action on a listed geometry item must allow movement up and down only within its own parent layer. The application must forbid placement of a geometry item into another layer, directly into a group or at the page root.
- **FR-014**: Top-to-bottom row order in the Layers panel must match front-to-back canvas draw order for layers and intra-sketch geometry rows. Higher visible rows must draw in front of lower visible rows. Intra-sketch changes must preserve shared points, constraints and projections, and keep the active selection.
- **FR-015**: While a move action is active, the Layers panel must draw a horizontal preview bar in a highlight colour. The preview bar must show the vertical slot and target depth to distinguish placement inside or after a group.
- **FR-016**: When the user releases the mouse button on a new valid slot, the application must apply one atomic project change. The canvas must redraw at once in the new draw order. If the user releases on the original slot, the project must remain unchanged.
- **FR-017**: When the user presses `Esc` while a move action is active, the application must cancel the move and hide the preview bar. The project must remain unchanged.
- **FR-018**: While an active tool locks layer tree changes, the panel must disable all grab areas and show the active-tool lock tooltip. When a layer path is locked, the panel must disable geometry grab areas in that sketch while layer and group grab areas stay available. Project save and open operations must persist the reordered tree structure and intra-sketch element sequence.

### Key Entities

- **Box Container**: The full-width rectangular frame around one visible tree item in the Layers panel. It displays the depth-scaled left border and, on any collapsed non-empty group or layer, the child-scaled clickable bottom border. It also holds the item controls, label, disclosure pill when non-empty and right-side grab area.
- **Group**: A named container node on a page that holds zero or more direct child groups and layers. It stores visibility and lock states and has an open or collapsed view state.
- **Layer**: A named node on a page that owns one sketch. It stores visibility and lock states and has an open or collapsed view state for its listed geometry items.
- **Geometry Item**: A listed sketch element row inside an open layer. Its vertical order in the layer matches front-to-back draw order within that sketch.
- **Target Preview Slot**: The candidate destination indicated by the horizontal highlight bar while a move action is active. It identifies the target parent node and the insertion position among that parent's direct children.

## Success Criteria

### Measurable Outcomes

- **SC-001**: From depth `0` to depth `3`, 100% of visible rows appear as full-width box containers with zero tree lines and zero chevrons. At depth `0`, 100% of box containers show zero extra left border width. At every depth `d >= 1`, 100% of box containers show a left border width equal to `d * x`. Amended by spec 013 FR-001: the root depth also has a depth border; the width is `(d + 1) * x`.
- **SC-002**: Any group or layer with `0` direct children uses the `1`-point bottom border and shows zero disclosure pills. Collapsed groups and layers with `k >= 1` direct children show a `+k` pill and a high-contrast bottom border of `2 + min(k, 8)` points (`3` to `10` points). A single click on `+k` or the thick bottom border opens the item to `−` and `1` point with the active sketch unchanged.
- **SC-003**: A user can move a nested group and its subtree to the page root or into another group in one drag operation. In 100% of attempts to drop a group into itself or into a descendant, the tree remains unchanged.
- **SC-004**: When a user moves a layer across two or more group levels, 100% of its sketch geometry, constraints and page projections stay intact. Its visibility state, lock state and active sketch status remain unchanged. On mouse release, the canvas updates front-to-back layer overlap in the next frame.
- **SC-005**: In an open layer, one drag operation moves a geometry item to the top row and draws it in front within that sketch. In 100% of attempts to drop a geometry item outside its parent layer or cancel with `Esc`, zero project changes occur.
- **SC-006**: After project save and fresh reopen, 100% of group positions, layer positions and intra-sketch geometry orders match the state before save.

## Assumptions

- **Border width and contrast defaults**: At root depth `0`, a box container uses a `1`-point thin border on top, left and right. At depth `d >= 1`, step `x = 4` points gives `d * 4` points on the left in a high-contrast theme token.
- **Collapsed bottom border scale, contrast and click**: Any collapsed group or layer with `k >= 1` direct children uses a bottom border width of `2 + min(k, 8)` points (`3` to `10` points). It uses a high-contrast theme token that brightens on hover and opens the collapsed node on a single primary click. Deeper grandchildren do not count toward an outer group's direct child count `k`.
- **Disclosure controls without chevrons**: Non-empty groups and layers (`k >= 1`) provide a single-click `+k` / `−` pill, a clickable thick bottom border and a label double-click shortcut. Empty groups (`k = 0`) and empty layers (`k = 0`, which still display `0`) show zero disclosure pills. Single-click activation and Command-click or Ctrl-click multi-selection on layer labels keep their rules from [Spec 004](../004-datamodel-and-file-operations/spec.md), [Spec 007](../007-layer-tree-contents/spec.md) and [Spec 010](../010-group-layers/spec.md).
- **Target depth selection with the preview bar**: When the pointer is over the middle body of a target group box, the preview bar selects placement inside that group. This works even when the target group is collapsed or empty. At the bottom edge after an open group's last visible row, horizontal pointer position chooses the target parent depth. A pointer position further right stays inside the group, while a position further left steps out to an outer parent or the page root. The left edge of the preview bar aligns with the chosen target depth.
- **Single-item drag and horizontal pointer drift**: A grab-area drag moves only that single item (with its subtree for a group or layer) and clears any prior multi-layer selection. Once a move action starts from the right-side grab area, vertical slot preview continues while the user holds the primary mouse button. Horizontal drift past the panel edge does not drop the preview until mouse release commits or `Esc` cancels.
- **Intra-sketch draw order and row eligibility**: An open layer lists its eligible sketch items from [Spec 007](../007-layer-tree-contents/spec.md) top-to-bottom in front-to-back canvas draw order, consistent with layer row order. Sketch parts that [Spec 007](../007-layer-tree-contents/spec.md) does not list as child rows do not show separate box containers. Intra-sketch movement of listed geometry items keeps all shared points, constraints and projections valid.
- **Theme colour and page scope**: Box borders, grab areas and the preview bar use application theme colour tokens. Hierarchy depth and collapsed group state remain distinguishable by border width without reliance on colour. Move actions operate within the current page; cross-page transfers continue to use the commands in [Spec 004](../004-datamodel-and-file-operations/spec.md).
