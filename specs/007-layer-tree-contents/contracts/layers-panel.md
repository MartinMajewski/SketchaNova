# Layers panel interface contract

For the layer tree, the [contract of specification 020](../../020-layer-tree-guides/contracts/layers-panel.md) replaces the conflicting rows.

| Surface or action | Required result |
|---|---|
| Layer header | Show a disclosure control, visibility control, lock control, bold name and listed item count. An empty layer shows zero. |
| Disclosure | Toggle only the child list. Keep the active sketch, selection, tool target, geometry and canvas visibility. |
| Expanded layer | Indent each child beneath the header. Show the visibility control, regular element name and shape kind. |
| Item membership | List each unlinked element once, including hidden elements. Keep projected geometry and constraints accessible through their existing interfaces. |
| Layer name | Activate its sketch under the existing rules. During source choice, pass only eligible layers to Insert from Sketch or Project. |
| Item name | Under the existing selection rules, activate its layer and select the element. Keep Shift selection and tool guards. |
| Visibility and lock controls | Apply the existing action and tool restrictions. Keep the disclosure state. |
| Group header | Keep default expansion, reverse node traversal, inherited visibility and lock rules, and the reference underline on a collapsed group. |
| Layer indicators | Retain active, source, refused and reference indications and tooltips in either disclosure state. |
| Line placement | Each completed Line adds one listed element to the target sketch. Preview and cancellation leave the count intact. |
| Add layer | Append the new layer under the existing command rules. Show its contents collapsed. |

The [Spec 004 interface](../../004-datamodel-and-file-operations/contracts/ui-changes.md) defines selection and layer tool rules.
The [Line contract](../../005-line-tool/contracts/line-tool.md) defines placement and target access.
