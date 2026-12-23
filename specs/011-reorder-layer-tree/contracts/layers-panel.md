# Layers Panel Interface Contract: Box Containers and Drag Reorder

For the layer tree, the [contract of specification 020](../../020-layer-tree-guides/contracts/layers-panel.md) replaces the conflicting rows.

> Specification 017, FR-012, changes the row contents: upright group names, and the pill at the right end of the row.

This contract extends the Layers panel rules in [Spec 004](../../004-datamodel-and-file-operations/contracts/ui-changes.md), [Spec 007](../../007-layer-tree-contents/spec.md), [Spec 008](../../008-scene-tree-icons/spec.md) and [Spec 010](../../010-group-layers/contracts/layers-panel.md). No ribbon command or main-menu command changes.

[Specification 015](../../015-interface-wide-oxanium/contracts/interface.md) replaces the grey border strips with physical indentation and gives the full row a selection response.

## 1. Box Container and Border Geometry

| Visual element | Required layout and theme rule |
|---|---|
| Row box container | Draw one sharp rectangular box around every visible group, layer and listed geometry item across the full width of the Layers panel. |
| Tree lines and chevrons | Draw zero vertical or horizontal tree connector lines and zero `"▸"` or `"▾"` disclosure glyphs. |
| Top and right border | Paint `1.0` point width in `T.border` on every box container. |
| Left border (depth `d`) | At root depth `d = 0`, paint `1.0` point width in `T.border` (`0.0` extra width). At depth `d >= 1`, paint `(d as f32) * 4.0` points (`4.0`, `8.0`, `12.0` and so on) in `T.text_dim`. |
| Bottom border | On any collapsed group or layer with `k >= 1` direct children, paint `2.0 + (k.min(8) as f32)` pt (`3.0` to `10.0` pt) in `T.text_dim` (`T.text` hovered). Show `PointingHand` cursor and `"Show contents"` tooltip on that border, and paint `1.0` pt in `T.border` on open, empty or geometry rows. |
| Disclosure pill button | On every group or layer with `k >= 1` direct children, show a bordered pill button (`theme.rs` tokens, `PointingHand` cursor). When collapsed, show two text atoms `"+"` and `k.to_string()` (`+2`, `+4`, `+5`) with tooltip `"Show contents"`. When open, show `"−"` with tooltip `"Hide contents"`. Omit the pill when `k == 0`. |
| Group row contents | Inside border margins, show visibility (`👁` / `–`), lock (`🔒` / `·`), group icon + italic bold name, optional `[+k]` / `[−]` pill, then the grab area. |
| Layer row contents | Inside border margins, show visibility (`👁` / `–`), lock (`🔒` / `·`), layer icon + bold name, and `[+k]` when collapsed (`k >= 1`). When open, show `[−]` plus dim count `k` (or `0` with no pill when `k == 0`), followed by the right-side grab area. |
| Geometry row contents | At depth `layer_depth + 1`, list items in reverse storage order so the top row draws in front. Show visibility toggle (`👁` / `–`), shape icon + name, kind label, then the right-side grab area. |
| Right-side grab area | Paint procedural grip marks at the far right side with `theme.rs` tokens only (zero inline `Color32`, zero new SVG or brand files). Show `Grab` cursor when enabled and hovered, and `Grabbing` while dragged. |

## 2. Pointer, Keyboard and Guard Behaviour

| Input or state | Required behaviour |
|---|---|
| Single primary click on `[+k]` or `[−]` disclosure pill | Toggle `Tab.closed_groups` (for a group) or `Tab.expanded_layers` (for a layer). Keep `Tab.active_layers`, `Tab.selected_layers` and `Tab.selection` unchanged. |
| Single primary click on thick collapsed bottom border (`k >= 1`) | Open the collapsed group or layer (`remove` from `Tab.closed_groups` or `insert` into `Tab.expanded_layers`). Keep `Tab.active_layers` and `Tab.selected_layers` unchanged. |
| Single primary click on layer icon or name | Select that layer alone, activate its sketch and keep only selected geometry in that sketch. When `Project` or `Insert from Sketch` awaits a source, choose that sketch instead. Include a disclosure hint in non-empty group and layer label tooltips when normal mode is active. |
| Command-click (macOS) or Ctrl-click (Windows, Linux) on layer icon or name | Toggle that layer in `Tab.selected_layers` and keep the active sketch, geometry selection and disclosure state unchanged. |
| Double primary click on group or layer icon or name | Toggle `Tab.closed_groups` (for a group) or `Tab.expanded_layers` (for a layer) when no command modifier or source-choice pick applies. |
| Secondary click on layer icon or name | Open or retarget the `Group Layers` context menu under the Spec 010 sibling rules. |
| Primary or Shift-click on geometry icon or name | Activate the parent layer and select or toggle that geometry item in `Tab.selection`. |
| Primary press and move on enabled grab area | Clear `Tab.selected_layers` and start a single-item move action (`Group`, `Layer` or `Element`) with collapsed children kept closed. |
| Pointer outside grab area | Never start a tree move action from toggle buttons, disclosure pills, bottom borders, icons or text labels. |
| Group or layer drag over top zone of a row | Show the horizontal preview bar (`T.accent`) above that row at that row's depth (`target_depth * 4.0` left offset). |
| Group or layer drag over middle zone of a group box | Show the preview bar for placement inside that group at `(group_depth + 1) * 4.0` left offset, whether the group is open, collapsed or empty. |
| Group or layer drag over bottom zone after an open group's last row | Map horizontal pointer X across the valid depths (`min_depth..=row_depth`). Rightward X stays inside the group, leftward X steps out to an outer parent or root, and the preview bar aligns to `target_depth * 4.0`. |
| Group drag over itself or its descendants | Reject self and descendant targets via `Page::can_move_node`; show no internal preview bar there. |
| Geometry drag inside open parent layer | Show the preview bar only at candidate gaps inside that parent layer (`(layer_depth + 1) * 4.0` left offset). Show no preview bar when the pointer moves over other layers, groups or root gaps. |
| Horizontal pointer drift while held | Continue vertical slot preview while the primary button stays down and clamp horizontal depth selection to valid bounds. |
| Primary button release | When a valid slot changes position and locks pass, apply one atomic move, keep the active sketch ID and request repaint. Otherwise leave the project unchanged. |
| `Esc` while drag is active | Cancel the active drag first, hide the preview bar, keep any active ribbon tool alive and leave the project unchanged. |
| Active layer tool (`Project` or `Insert from Sketch`) | Disable all grab areas with tooltip `"Stop the active tool first."` and cancel any active drag. |
| Locked layer path or locked element | Keep group and layer grab areas enabled so locked branches can move in the tree. Disable geometry grab areas inside that locked sketch with tooltip `"The layer is locked. Unlock it first."`. |
