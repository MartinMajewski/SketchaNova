# Quickstart: Pin constraint and derived dimensions

Use a temporary copy of [Flange 01](../../assets/samples/README.md) for checks 8 and 9, and a new project for the others.

| # | Action | Result |
|---|---|---|
| 1 | Draw a line. Start Pin and click its start point. Drag the end point. | The line turns. The start point stays. |
| 2 | Try to drag the start point. | It does not move, and the lock badge shows. |
| 3 | Add Coincident between the pinned point and an end of a second line. | The second line moves to the pinned point. Neither point can move. |
| 4 | Pin the end of a line. Add Distance with a new value. | The free end moves, in each click sequence. |
| 5 | Pin both ends of a line. Add Distance. | The canvas shows "(50.00 mm)". No field opens. |
| 6 | Click this text. | The properties panel shows a disabled value, the reason and the two pins. |
| 7 | Delete one pin. | The text has no parentheses, and the length stays during a drag. One Undo restores the pin and the parentheses. |
| 8 | Pin the centre of Hole 01 and Hole 02. Add Distance. | The distance shows in parentheses. |
| 9 | Save, close and open the project. | Pins and derived dimensions are equal. |
| 10 | Add a width to both horizontal sides of a rectangle. | The second one is derived and follows the first one. |
| 11 | Right-click a dimension and select Delete. | The question shows. After the confirmation, only the dimension goes away. |
| 12 | Select a projected line, an open profile and a locked element. | Each explanation is directly below the title. |
| 13 | Copy and paste the pinned line. Drag the copy. | The copy moves freely. |
