# Verification for 038

macOS 27.3.1 (26C91), Apple silicon, 2026-12-28. Release build **0.1.0-20261228135915**.
The test application used a temporary `HOME`, thus separate preferences. It used the embedded samples in memory. No sample file changed.
The final ⌘ Q, window close button and focus checks used that build under a unique file name. Some earlier checks used earlier builds of this branch.

## Automated checks

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 696 passed after the additional drag test, 0 failed, 11 ignored (time measurements) |
| `scripts/third-party-licenses.sh --check` | Pass, 450 crates. `muda` 0.22.0, `keyboard-types` and `crossbeam-channel` are new (MIT or Apache-2.0) |
| `cargo build --release -p sketchanova` | Pass |
| `cargo tree` for Linux and Windows | No `muda` and no `objc2` crate |

## Direct launch and focus

| Check | Result |
|---|---|
| Title of the normal executable and of a renamed executable | SketchaNova |
| Ten switches to Finder and back, Integrated | 10 of 10 |
| Ten switches to Finder and back, System | 10 of 10, six menus |

With `NSProcessInfo.setProcessName` only, the title was the file name. The build now links `Info.plist` (see [research](research.md)).

## Modes

| Check | Result |
|---|---|
| Integrated | SketchaNova in the menu bar. The window has all six menus |
| System | SketchaNova, Project, Edit, View, Window, Help. The window has the mark, name and build label |
| Five switches in each direction | No restart. The changed tab, its value and its Undo step stay |
| Restart in each mode | The mode returns |
| Menu Undo and Redo, ⌘ Z, ⌘ ⇧ Z | One step for each action |
| ⌘ , | Opens Settings |
| 960 × 600 window with the largest interface size that fits | Name and build label show |

## Quit with two changed projects

| Way | Integrated | System |
|---|---|---|
| Menu item Quit SketchaNova | Question | Question |
| ⌘ Q (synthetic key event) | Question | Question |
| Window close button | Question | Question |

- Cancel keeps the application open with the two changes.
- Save All, then Cancel in the save panel, keeps the application open (Integrated).
- Discard All exits.

## Limits

- Save All to files and an unwritable destination have automated tests only.
- A failed menu construction and an incorrect installed menu have automated fault injection only.
- Text Undo in a name field, a drag and the Close Profile question were not tested by hand. Automated tests cover text Undo, dialogs and a native command during a control point drag.
- The integrated Quit item was not clicked by hand. It uses the same `apply` path.
- A command of the menu bar while the window is minimized was not tested.
- Windows and Linux were not built or run. The toolchain for them is not installed.
- macOS adds its own items: AutoFill, Start Dictation and Emoji & Symbols in Edit; Show Tab Bar, Show All Tabs and Enter Full Screen in View.
- The integrated menus show no system items.

## Screenshots

![Menu bar, Integrated](screenshots/menu-bar-integrated.png)
![Menu bar, System](screenshots/menu-bar-system.png)
![Window, Integrated](screenshots/window-integrated.png)
![Window, System](screenshots/window-system.png)
![Window, System, small and large interface](screenshots/window-system-narrow-large.png)
![Settings](screenshots/settings.png)
![Quit question](screenshots/quit-question.png)
