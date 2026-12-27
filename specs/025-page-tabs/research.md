# Research: Page tabs on the layer panel

## R1. One area for the tabs and the card

- **Decision**: The tabs are in the egui area of the layer card.
- **Reason**: The active tab must cover the border of the card. Two areas change their sequence with a click, and the border could then cover the tab.
- **Rejected**: A separate area for the tabs. Tabs inside the card would not join the card visually.

## R2. Exact widths instead of the widths of the last frame

- **Decision**: Measure the text of each name, limit it to 160 points or the free width, and add the margins.
- **Reason**: The temporary correction of the bottom card used the widths of the last frame. This showed an old layout for one frame and scrolled to a wrong position at the start.
- **Rejected**: A hidden first layout of the tabs. It would make each control two times.

## R3. The page list button

- **Decision**: A caret button that shows only if the tabs do not fit.
- **Reason**: With few pages, the list has no function. A cut tab at the edge is not a sufficient sign for more pages.
- **Rejected**: A scroll bar. It needs 10 points of height and is a small target. Arrow buttons need many clicks for a far page.

## R4. The position of the ice blue line

- **Decision**: At the upper edge of the active page tab.
- **Reason**: The lower edge must be open to the panel. The colour is the same as for the active project tab, so the user knows its meaning.

## R5. The view bar has a fixed width

- **Decision**: Show only icons at each width.
- **Reason**: The user decided it. Zoom, grid and snap need approximately 480 points and the coordinates 180. The card has 912 points at the smallest window size.
