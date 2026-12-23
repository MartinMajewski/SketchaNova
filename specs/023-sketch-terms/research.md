# Research: One name for a sketch

## R1. Names in the code

- **Current state**: `Layer` (id, name, states) contains exactly one `Sketch` (points, elements, constraints, projections). The user sees one thing.
- **Decision**: `Layer` → `Sketch`, and the present `Sketch` → `Geometry`. The field `sketch` → `geometry`.
- **Reason**: The name "sketch" now has one meaning in the code, the file and the application.
- **Rejected**: one type with all fields. The clipboard, the extraction and the insertion of geometry use the present type without a name or an id. They would then need empty values.
- **Rejected**: only new texts and no new code names. The user decided that the code and the file must agree with the terms.

## R2. "Layers" as the name of the tree

- **Decision**: `Page.layers` and the key `layers` in the file stay. They contain the layer tree with groups and sketches.
- **Reason**: The glossary permits "layers" for the full tree.
- `LayerNode` becomes `TreeNode`, because a node can be a group or a sketch.

## R3. File format 3

- **Decision**: a new migration step on the raw JSON value. It changes `{"Layer": …}` to `{"Sketch": …}`, its key `sketch` to `geometry`, and `source_layer` in each projection to `source_sketch`.
- **Reason**: The steps are a fixed chain (specification 004, D9). A step must not use the present types, because they can change later.
- **Rejected**: second names in the reader (serde `alias`). Files with mixed names would then be valid, and the version number would have no meaning.
- **Effect**: Files of format 2 with "format": 3 or the opposite are refused with a reason.

## R4. Clipboard

- **Decision**: no change. The key `sketch` contains the geometry of a sketch, and its version stays 2.
- **Reason**: Copy and paste between two versions of the application continue to operate in both directions.

## R5. Test of the texts

- **Decision**: A unit test reads the source files of the crates with `include_str!` or the file system, takes the text literals outside the test modules, and refuses "layer" in all texts that are not permitted.
- **Reason**: SC-001 needs a check that also finds future errors.
- **Permitted**: "Layers", "layer tree", "layers panel", the Inkscape attribute, and internal keys such as the saved width.

## R6. Glossary window

- **Decision**: `GLOSSARY` is constant data: a heading, a term, a meaning, other names and an optional symbol. A test reads the table in `docs/glossary.md`.
- **Reason**: The menus use the same method (contract and test). The application needs no text parser at run time.
- **Focus**: The window stops the text input, as the Settings window does. It uses the same rules for Esc, Close and a click outside. While it is open, the shortcuts are blocked.
