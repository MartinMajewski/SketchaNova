# Feature Specification: Scroll buttons for the page tabs

**Feature Branch**: `027-page-tab-scroll-buttons`

**Created**: 2026-12-27

**Status**: Approved. The user approved this specification on 2026-12-27: one tab for each click, hold to continue.

**Input**: User description (2026-12-27):

> We need to do some more work on the page tab row.
> I don't like how pages disappear to the left. I want a leftward chevron on the left and a rightward chevron on the right that acts like a rewind/forward button to scroll the tabs horizontally.

## Clarifications

### Session 2026-12-27, user test

- Q: Where is Add page if all tabs fit? → A: Always at the right end of the row. It does not move.
- Q: When does the page list button show? → A: Always, also with one page.
- Q: Is the space in the page list sufficient? → A: No. The text is too near to the edge. A design rule must give the smallest space for each text in a control.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. This feature adds two terms:

- **Scroll back** is the button with a leftward chevron at the left end of the page tabs.
- **Scroll forward** is the button with a rightward chevron at the right end of the page tabs.

## Present state

If the page tabs need more space than the layer panel has, they scroll (specification 025, FR-006). Only the wheel or the trackpad scrolls them directly. No control shows that there are more pages to the left.

## User Scenarios & Testing

### User Story 1 - Scroll the page tabs with two buttons (Priority: P1)

The user sees at each end of the tabs if there are more pages. The user scrolls to them without a wheel and without a change of the active page.

**Why this priority**: This is the request of the user.

**Independent Test**: Add pages until there are ten. Go to page 1 and back to page 10 only with the two buttons, and then click a tab.

**Acceptance Scenarios**:

1. **Given** more tabs than the panel can show, **When** the user looks at the row, **Then** its sequence from left to right is: Scroll back, tabs, Scroll forward, page list button, Add page.
2. **Given** hidden tabs to the left, **When** the user clicks Scroll back, **Then** the nearest tab that is not fully visible on the left becomes fully visible. Scroll forward does the same on the right.
3. **Given** hidden tabs, **When** the user holds the button, **Then** the tabs continue to scroll until the user releases the button or the last tab is visible.
4. **Given** the first tab is fully visible, **When** the user looks at Scroll back, **Then** the button is dimmed and does not react. The same applies to Scroll forward and the last tab.
5. **Given** a click on one of the two buttons, **Then** the active page, the layer tree and the canvas do not change.
6. **Given** sufficient space for all tabs, **When** the user looks at the row, **Then** the two buttons do not show. The page list button and Add page stay at the right end of the row.

### User Story 2 - Rename and delete the selected page with a key (Priority: P1)

The user clicks a page tab to select its page. The user then renames or deletes this page without its menu.

**Why this priority**: The user requested it on 2026-12-27, after the second user test.

**Independent Test**: Click a page tab, press Enter, write a name and press Enter. Press Command+Backspace and confirm the question.

**Acceptance Scenarios**:

1. **Given** a page tab, **When** the user clicks it, **Then** its page shows and is selected. The tab shows this state, no element, sketch or group is selected, and the properties panel shows the page.
2. **Given** a selected page, **When** the user presses Enter or clicks its tab again, **Then** the text field for the name opens on the tab.
3. **Given** a selected page, **When** the user presses Command+Backspace (Control+Backspace on Windows and Linux), **Then** the question for the deletion of this page opens.
4. **Given** a selected page, **When** the user clicks a different place, for example the canvas or the layer tree, **Then** the page is not selected any more, and the two keys do not apply to it.
5. **Given** an active page that is not selected, **When** the user clicks its tab, **Then** the page is selected and the text field does not open. The next click opens it.

### Edge Cases

- **Active text field or open window**: the two keys do not apply to the page.
- **Enter that accepts a new name**: it does not open the text field again. The page stays selected.
- **Active Project or Insert from Sketch tool**: Rename and Delete stay locked, also for the keys and the second click.
- **Only one page**: Command+Backspace does nothing, because Delete is disabled.
- **After the deletion of a page**: no page is selected. A second Command+Backspace thus does nothing.
- **Backspace or Delete without Command**: they do nothing to a page.

- **Active tab outside the visible part**: the user can scroll it out of view. It scrolls into view again after a change of the page (specification 025, FR-007).
- **Active tool that locks the other pages**: the two buttons stay enabled, because they change only the view.
- **Narrow layer panel** (240 points): the four buttons and a part of one tab with its menu arrow always have space. Long names get shorter.
- **Tab wider than the visible part**: this cannot occur, because the name gets shorter (specification 025, FR-008).
- **Change of the panel width or deletion of a page**: the buttons show, hide and dim in agreement with the new state.

## Requirements

### Functional Requirements

- **FR-001**: If the page tabs do not have sufficient space, the row MUST show Scroll back at the left end of the tabs and Scroll forward at the right end. If not, the two buttons MUST NOT show.
- **FR-002**: A click MUST scroll the tabs until the nearest tab that is not fully visible on this side is fully visible.
- **FR-003**: If the user holds a button, the scroll MUST continue tab by tab. It MUST stop at the release or at the last tab on this side.
- **FR-004**: If no tab is hidden on one side, the button of this side MUST be disabled and dimmed. It MUST keep its position, so that the tabs do not move. If the button has the keyboard focus, it MUST keep the focus. It then stays dimmed, does nothing and has the accessible state "disabled".
- **FR-005**: The two buttons MUST NOT change the active page, the selection or the project.
- **FR-006**: The scroll MUST be a short movement, so that the user sees the direction.
- **FR-007**: Each button MUST have a tooltip and an accessible name: "Scroll back" and "Scroll forward". Tab, Enter and Space MUST also operate them.
- **FR-008**: The wheel, the trackpad, the page list button and Add page MUST keep their functions.
- **FR-009**: No two controls of the row MUST overlap at each permitted width of the panel.
- **FR-011**: The page list button and Add page MUST always show at the right end of the row, in this sequence. Their position MUST NOT depend on the number of pages.
- **FR-012**: With one page, the page list MUST show this page with its mark.
- **FR-013**: Design rule for the space of a text: in each control, a text MUST have a minimum of 8 points to the left and right edge and 4 points to the upper and lower edge of the control. In a menu entry, it MUST have 12 points and 6 points. A menu MUST have 8 points between its edge and its entries.
- **FR-014**: The rule of FR-013 MUST apply to all menus, lists and buttons of the application. A test MUST measure it, so that a new menu cannot break it unnoticed.
- **FR-015**: A click on a page tab MUST select its page. It MUST clear the selection of elements, sketches and groups. The tab MUST show this state, and not only with a colour. The selected look MUST fill the full tab. Its glow MUST follow the edge of the tab and MUST join the line at the upper edge, without a gap or a second frame.
- **FR-016**: The page MUST stay selected until the user presses a pointer button outside its tab, selects something else, starts a tool, or changes the page or the project. Thus, a drag at a different place also ends it. The question and the menu of this page, Scroll back and Scroll forward (FR-005) MUST NOT end it. A different window MUST end it at a press.
- **FR-017**: If a page is selected, Enter or a click on its tab MUST start Rename with the rules of specification 025, FR-005e. If a different control has the keyboard focus, Enter MUST operate this control.
- **FR-018**: If a page is selected, the command key with Backspace MUST do the same as Delete in the page menu, with the question of specification 025, FR-005b. This key MUST NOT delete elements at the same time.
- **FR-019**: The lock rules of Rename and Delete in the page menu MUST also apply to the keys and to the click.
- **FR-020**: The page menu MUST show the two keys beside Rename and Delete.
- **FR-021**: Design rule for keyboard shortcuts: a space or a binding sign (`+` or `-`) MUST be between a key symbol and the next key symbol or key name. This rule applies to all shortcut texts of the application. A test MUST check it.
- **FR-010**: The glossary and the Glossary window MUST contain the two terms.

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 025 | FR-004, a click on the active tab has no effect | FR-015 and FR-017 select the page and start Rename |
| 025 | FR-005c, sequence at the right end | Scroll forward is before the page list button |
| 025 | FR-005c, Add page beside the last tab | FR-011 puts it at the right end at all times |
| 025 | FR-006, scroll of the tabs and the page list button | FR-001 adds the two buttons. FR-011 shows the page list button at all times. |

## Success Criteria

- **SC-001**: With ten pages, the user goes from the last tab to the first tab only with Scroll back, and no page changes.
- **SC-002**: At each position of the tabs, the two buttons show correctly if there are hidden tabs on their side.
- **SC-003**: With 1, 3 and 30 pages, at 960 × 600 and 1440 × 900 points, and at a panel width of 240 points, no control of the row overlaps a different one.

## Assumptions

- The page list button stays. It is the fast way to a page that is far away.
- The menu arrow on each tab stays. It points down, so it is different from the two chevrons.
- These items are out of scope: the project tabs, a jump to the first or last page, and a new sequence of the pages by drag.
