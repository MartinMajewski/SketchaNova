# Verification: Scroll buttons for the page tabs · 2026-12-27

I used macOS on Apple silicon. I did the checks with automatic tests on the full application. I did not open the real window after the corrections of the review.

## Results

| Check | Result |
|---|---|
| Workspace tests | All 506 tests pass, 333 of them in `sketchanova-ui-egui`. 4 tests are ignored, as before. |
| Format, Clippy with warnings as errors | Pass |
| Release build | Pass |
| `Cargo.lock` | No change, thus the licence check is not necessary |
| SC-001, from the last tab to the first tab with Scroll back | Pass: test `the_scroll_buttons_move_the_page_tabs_one_by_one` |
| SC-002, state of the buttons | Pass at both ends: same test and `a_scroll_button_keeps_the_focus_at_its_end` |
| SC-003, no overlap | Pass: test `hit_areas_are_large_and_separate` with 1, 3 and 30 pages |
| Screenshots of the version before the review | [1](evidence/1-last-tab.webp), [2](evidence/2-middle.webp), [3](evidence/3-one-page.webp), [4](evidence/4-page-list.webp), [5](evidence/5-category-menu.webp), [6](evidence/6-selected-page.webp), [7](evidence/7-page-menu-keys.webp), [8](evidence/8-rename.webp), [9](evidence/9-selected-middle-tab.webp) |

## User test

The first user test gave three findings: the position of Add page, the page list button with one page and the space in the page list. They are corrected (FR-011 to FR-014, tasks T007 to T009).

After the second user test, the user requested the keys for the selected page (User Story 2, tasks T010 to T013).

A later user test found that the selected look and the tab were not one shape (task T014). The user also requested a space in the shortcut texts (task T015).

No record shows a user test after T014, T015 and T016.

## Independent review

An Orca worker with the model gemini-4-neon reviewed commit `145c091`. It found 8 problems.

| Finding | Severity | Result |
|---|---|---|
| 1: a scroll button lost the focus at its end, and one more Enter started Rename | Medium | Corrected. A button with the focus keeps it. It is dimmed, does nothing and has the accessible state "disabled". |
| 2: after a drag at a different place, the page stayed selected | Medium | Corrected. A press ends the selection (FR-016). |
| 3: after a deletion of pages, the first click on Scroll back had no effect | Medium | Corrected. The row calculates the hidden tabs from the present pages. A button also has priority over the scroll to the active tab in the same frame. |
| 4: the test of FR-021 did not examine the texts of the application | Medium | Corrected. The new test examines the window, the main menus, the page menu and the canvas context menu. It runs only on macOS. |
| 5: search results had too little space, and the test of FR-013 missed some menus and windows | Medium | Corrected. The test now also examines the views of the finding and the canvas context menu with a selection. It found no other violation. |
| 6: the test of the scroll buttons did not find two deliberate defects | Medium | Corrected. The test now finds both. |
| 7a: a different window kept or ended the page selection, without a clear rule | Low | Corrected. Only the question and the menu of the page keep it. |
| 7b: a click on a different tab while a page menu is open also changes the page | Low | Not changed, decision of the coordinator |
| 8: `plan.md` did not agree with the specification and the code, and two `!editing` checks looked redundant | Low | `plan.md` is corrected. The checks stay. `editing` is the state at the start of the frame, and `keys` reads a later state. |

For the findings 1, 2, 3 and 7, each new test fails without its correction. For the findings 4, 5 and 6, I put the defects of the review into the code for a short time. A test then failed in each case. I restored the code each time.

FR-016 now says "presses" and not "clicks". FR-004 now gives the rule for a button with the focus.

## Differences from the plan

- Story 2, the text space rule and the shortcut rule were not in the first plan. They come from the user tests.

## Not checked

- The corrections of the review in the real window, with a real pointer or keyboard
- A screen reader. A test reads only the disabled state of the scroll button.
- Windows and Linux, a physical trackpad
- The embedded fonts have no symbols for Control and Option. The shortcut test adds the macOS font Apple Symbols. The running application gets these symbols from the system fonts.
- The command texts of the catalogue in `ribbon.rs` do not use `shortcut_label`. All of them are empty now.
- The independent reviewer did not examine the corrections
