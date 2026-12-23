# Quickstart: Validate specification 021

Run `cargo run -p sketchanova`. Do not save the samples. Use a copy of Flange 01 for step 2.6.

## 1. Selection

1. Open **Holes**. Click **Hole 01**, then Shift-click **Hole 04**. Four rows are selected.
2. Shift-click **Hole 02**. Two rows are selected.
3. Command-click **Hole 05**. Three rows are selected.
4. Click **Profile**, then Shift-click **Reference**. Groups and layers are selected, but no geometry row.
5. Click an empty place on the canvas. No row is selected.

## 2. Deletion

1. Right-click **Hole 01** and select Delete. It goes away without a warning.
2. Select three holes. Right-click one and select "Delete 3 Items". Cancel the warning. Nothing changes.
3. Repeat it and select Delete. The three holes go away.
4. Right-click **Guide**. Delete is disabled, because its group is locked.
5. Select an element on the canvas and press the Delete key.
6. Save the copy, close it and open it again. The deleted items do not exist.

## 3. Names

1. Right-click **Holes**, select Rename, type a name and press Enter.
2. Repeat it, but press Esc. The old name returns.
3. Select the layer. Change the name in the properties panel. The tree follows each key.
4. Delete all text and click a different row. The old name returns.

## 4. Card

1. Drag the right edge of the Layers card. Nothing on the canvas is selected or moved. If the sheet is fitted, it adapts to the new space.
2. Start the application again. The width is the same.
3. Make the window 960 points wide. The canvas stays visible.
4. The two title rows have no grip mark.
