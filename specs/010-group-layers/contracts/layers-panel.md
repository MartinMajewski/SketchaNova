# Layers panel interface contract

The [contract of specification 021](../../021-layer-tree-editing/contracts/layer-tree.md) replaces the conflicting rows for the selection and the context menu.

| Input or state | Required behavior |
|---|---|
| Primary click on the layer icon or name | Select that layer alone. Activate its sketch and retain only geometry selected in that sketch. |
| Command-click on macOS or Ctrl-click on Windows or Linux | Use the platform command modifier to toggle that row. Preserve the active sketch and all selected geometry. |
| Selected row | Show its selection background. Preserve the active accent, source tint, reference underline and disclosure state. |
| Secondary click on a selected row | Preserve the full selection. Use that row as the menu target. |
| Secondary click on an unselected row | Replace the layer selection with that row before the menu checks eligibility. Preserve the active sketch and geometry selection. |
| Group Layers | Offer the command on an eligible layer label. Check the current page, target membership, common parent and tool guard again before the move. |
| Ineligible selection | Omit the command for one layer or for different parents. Group and geometry rows cannot supply layer IDs. |
| Project or Insert from Sketch active | Disable the command with the existing tool-lock reason. Preserve normal source choice and visibility controls. |
| Element, disclosure, visibility or lock control | Keep each existing action. Keep the menu target on the layer name and icon only. |
| Menu dismissal | Preserve the project and its saved state. |
| Success | Open the new group. Clear the selected layer marks. Preserve the effective active sketch, geometry selection and child disclosures. |
| Save and open | Restore the hierarchy, order and inherited behavior. Use the normal fresh-tab selection and disclosure rules. |

The command has one location in the Layers panel. The existing [tool guard](../../004-datamodel-and-file-operations/contracts/ui-changes.md) applies when the menu opens and when the command executes.
