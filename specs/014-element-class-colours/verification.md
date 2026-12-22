# Verification of revision 01.2 · 2026-12-22

I used macOS on Apple silicon. The reference was Corporate Design 01.2 with Oxanium and the soft glow.
I ran `cargo run -p sketchcraft` with the sample projects.
A temporary test setup set the sample state and requested native egui screenshots at two pixel densities.
I removed the setup and started the standard application again.

| Sample state | 1× | 2× |
| --- | --- | --- |
| Structure sample at 960 points, two selected elements, hidden geometry, nested groups and a locked layer | [Tree](evidence/tree-1x.png) | [Tree](evidence/tree-2x.png) |
| Sketch at 1280 points, Line active, two selected layers, changed project name | [Sketch](evidence/sketch-1x.png) | [Sketch](evidence/sketch-2x.png) |
| Analyse at 1280 points, Measure and Check, unavailable tools | [Analyse](evidence/analyse-1x.png) | [Analyse](evidence/analyse-2x.png) |

## Results

- All 249 workspace tests passed. This includes 166 UI tests. Format and Clippy checks passed with warnings as errors.
- The corporate and Vitrine token files match byte for byte. Both Vitrine theme tests passed.
- The tests check icon and text contrast, state priority, selection fill, hover, locks, drag controls and reference highlights.
- Frame tests check the category marks after width changes. A click on each mark opens its menu at each density.
- The tests check hover and active fills for texture and text buttons. The active fill takes priority.
- The project line follows the active tab. The name retains the umlauts and the change indicator.
- The static font matches the [recorded checksum](research.md). The About window and NOTICE include the licence.
- In monochrome, the folder, file and geometry shapes remain distinct. All four marked categories retain their names.
- The preview combines two ribbon tabs. The application preserves the separate tabs and applies the glow to each label.
- The short labels retain their blue centre. The glow uses up to six inset bands. No glow extends onto the sheet.
- No document, canvas, export or dependency file changed. The class tints apply only to UI objects.

## Limits

The font tests use a context without system fonts. I did not use a separate offline account.
I did not run Windows or Linux builds, a screen reader test or a separate saved-file comparison.
The automated tests cover the interaction sequences. I did not repeat every sequence manually at each density.
