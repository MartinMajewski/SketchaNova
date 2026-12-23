# Research: Select geometry for a projection

## R1. A choice in the tool, not the normal selection

- **Decision**: The tool has its own set. The normal selection of the tab stays.
- **Reason**: The normal selection has only elements of one sketch (specification 021, FR-004). The target must stay active, and a click on an element makes its sketch active. A shared set would break both rules.
- **Effect**: Esc and Cancel only drop the set.

## R2. Parts with their source

- **Decision**: The set contains pairs of a sketch id and a `Ref` (a point or an element).
- **Reason**: The ids are unique on the page, but the projection needs the source sketch. The pair gives it without a search.
- **Points of elements**: the tool skips a point if its element is also in the choice, as today.

## R3. Clicks in the tree

- **Decision**: The rows make the same values as for the normal selection: the item, the type of the click, and the list of visible rows. The panel gives them to the tool.
- **Candidates of an item**: element → itself; profile → its elements; sketch → its elements; group → the elements of all sources in it. Parts that are already projected are not candidates.
- **Range**: The start of the range comes from the present function `Anchor::start`. It gets a function that tells if a row is selected. An open parent in the range adds nothing itself, because its visible children are also in the range. A closed parent adds all its candidates. The first and the last row of the range always add all their candidates, because the user clicked them.
- **Rejected**: a second implementation of the range. The gap rules are difficult, and the user already tested them.

## R4. State of the rows

- **Decision**: One pass over the page counts the candidates and the chosen parts for each group, sketch and profile, before the rows are drawn.
- **Reason**: A search in each row would need a time that grows with the square of the number of elements.
- **Reasons for refused rows**: "This is the target of the projection.", "This sketch projects from the target.", "Already projected into this sketch.", "No geometry to project."

## R5. Canvas

- **Decision**: All visible elements of all visible sources are candidates on the canvas. A hidden element shows only while it is in the choice.
- **Decision**: A point within 6 screen points wins over a curve. The front sketch wins over the sketches behind it.
- **Points**: only the nearest point and the chosen points show. All points of all sketches together would hide the drawing.

## R6. Look of a chosen row

- **Decision**: a check mark in the place of the grip, a dark green fill, and an edge in the candidate colour.
- **Reason**: The canvas already uses this colour for candidates. The check mark gives the same information without the colour (FR-015). Assistive technology gets the selected state of the row.
- The grip has no function while the tool is active, so its place is free. Each row has a grip, but an element row has no lock.
