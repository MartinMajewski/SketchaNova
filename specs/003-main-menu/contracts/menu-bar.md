# Contract: menu bar content

This contract is the source for `MENUS` in `crates/ui-egui/src/menu_bar.rs`. Change both in the same commit. The unit tests check that they agree.

"—" in the Shortcut column: no shortcut. "Later" in the State column: disabled, "Coming later".

At the right end, the bar shows the build label if the space is sufficient ([specification 034](../../034-build-number/spec.md)). The label is not a menu.

## ◆ SketchCraft

**Changed by [specification 018](../../018-sketchanova-name-and-mark/spec.md)**: The title is the application mark and the name SketchaNova. The entries stay the same.

The title of the SketchCraft menu is the logo "◆ SketchCraft" (FR-001a). The spec calls it "the SketchCraft menu".

| Entry | State | Shortcut |
|---|---|---|
| About | enabled | — |
| *separator* | | |
| Settings | enabled (spec 019) | `Cmd/Ctrl+,` |
| Update | Later | — |
| *separator* | | |
| Quit | enabled | `Cmd/Ctrl+Q` |

## Project

| Entry | State | Shortcut |
|---|---|---|
| New | enabled | `Cmd/Ctrl+N` |
| Open… | enabled (spec 004) | `Cmd/Ctrl+O` |
| Open Recent ▸ | submenu: "No recent projects" (disabled) | — |
| *separator* | | |
| Save | enabled (spec 004) | `Cmd/Ctrl+S` |
| Save As… | enabled (spec 004) | `Cmd/Ctrl+Shift+S` |
| *separator* | | |
| Project Settings | Later | — |
| *separator* | | |
| Delete Current Page | enabled with 2 or more pages; disabled while a layer tool is active (spec 004) | — |
| *separator* | | |
| Close Project | enabled | `Cmd/Ctrl+W` |

## Edit

**Changed by [specification 022](../../022-undo-redo/spec.md)**: This menu is new.

| Entry | State | Shortcut |
|---|---|---|
| Undo | enabled if a step is available; shows its name; disabled while a layer tool is active | `Cmd/Ctrl+Z` |
| Redo | enabled if a step is available; shows its name; disabled while a layer tool is active | `Cmd/Ctrl+Shift+Z` (also `Ctrl+Y` on Windows and Linux) |
| *separator* | | |
| Copy | enabled if no tool is active and the selection has an element without a projection link | `Cmd/Ctrl+C` |
| Paste | enabled if no tool is active | `Cmd/Ctrl+V` |

During a text edit, the text field has the shortcuts. The system menu disables the four Edit commands and removes their shortcuts.

## View

The interface size comes from specification 017 (FR-017).

| Entry | State | Shortcut |
|---|---|---|
| Larger Interface | enabled; disabled at 200 % or if the next size does not fit into the window | `Cmd/Ctrl++` (also `Cmd/Ctrl+=`) |
| Smaller Interface | enabled; disabled at 80 % | `Cmd/Ctrl+-` |
| Standard Interface Size | enabled; disabled at 100 % | `Cmd/Ctrl+0` |

## Window

The menu has one entry: "Coming later" (disabled).

## Help

**Changed by [specification 023](../../023-sketch-terms/spec.md)**: The glossary replaces "Coming later".

| Entry | State | Shortcut |
|---|---|---|
| Glossary | enabled | — |

## Reserved keys (FR-014)

The menu MUST NOT use these keys: `S` with no modifier, `Cmd/Ctrl+K`, Esc. They belong to the command search and the ribbon (spec 002).
