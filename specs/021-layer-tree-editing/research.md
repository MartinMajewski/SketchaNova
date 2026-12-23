# Research: Edit items in the layer tree

## R1. One set for groups and layers

- **Current state**: `selected_layers` is a set and `selected_group` is one value. They exclude each other.
- **Decision**: One set `selected_nodes` with the ids of groups and layers. Ids are unique in the project, so the set does not need the type.
- **Reason**: FR-005 permits groups and layers together. Group Layers already refuses a set with other ids.

## R2. Anchor and range

- **Decision**: The anchor is the item of the last click without Shift. The panel makes a list of the visible rows, in the sequence of the screen. A range is the part of this list between the anchor and the clicked row, with only the same kind.
- **Reason**: The list agrees with what the user sees, also with closed parents.
- **Gaps** (added after the first user test): The anchor keeps the selection from before the range. Each Shift-click gives this selection plus the new range. The anchor also keeps the last result. If the canvas or a command changed the selection after that, the old anchor is not valid.
- **Detail**: An element can have two rows in two profiles. The anchor thus also contains the profile of the row.

## R3. Deletion on a copy

- **Decision**: `Page::without(nodes, elements)` makes a copy, removes the items and gives the copy or an error.
- **Reason**: Many small deletions can fail in the middle. With the copy, the page changes fully or not at all (FR-012).
- **Rejected**: calls of `delete_layer` and `delete_element` on the real page. A refusal of the third item would leave two items deleted.
- **Sequence in the copy**: check the locks and the last layer, remove profiles with their members, remove elements, remove nodes, and refresh the projections one time.

## R4. Numbers in the warning

- **Decision**: The warning compares the page and the copy: the difference of the element numbers, and the ids of the projections that are lost only in the copy. Profiles are not in the number of elements.
- **Reason**: The numbers come from the real result. A separate calculation could be different from it.

## R5. Name edit

- **Decision**: Each key writes the text directly into the model. `Tab.name_edit` keeps the item and its old name.
- **Reason**: The tree and the panel read the same value, so they cannot be different (FR-020).
- **Detail**: If the field goes away before it loses the focus, for example after a click on a different item, the application finishes the edit in the next frame. An empty name thus cannot stay.
- **Consequence**: The unsaved mark shows during the edit and goes away after Esc.

## R6. Delete key

- **Current state**: Delete and Backspace remove a selected projection. The code already excludes text fields, menus and an active drag.
- **Decision**: The same condition starts the new deletion. One selected projected element keeps its own window. Projected elements together with other items refuse Delete with "Use Remove Projection for projected geometry."

- **After the independent review**: The key also waits during a drag of a row, while a name edit is active, and while the search or a window is open. The warning keeps the list of its items and does not read the selection again.

## R7. Width of the card

- **Decision**: The edge handle is a separate egui area above the canvas, 12 points wide: 2 points inside the card and 10 points in the gap. The saved width stays the same if the window is too small, as for the interface size.
- **Reason**: The canvas gets the input in the gaps between the cards. An area above it takes the input first (FR-024).
- **Limits**: 240 to 560 points. At 960 points, the maximum is 960 − 292 (Properties) − 24 (outer gaps) − 240 (canvas) = 404 points.
