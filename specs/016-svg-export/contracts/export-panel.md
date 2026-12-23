# Contract: Export panel and commands

## Commands

| Workspace | Tab | Category | Command | Kind | Status | Icon |
|---|---|---|---|---|---|---|
| Exporting | Export | Format | **SVG** | Tool (was Action) | Implemented (was Coming later) | Phosphor `file-svg` |

The Exporting workspace shows Phosphor `export` in the workspace button and in the workspace list.

## Panel

While SVG is the active tool, the properties panel shows:

```text
PROPERTIES
SVG EXPORT
Export the current page as an SVG file.

CONTENT
[ ] Construction geometry
[ ] Hidden sketches
[ ] Projected geometry
[x] Fills

OUTPUT
Area     (Page | Drawing)
Margin   0.0 mm              only for Drawing
Lines    (As drawn | Hairline)

[Export…]  [Cancel]
▓▓▓▓▓▓▓░░░░ 62 %             only after 0.5 s
Exported: Flange 01.svg      after success
```

- The tooltip texts are in the option table of [spec.md](../spec.md) (FR-019). They show on the label and on the control.
- The disabled Export button shows one of these reasons: "The page has no geometry for these options." or "An export is in progress."
- The panel always uses the active project and its current page.
- Cancel and `Esc` close the panel. They do not stop an export in progress.
- The canvas hint is "Set the export options in the properties panel."

## Save window

- The filter is "SVG file" with the extension `svg`.
- The proposed name is `<project>.svg`, or `<project> - <page>.svg` if the project has two or more pages. The characters `/ \ : * ? " < > |` and control characters become `_`.
- An export does not change the project, its file path or its "not saved" mark.
