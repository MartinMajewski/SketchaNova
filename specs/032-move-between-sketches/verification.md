# Verification of specification 032

The checks used macOS and Rust 1.99.1 on 2026-12-28.
The user approved the [plan](plan.md) on 2026-12-28.

## Initial implementation commits

| Commit | Change |
|---|---|
| `9fd9c22` | Transfer of parts and release of profile elements |
| `0d532b1` | Page operation and projections |
| `74fd260` | Panel, questions, notices and history |
| `0fe0ec1` | Transparent highlight and screenshot |
| `d509796` | Position of a shared edge after two profiles dissolve |
| `92d5c0a` | Flange 01 SVG, file and Undo checks |

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all --check` | Passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | Passed |
| `cargo test --workspace` | 574 passed, 0 failed, 5 ignored |
| `cargo build --release -p sketchanova` | Passed |
| `cargo run -p sketchanova` with temporary input and screenshot code | The target name and controls stay visible |
| Flange 01 in the panel test | All nine SVG circles have the same attributes after the move. The project file round trip and Undo passed. |

The tests used `target`. Clippy used `target/clippy`. The panel tests and the application also ran in `target/rest`.
The release build used `target/rel`. No dependency or file format changed.

![A drag of Bore to the closed sketch Holes in Flange 01](evidence/flange-drop.png)

## Test coverage

| Requirement | Tests and results |
|---|---|
| FR-001 to FR-004, FR-009 | The panel tests move a selection or an unselected row to a closed sketch in a group. An empty hidden sketch also accepts the drop. |
| FR-005, FR-006 | The transfer test checks common points and constraints on both sides. One panel test shows two removed constraints and one lost projection together. |
| FR-007 | The page tests check point and element sources, a join, a projection in the target sketch and a loop. |
| FR-003, FR-008 | The lock tests cover the source, target, element, profile and group. A late refusal preserves the project, ids, active sketch and selection. |
| FR-010, FR-011 | The panel tests check the grip, order and depth. The sketch and page tests compare the area and holes before and after the move. |
| FR-012 | The page tests add from both sketches. They refuse a point, a composed profile, a third edge and locked or projected geometry. |
| FR-013, FR-014 | The tests cover an edge, a bore, a ring, an open profile, shared elements and the removal of all members. Two profiles can dissolve together. |
| FR-015 | Both questions have tests for confirmation, Cancel and Escape. A change of project, page or tab cancels the question. |
| FR-008, SC-003 | The app tests check the step name, Undo and Redo for a drag and Remove from Profile. The random test checks each change. |

## Correction to FR-010

The first panel tests reproduced the incorrect target for a composed profile.
The panel now checks the dragged row and its selection at the start of the drag.
If they include a composed profile, the bar goes above or below the complete target profile.

- The closed profile test checks both halves of the middle of the row.
- The open profile test checks the first and last child rows.
- A drop on the same profile changes nothing and gives no notice, even with a locked member.
- A selected line moves with the selected composed profile. An unselected line can still enter a profile.
- The page test still refuses a composed profile in another profile.
- The id limit test confirmed that the notice showed the rule number. The move now uses the same notice as other changes.

The native window test used a temporary copy of Flange 01 with two composed profiles in Holes.
The pointer is over Hole 01. The bar is above the complete profile.

![A drag of Holes 04 to 06 over Hole 01](evidence/profile-drop.png)

## Independent review

The partial review of `bd9089a` identified four more problems. The reviewer (`gemini-4-neon`) read all changed areas and found no loss of data. Its usage limit stopped it before the end, and the user then closed the review. It did not examine the commits after `bd9089a`. The coordinator (`claude-opus-5-6`) read the main parts of the change and all later corrections.
The regression tests reproduced all four problems before the corrections. All tests below now pass.

| Problem | Correction and test |
|---|---|
| FR-010. The panel offered a drop of a composed profile into another profile. | Commit `1fb324c` put the target beside the complete profile. The tests above include a selection and a drop on the same profile. |
| FR-014. Remove from Profile left the removed elements at their old positions when the profile dissolved. | All elements that no other profile keeps now replace the profile in their previous sequence. The test moves the profile past a circle and removes one or all edges. A drag still puts the dragged rows at the target. |
| FR-012. The lower quarter of an open profile header put the bar below the last child. | The bar now shows the front position in the profile. The test checks the bar and the result for an open and a closed profile. |
| FR-006. The notice counted a Coincident constraint after a join. | The count includes only constraints between a moved part and a part that stays. The test checks that two points become one and the count stays zero. |
| The target changed too soon in a gap. A pointer outside the scroll area could select a hidden row. | The tests check both halves and the midpoint of gaps before a group and inside a profile. They also check both limits of the scroll area. |

The native window test used a temporary copy of Flange 01.
The pointer is in the lower quarter of the open profile header. The bar is above Hole 01.

![A drag of Hole 06 to the front of the open profile](evidence/header-drop.png)

## Temporary random test

The test used seed `0x20261228` and 8,000 pages. Each page had three sketches.
The test varied rectangle dimensions, common edges, profile members, locks, visibility, projections, selections and target gaps.
It used constraints on points and elements. It compared each resolved shape, position, name and style as a set.
A shared edge can give two equal shapes. The set counts these once.

| Result | Count |
|---|---:|
| Changes | 4,797 |
| Accepted requests without a change | 95 |
| Refusals | 3,108 |
| Moves between sketches | 3,243 |
| Moves that dissolved at least one profile | 2,937 |
| Moves that used new ids | 2,655 |
| Constraints checked inside the moved parts | 29,716 |
| Projections that lost their source | 1,197 |

All checks passed before and after the correction for a shared edge.
Each result passed project validation. Each refusal left the input project and ids unchanged.
Each change passed Undo and Redo. The test found no change of shape or position and no missing internal constraint.
The temporary test and capture code are outside the commits.

After the four corrections, the same seed gave the same results.
The test also used seed `0x20261229` to select a profile, its position and the elements to remove on a copy of each page.

| Remove from Profile | Count |
|---|---:|
| Profiles that dissolved with the correct row sequence | 5,181 |
| Of these, commands that removed all members | 1,001 |
| Of these 5,181 profiles, profiles with shared members | 1,564 |
| Profiles that stayed closed or became their last closed shape | 1,635 |
| Refusals without a change | 1,184 |

All 8,000 command checks passed. Each change passed project validation, the shape comparison, Undo and Redo.

## Findings and decisions

- The first screenshot showed an opaque highlight over the name of the target. A transparent tint and an outline keep the name visible.
- A separate test found a wrong gap between two profiles that released a common edge.
  The front visible profile gives the edge its position. If both are hidden, the front profile gives the position.
  The move now uses the actual position of each released row.
- The selection uses the drawing order of the rows. A selected profile includes its selected members once.
  A projection of a common point or edge stays with the original id when the moved part gets a copy.
- Undo compares project content with `same_content`, as in specification 022.
  The next free id stays at its highest value. Redo restores the complete project, including this value.
- The question keeps a copy of the original project for the comparison. The app calculates the result again after confirmation.

## Open points

The user test and the merge approval remain open. The independent review is only partial.
The checks did not include Windows, Linux or the ignored time measurements.
The SVG comparison covers Flange 01. The random test compares model geometry.
The panel checks a third edge only after release. A closed sketch stays closed during the drag.
