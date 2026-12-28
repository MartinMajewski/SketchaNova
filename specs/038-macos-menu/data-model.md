# State for 038

| Owner | Value | Rule |
|---|---|---|
| Settings.main_menu on macOS | MainMenuMode with Integrated and System | Default to Integrated for old preferences. Save the last successful choice. |
| SketchApp.active_menu and SketchApp.effective_mode on macOS | Active menu and effective mode | Keep the native menu and item handles on the main thread. |
| NativeMenu.items | Item ID to MenuAction map | Assign IDs only to commands. Ignore unknown and obsolete IDs. |
| UI.pending | Pending native events | Process in order. Validate each action against the current state before execution. |

## Transitions

1. At startup, install the application menu. If the saved choice is System, install the full menu before the first normal frame.
2. On a new choice, prepare the candidate. Keep the old menu alive until verification succeeds.
3. On success, change the effective mode and preference together. Close obsolete popups and request a repaint.
4. On failure, restore the previous menu. If the full menu is unavailable, show integrated controls. Retain the saved choice and report the error once. Permit a retry.
5. On a change of focus, verify the current menu. Restore it only if necessary. Do not take focus from another application.
6. On shutdown, remove the event handler and release the menu.

Recalculate labels and command availability after each relevant UI change. Update only changed items. No project data, file format or history step changes.
