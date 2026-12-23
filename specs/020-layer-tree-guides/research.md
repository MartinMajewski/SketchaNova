# Research: Layer tree guide lines and row actions

## R1. When is a layer "selected"?

- **Decision**: A layer is selected if it is the only item in `Tab.selected_layers`. A group is selected if it is `Tab.selected_group`. A profile is selected if it is the only item in `Tab.selection`.
- **Reason**: These values control the selection look today. A click on a row with this look closes it, so the user can predict the result.
- **Rejected**: the active layer. At the program start, a layer is active but does not look selected. The first click must open it.

## R2. Line position and glow

- **Decision**: The line is 2 points wide, in the middle of the 12-point indent. Each side has 4 bands of 1 point with a decreasing opacity.
- **Reason**: The line and its glow use 10 of 12 points. Thus 1 point stays free on each side, and the glow does not touch a row box or a parallel line.
- **Rejected**: a blurred shadow of egui. The existing glow uses bands, and the bands have an exact edge.

## R3. Drop depth with the grip at the left

- **Current state**: `pick_exit_target` divides the distance from the panel edge by 24 points. The grip at the right always started at the deepest level. A grip at the left would always start at the outer level.
- **Decision**: depth = start depth + full steps of 12 points of horizontal movement. The code then uses the nearest valid depth, as today.
- **Reason**: A vertical drag keeps the depth (FR-010). A small horizontal movement of the hand, less than 12 points, has no effect.
- **Rejected**: the absolute pointer position. A press near the right edge of the grip would then select the next level.
- **Detail**: `LayerDrag` keeps the press position. egui clears its own press position in the frame of the release.
- **Consequence**: To drop a root row at the end of an open group, the user moves the pointer 12 points to the right. A drop on the group row also operates, as today.

## R4. Open state for assistive technology

- **Decision**: Set `expanded` on the AccessKit node of the row body.
- **Reason**: `egui::WidgetInfo` 0.37 has no field for this state. `Context::accesskit_node_builder` gives access to the node.

## R5. Clicks while a tool is active

- **Current state**: a tool blocks the selection. The count button stays available and opens the groups.
- **Decision**: a group and a profile open or close with each click. A layer does the same, but only if the tool does not wait for a source.
- **Reason**: Without this rule, a user cannot reach a source layer in a closed group (FR-017).
