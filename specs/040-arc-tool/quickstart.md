# Quickstart: Arc tool and tool modes

## Automatic checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo build --release --locked -p sketchanova
```

## Checks in the app

Use a new project or a temporary copy of [Flange 01](../../assets/samples/README.md). Switch Snap grid on.

1. Click Arc. Click (0, 0), (20, 0) and (10, 10) mm. The arc has a radius of 10 mm. Arc stays active.
2. Click two points and then a third point on their line. No arc appears, and the prompt gives the reason.
3. Press Arc for 0.5 seconds. The mode menu opens. Release the button: the menu stays open.
4. Click From Centre. The button shows the new icon, and the tool asks for the centre.
5. Click the centre and the start. Turn the pointer in both directions and over the start. The arc follows. Click.
6. Click the chevron. Press Escape. Only the menu closes.
7. Draw two parallel lines. Connect their ends with two arcs. Drag a common end: nothing separates.
8. Switch "Create a profile when an outline closes" on and repeat step 7. The slot is one profile. Give it a fill.
9. Click two points and press Escape two times. The points go away, and then the tool stops.
10. Use Undo after a complete arc. The arc goes away in one step.
11. Restart the app. Arc still has the mode From Centre.
12. Make the window 960 × 600 points. Open the mode menu again, also from the menu of the category Draw.

Take screenshots at 1440 × 900 and 960 × 600 points for steps 1, 3, 5 and 12.
