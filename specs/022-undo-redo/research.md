# Research: Undo and redo

## R1. Full copies, not commands

- **Decision**: Each step keeps a full copy of the project.
- **Reason**: The restored state is exact (FR-002). The code is small, and a new action needs no undo code.
- **Measurement** (release build, 10 000 lines with 20 000 points): copy 0.22 ms, comparison 0.05 ms, memory 1.8 MB. 100 steps thus need approximately 180 MB. The limit in SC-004 is 500 MB.
- **Rejected**: one command type with an inverse function for each action. The interface changes the project directly in many places. Each place would need a command, and an incorrect inverse function would damage the drawing.
- **Limit**: with 100 000 elements, 100 steps need approximately 1.8 GB. Shared copies of unchanged layers are the upgrade. A `shortcut:` comment records this.

## R2. One place that records

- **Decision**: At the end of a frame, the application compares the project with the last recorded copy. If they are different and the action is complete, it records a step.
- **Complete action**: no pointer button is down, no text field has the focus, and no control point drag or name edit is active.
- **Reason**: A drag and a text edit write into the project in each frame. Their end is the only correct limit of the step (FR-008).
- **Automatic results**: the recording occurs after `refresh_projections`. Automatic profiles occur in the same frame as their line (FR-009).
- **Cancelled actions**: Esc restores the old values. The comparison finds no difference (FR-010).
- **Used ids only**: a failed action can use an id without a change of the content. Such a difference makes no step.

## R3. The end of a text edit

- **Problem**: As standard, egui removes the focus from a text field on the release of a click. The same click can start a command, for example Hide. The two changes would become one step. A drag would not end the edit at all.
- **Decision**: The application sets egui to remove the focus on the press. The edit becomes a step at the end of this frame, after its last input.
- **Esc**: The open change is only the text edit, because the last action is already a step. Esc thus restores the last copy. This applies to all fields.
- **Different project or page**: The edit ends, and its field forgets its own undo function. A text thus cannot go into a different project.
- **Undo during a text edit**: a click on the Edit menu ends the edit. The edit becomes a step before the user selects Undo.

## R4. Shortcuts and text fields

- **Fact**: the text field of egui 0.37 has its own undo function for the command key with Z, for Shift with these keys, and for the command key with Y.
- **Decision**: The menu shortcuts skip Undo and Redo while a text field has the focus or a name edit is active.
- **Detail**: Ctrl+Y is a second shortcut for Redo on Windows and Linux only. It is not in the menu text.

## R5. Page and selection

- **Decision**: In each frame without an open change, the application keeps the current page id and the selection. This is the state before the next action. The state after the action comes from the frame that records.
- **Page rule**: the application shows the kept page. If this page did not change in the step, but a different page did, it shows the changed page.
- **Reason**: The user can delete a page from its tab without a change of the current page.

## R6. Ids after Undo

- **Decision**: Undo and Redo restore the content, but the next free id never becomes smaller.
- **Reason**: An id thus never refers to two items, also not in data of the interface that remembers an id.
- **Consequence**: The unsaved mark compares the name, the unit and the pages. It ignores the next free id (FR-018).

## R7. Names

- **Decision**: A command with its own text gives this text as the name. All other names come from the difference between the copies.
- **Reason**: Fields and rows change the project in many places. One function gives their names, and each future action gets a name automatically.
- **Last choice**: if no rule applies, the name is "Change Geometry".

## R8. Corrections after the independent review

- **Commands during a drag**: While a pointer button is down, the application ignores the menu shortcuts, the search shortcuts, Delete and Paste. A command thus cannot become a part of a drag, and a save cannot write an intermediate position.
- **Selection of a drag**: A drag can clear the selection at its start. The state before the step thus comes from before the press.
- **Check of each step**: Before it records a step, the application checks the project with the rules of the project file. If the check fails, the change goes away and a notice gives the reason. Undo and Redo thus always restore a valid project. The check takes 1.7 ms with 10 000 elements and occurs only after a change.
- **Old projections in a file**: The application updates the projections of all pages when it opens a project, before the first copy. Without this, a visit to a page made a step and blocked the earlier steps. It then checks the project again. If the check fails, the file does not open.
- **Owner of a projected point**: Only the elements of a projection can use its points. The file check now refuses all other uses (rule 3). The commands of the application already refuse them.
- **Esc during a drag of a number or a colour**: the drag stops, and the last copy comes back.

## R9. One action in each frame

- **Problem**: egui gives all events of a frame together. A text, a key and a click in one frame lose their sequence. The independent review found lost characters, wrong steps and an invalid page index with such input.
- **Decision**: A queue in `input.rs` divides the input before egui gets it. A frame contains one action (a button event, a command key, Enter, Tab, Esc, Delete, Backspace, Copy, Cut or Paste) or the text before the next action. The application then requests the next frame at once.
- **Reason**: One place corrects all these cases. Each action sees the result of the action before it.
- **Time**: Each event keeps the time of its arrival. A click thus stays a click, and a double-click stays a double-click, also if the frames are slow.
- **Held keys**: If the same key waits already, a repeated key is dropped. Undo and Delete thus stop when the user releases the key.
- **Hidden window**: eframe does not show the interface and gives the same events again. The queue puts them back at the front, so the sequence stays.
- **Save**: A save first makes a step of the open text edit. Esc then cannot remove a value that is in the file.
- **Cost**: an action that arrives together with a different action waits for one frame. Normal typing has no delay.
