# Defect record: close-open-profile · 2026-12-28

The user found this defect. The code is from specification 019, FR-041.

> I created two coincident lines. I created a profile from these two lines. The profile was open. I draw a third line with the starting point on the one open point of the profile, and the endpoint on the other open point of the profile. The existing profile was not updated but another profile was created with references of the first two lines. How it should behave: In such a case ask the user if he wants to close the exiting profile [profile node name], otherwise a new line outside of the profile is created.

| Observed behaviour | Cause | Correction | Regression test |
|---|---|---|---|
| A line that closes an open profile makes a second profile with the same lines. The open profile stays open. | The function for automatic profiles compares only complete sets of elements. It does not see that an open profile contains a part of the outline. | Line and Join first check for an open profile that the outline can close. The [dialog](close-open-profile.png) asks before the app adds the elements to that profile. | `a_third_line_asks_to_close_the_open_profile` in [ui-egui](../../crates/ui-egui/src/lib.rs) checks both values of the setting. |

## Intended behaviour

1. If a new line or Join closes an outline, and the outline and the elements of an open composed profile together make a closed profile, the app asks a question. This does not depend on the setting "Create a profile when an outline closes".
2. The question names the profile. **Close Profile** adds the missing elements of the outline to it. The profile keeps its name, fill, position and id.
3. **Keep Separate**, Escape and a click outside add nothing. The new elements stay outside the profile, and the app makes no other profile for this outline.
4. The line or the Join is one step, as before. Close Profile is a second step with the name "Close Profile". One Undo thus opens the profile again and keeps the line.
5. If no open profile has a part of the outline, the present rule for automatic profiles applies.
6. If the profile or one of its elements is locked, the app does not ask and makes no profile.
7. If more than one open profile has a part of the outline, the question is for the front one. The others do not change.
8. The dialog opens at the pointer, as the warning for a constraint does (specification 037, FR-006). The Line tool stays active.

The user tested the correction and approved the merge on 2026-12-28.
