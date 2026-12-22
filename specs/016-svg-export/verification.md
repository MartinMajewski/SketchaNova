# Verification: SVG export · 2026-12-22

I used macOS on Apple silicon at 2×, Inkscape 1.4.2 and Google Chrome.
A temporary test setup opened the application with Flange 01, started the export and requested the screenshots. I removed it after the checks.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 281 tests pass |
| Format, Clippy with warnings as errors, licence check | Pass |
| Panel, icons and canvas hint | Pass: [panel](evidence/panel.png) |
| Progress bar | Pass, with an artificial job at 62 %: [bar](evidence/progress-2x.png) |
| Flange 01 in Inkscape | The nesting and the names agree. The hole of 9 mm and its position agree with the drawing. |
| Flange 01 in Chrome | The look agrees with the canvas, without the construction lines |

## Speed, release build, 100 000 lines

| Value | Result | Limit |
|---|---|---|
| Longest frame without an export | 23.8 ms | — |
| Longest frame during an export | 24.4 ms | 100 ms (SC-006) |
| Copy of the page and start of the thread | 1.3 ms | — |
| Full export, 9.8 MB, until the panel sees the result | 0.15 s | — |

An export of 100 000 lines is shorter than 0.5 seconds. Thus, the progress bar shows only for a larger drawing or a slow disk.

## Checks by the user

On 2026-12-22, the user tested the release build and reported that all checks pass. The request listed these checks:

- The save window, and the question before the system replaces a file
- The error window after an export into a read-only folder
- The tooltips on the screen

## Open checks

- The display at 1×, Windows and Linux.
- Laser software. The user did not report a result for this optional check.
