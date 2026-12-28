# Menu contract for macOS

| Mode | macOS menu bar | Window bar |
|---|---|---|
| Integrated | SketchaNova | Existing six menus |
| System | SketchaNova, Project, Edit, View, Window, Help | Static mark and name at left |

Keep the build label at the right if it fits. Keep the panel height, text style, mark size and tab position. In System mode, omit the dropdown controls from layout, hit tests and keyboard focus.

## Commands

- Use the application menu in both modes. Show About SketchaNova, Settings…, Update and Quit SketchaNova. Keep Update disabled.
- Use the order, separators, submenus and shortcuts from MENUS. Keep placeholders disabled. Show the current Undo and Redo step names.
- Use one shared availability calculation for the active tab, page count, tool locks, interface size and history. Apply the existing dialog and drag restrictions at dispatch too.
- Assign native key equivalents to native commands. Exclude those equivalents from the window shortcut handler. Keep the alternative key for Larger Interface and other window shortcuts when macOS does not own them.
- During text input, disable project Undo and Redo in the native menu. Release their key equivalents to the text field. Restore them after text input.
- For the Close Profile question, preserve the existing Undo exception. Block other project commands while a decision is necessary.
- Send Quit and ⌘ Q through MenuAction::Quit. A cancelled or failed save must stop exit. Never call process termination from a menu handler.

## Settings

On macOS, add Main menu above Drawing. Use two mutually exclusive controls, Integrated and System. Keep Settings open after the change. Use existing theme tokens and control spacing. Use macOS appearance for system menus.
