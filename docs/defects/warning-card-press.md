# Defect record: warning-card-press · 2026-12-30

The review of specification 043 found this defect. The code is from specification 033, FR-025. The user asked for the correction on 2026-12-30.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| A press on the warning card on the canvas closes the card. The same press also reaches the canvas below it. | The canvas only paints the card. The press closes the warning at the start of the picture, and the canvas then handles the press. | The card has its own input area above the canvas. | `a_press_on_the_warning_only_closes_it` |

## Details

- The press could start a drag of a dimension text, set a point with a tool or open the context menu.
- **To reproduce**: select a line with a dimension. Move the text of the dimension to the top of the canvas. Cause a warning, for example with a constraint that adds no new rule. Press on the card above the text and drag.
- **Evidence of the intended behaviour**: the architecture document says that a click that closes a menu only closes it. The user confirmed the same behaviour for the card.
- A press beside the card closes it and still operates on the canvas, as before.
- The wheel over the card does not move or zoom the canvas, as for the other cards.

The user approved the merge on 2026-12-30.
