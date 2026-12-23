# Contract: Glossary window and texts

## Menu

Help has one entry: **Glossary**. It has no shortcut and is always enabled.

## Window

- The title is "Glossary". The content scrolls. The button is Close.
- Esc and a click outside also close the window.
- The headings are: The drawing, The layer tree, Geometry, Changes.
- Each entry shows the term, the meaning, and a line with other names, if available.
- Group, sketch and sketch element show their symbol from the layer tree in their colour. The text gives the full information, so a screen reader does not need the symbol.

The terms and meanings are in [docs/glossary.md](../../../docs/glossary.md). The constant `GLOSSARY` must be the same.

## Changed texts

| Old | New |
|---|---|
| Add layer | Add sketch |
| Layer N (new sketch) | Sketch N |
| Layer (title in the properties panel) | Sketch |
| Group Layers | Group Sketches |
| Undo Add Layer | Undo Add Sketch |
| Lock / unlock layer, Show / hide layer | Lock / unlock sketch, Show / hide sketch |
| Select layers with the same parent. | Select sketches with the same parent. |
| The active layer is locked. (also hidden, unavailable) | The active sketch is locked. (also hidden, unavailable) |
| The layer is locked. Unlock it first. | The sketch is locked. Unlock it first. |
| Show the active layer and its hidden parent groups? | Show the active sketch and its hidden parent groups? |
| A page must have one or more layers. | A page must have one or more sketches. |
| Hidden layers (SVG export) | Hidden sketches |
| Click a layer in the layers panel. | Click a sketch in the layers panel. |
