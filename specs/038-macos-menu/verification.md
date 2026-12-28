# Verification for 038

macOS 27.3.1 (26C91), release build, 2026-12-28. The test application used a temporary `HOME`, thus separate preferences.

## US1 — application menu and Quit

| Check | Result |
|---|---|
| Title of the normal executable | SketchaNova |
| Title of a renamed executable | SketchaNova |
| Ten switches to Finder and back, Integrated | 10 of 10: Finder menu, then Apple and SketchaNova |
| Items | About SketchaNova, Settings…, Update, Quit SketchaNova, with 2 separators |
| Quit with 2 changed projects (menu item) | The question names the 2 projects |
| Cancel | The application stays open with the 2 changes |
| Save All, then Cancel in the save panel | The application stays open with the 2 changes |
| Discard All | The application exits |
| Save All to 2 files, and a destination that does not exist | Automated tests only |

With `NSProcessInfo.setProcessName` only, the title was the file name. The build now links `Info.plist` (see [research](research.md)).

![Menu bar](screenshots/menu-bar-integrated.png)

![Quit question](screenshots/quit-question.png)
