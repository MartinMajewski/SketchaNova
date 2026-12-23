# Quickstart: Validate specification 020

Run `cargo run -p sketchanova`. The application opens Flange 01 in the first tab. Do not save the sample.

## Story 2: Row click and count

1. Click **Holes**. It is selected and opens. It shows the count 6 without a button.
2. Click **Holes** again. It closes and stays selected.
3. Click **Holes**, then **Profile**, then **Holes**. Holes stays open at the last click.
4. Hold Command and click **Profile**. No row opens or closes.
5. Start **Project**. Click **Flange**. It closes. Click it again. It opens.

## Story 3: Grip and eye

1. Hide and show **Holes** with the eye at the right.
2. Drag **Holes** with the grip straight down in its group. The depth stays the same.
3. Drag it to the end of the group and move the pointer to the left. The mark goes to the outer level.
4. Press Esc. The tree does not change.

## Story 1: Guide lines

1. Open **Flange** and **Profile**. A violet and an orange line are parallel.
2. Close **Flange**. Its line disappears.
3. Select a row beside a line. The row does not cover the line.
4. Open a drawing with a profile in a layer in a group. Open all levels. Three lines are parallel.
5. Decrease the window to its minimum size. All grips, locks, counts and eyes stay visible.
