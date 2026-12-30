# Contract: Properties panel

## Sequence

1. Title of the selected item
2. Information area, if there is information
3. Name and other fields, as now
4. Constraints, as now

The information area has the info icon at the left side and one paragraph for each entry. It uses the text colour of explanations and the tokens in `theme.rs`.

## Texts

| Item | Condition | Text |
|---|---|---|
| Element | Projected | Projected from {sketch}. Remove the projection to delete this geometry. |
| Element | Source is lost | The source of this projection does not exist. |
| Element, profile | Locked | This element is locked. Unlock it in the layer tree to change it. |
| Element, profile | Sketch is locked | The sketch is locked. Unlock it in the layer tree to change it. |
| Closed element | Construction geometry | Construction geometry shows no fill. |
| Profile | A member is locked | An element of the profile is locked, so its line cannot change. |
| Profile | Open | The fill shows when the outline is closed. The canvas marks the open ends. |
| Sketch, group | Locked | This item is locked. Unlock it in the layer tree to change it. |
| Dimension | Derived | This is a derived dimension. It shows the size but does not control the geometry. |
| Dimension | Derived, causes known | These constraints fix the size: {names}. Delete one of them to let this dimension act again. |
| Dimension | Derived, causes not known | Other constraints fix the size. Delete one of them to let this dimension act again. |
| Dimension | Not satisfied | The geometry does not have this value. Confirm the value again to apply it. |

The button Remove Projection stays directly below the information area.

## Dimension

| Row | Acting | Derived |
|---|---|---|
| Title | Distance, Radius, Diameter or Angle | The same |
| Value | Number field with the unit | The same field, disabled, with the measured value |
| Elements | One button for each related element | The same |
| Delete | Button. It opens the present question | The same |

## Canvas

| Action on the text of a dimension | Acting | Derived |
|---|---|---|
| Pointer over it | Present tooltip | Tooltip with "Derived dimension. It does not control the geometry." |
| Click | Select | Select |
| Drag | Move the text | Move the text |
| Double-click | Value field | Select |
| Right-click | Menu with Delete | Menu with Delete |
