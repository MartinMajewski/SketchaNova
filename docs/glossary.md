# Glossary

This file gives the meaning of the project terms. Use these terms in the user interface, the documents, the specifications and the answers.
The user approved the terms of the layer tree on 2026-12-23.

## Layer tree

| Term | Other permitted names | Meaning | Symbol in the tree |
|---|---|---|---|
| **Layer tree** | layers panel, sketch layers, layers | The panel at the left side with the title "Layers". It shows the groups, sketches and sketch elements of the current page. | — |
| **Group** (plural: groups) | — | A row that contains sketches and other groups. | Folder |
| **Sketch** (plural: sketches) | — | A row that contains sketch elements. | Sheet of paper |
| **Sketch element** (plural: sketch elements) | element | A leaf of the tree, for example a line, a circle or an arc. | The shape of the element |

```text
Layer tree
└─ Flange             group
   ├─ Profile         sketch
   └─ Holes           sketch
      ├─ Hole 01      sketch element
      └─ Hole 02      sketch element
```

## Rules

- "Layers" is the name of the full panel. Do not use "layer" for one sketch.
- A **profile** is a sketch element that refers to other sketch elements. It is the only sketch element with rows below it.
- In the ribbon, a set of commands is a **category**, not a group.

## Old names

The specifications 001 to 022 use "layer" for a sketch. The app, the code and the project file also use it until specification 023 changes them. After that change, the app must still open old project files.

| Old name | Term |
|---|---|
| Layer | Sketch. In the old code, a `Layer` has the name and the states, and its `Sketch` has the geometry. The user sees both as one sketch. |
| Tree group (specification 002) | Group |
| Sketch item (specification 021), geometry element, geometry item | Sketch element |
| Tree node (specification 021) | Group or sketch |
| Scene tree | Layer tree |
