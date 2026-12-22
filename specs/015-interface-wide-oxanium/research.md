# Design decisions for revision 01.4

## Font metrics and coverage

Use the static [Oxanium Regular 2.000](https://github.com/googlefonts/oxanium/blob/a8f39e0c71186190027a093e9001459410192d1e/fonts/ttf/Oxanium-Regular.ttf) from the same revision as the bundled SemiBold face.
The local copy has SHA-256 `2b9c2a53ee0a8248ab901463838cc81075b410724046a09683b3cc91870fe52a`.
The accompanying OFL file matches the bundled licence byte for byte.
All ten digits have an advance of 578 font units. The Regular face supplies Ø, ä, ±, ° and −.
It lacks ●, ⌘ and ⇧. Preserve the existing fallback order after each primary face and test actual glyph coverage.
A system installation would make layout depend on the host.

Use the proportional family for Regular. Keep the existing named display family for SemiBold.
In egui 0.37, a strong text colour alone does not select the embedded weight.
Audit explicit font choices, including the coordinate readout in `page_strip.rs` and numeric editors that default to monospace.
Measure with the face and size that paint the caption. Check digit widths after layout, including kerning.

## Hit areas and drag behaviour

The independent review identified two risks in `layers.rs`. A final full-box response could intercept control clicks.
A group ID in `selected_layers` could reach layer activation and the Group Layers command.
Use separate control rectangles and an independent group ID. Reject a second clickable overlay across the controls.
The existing `row_box` allocates its rectangle after the child widgets. Reserve paint slots before their content.

The current grip code starts a drag on primary press and immediately clears the layer set.
Preserve capture on press. Defer the destructive selection change until pointer movement starts a move under specification 011 FR-009.
Test a stationary press separately from a move. Keep cancellation, single-item moves and drop eligibility.
The visual step is 4 points. The existing horizontal drag decision uses 24 points. Keep those values independent.

## State and verification

Use response focus and the existing action states. A global selection colour cannot distinguish focus, hover and a persistent selection.
Reuse the bounded inset bands from 014. Do not start a timer or paint an outer shadow.
Use the [native flange](../../assets/samples/README.md) for all comparisons. The HTML study demonstrates intent only.
The current I/O crate supports project and clipboard data. An exporter is outside this feature.
Check the project round trip now. Record any unavailable export comparison as unverified.
