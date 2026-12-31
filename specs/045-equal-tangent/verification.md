# Verification: Constraints Equal and Tangent

**Revision**: `b5b45d7`, checked on 2026-12-31 on the Mac of the user. Test build `0.1.0-20261231113154`.

## Checks

| Check | Result |
|---|---|
| `cargo fmt --all -- --check` | Pass |
| `cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `cargo test --workspace` | 898 passed, 0 failed, 22 ignored |
| Long release tests of `crates/sketch` | 17 passed |
| Long release tests of `crates/ui-egui` | 5 passed |
| `Cargo.lock` | Not changed |

## Success criteria

| Criterion | Result |
|---|---|
| SC-001 | Pass. 10,000 sketches with one constraint: 9,090 accepted, 910 refused because both elements are locked. 10,000 sketches with 4 to 8 elements and mixed constraints: 107,847 commands accepted, 20,153 refused without a change. |
| SC-002 | Pass. 10,000 drags with one constraint and 20,000 drags in the mixed sketches. No contact changed. |
| SC-003 | Pass. The slot keeps its shape in 1,000 drags. |
| SC-004 | Pass in three separate runs of the coordinator, with a small reserve. See the table below. |
| SC-005 | Pass. The tests add each constraint to a selection with one command. |

SC-004, solver time for each picture, 64 sides, 101 pictures for each target:

| Run | Corner median / maximum | Centre median / maximum |
|---|---|---|
| Coordinator 1 | 8.4 / 8.8 ms | 12.9 / 15.4 ms |
| Coordinator 2 | 8.3 / 9.7 ms | 12.9 / 15.1 ms |
| Coordinator 3 | 8.5 / 10.2 ms | 13.1 / 14.4 ms |
| Worker | 8.1 / 8.9 ms | 12.4 / 16.1 ms |
| Worker, other tests at the same time | 9.5 / 17.7 ms | 18.0 / 47.2 ms |

One picture of the worker was 0.1 ms above the limit. On a busy computer, a drag of 64 connected sides can be above 16 ms. The time does not include the drawing.

## After the first independent review

Gemini `gemini-4-neon` examined `ceba35d` and gave nine findings (5 high, 3 medium, 1 low). All are corrected in `c78abee` to `b6ef083`, each with a regression test.
At `b6ef083`: 908 workspace tests and 22 long tests pass. Clippy and the format check pass. Test build `0.1.0-20261231115517`.

SC-004 now also includes the circumference. The table gives three separate runs of the coordinator.

| Target | Median | Maximum |
|---|---|---|
| Corner | 6.4 to 6.5 ms | 7.7 ms |
| Centre | 9.6 to 9.7 ms | 11.2 ms |
| Circumference | 13.8 to 14.2 ms | 16.0 ms |

The worker measured a maximum of 16.5 ms for the circumference. Thus SC-004 is satisfied for the median, but not for each single picture.

## After the second and the third review

The second review confirmed the first corrections and gave four new findings (3 high, 1 medium). All are corrected in `8024e9c` to `843ac60`.
The third review examined `843ac60`. All 12 earlier findings pass. It found two low edge cases and no necessary correction before the merge.

At `843ac60`: 918 workspace tests and 23 long tests pass. Clippy and the format check pass. Test build `0.1.0-20261231120620`.
A new long test compares 1,000 random sketches that contain equal circles and arcs with the same sketches without these circles. It found no exception.

SC-004 at `843ac60`, three separate runs of the coordinator:

| Target | Median | Maximum |
|---|---|---|
| Corner | 6.4 to 6.7 ms | 7.5 ms |
| Centre | 9.6 to 9.7 ms | 12.3 ms |
| Circumference | 13.8 to 13.9 ms | 17.0 ms |

## After the user test

- The user found that a tangent line seems to cross the circle. The canvas drew circles too large. See [the defect record](../../docs/defects/circle-outline.md). The user confirmed the correction (`f598e32`).
- The user did not accept the time of the circumference. `56d846a` makes the calculation faster. 9,619 drags give identical results before and after this change.
- The user accepted the limit for projections on 2026-12-31.

At `56d846a`: 920 workspace tests and 23 long tests pass. Clippy and the format check pass. Test build `0.1.0-20261231141258`.

SC-004 at `56d846a`, three separate runs of the coordinator. The criterion is satisfied for each picture.

| Target | Median | Maximum |
|---|---|---|
| Corner | 3.8 ms | 4.0 ms |
| Centre | 5.5 to 5.6 ms | 6.6 ms |
| Circumference | 7.8 ms | 9.6 ms |

## Last review

Gemini `gemini-4-neon` examined `f598e32` and `56d846a`. The faster calculation has no finding: the results are identical bit by bit.
The circle outline had two findings for extreme radii (1 medium, 1 low). Both are corrected with a regression test, checked by the coordinator only. One low finding is an older limit and is listed below.

After this correction, 921 workspace tests and 23 long tests pass.

## Pictures

- [Equal after the first click](evidence/equal-first.png)
- [Tangent of a line and a circle](evidence/tangent-circle.png)
- [Smooth transition at a common end](evidence/tangent-joint.png)
- [Refusal with the two dimensions](evidence/equal-refusal.png)

## Limits

- A Tangent that cannot follow a projection does not try again. A stored side would be necessary for this.
- The time of SC-004 is higher if the computer has other work at the same time.
- The fill of a profile uses 96 segments for a circle. With a very large zoom and a thin line, a small gap can show between the fill and the outline. This limit is older than this feature.
- The app does not draw a circle with a radius of more than 10,000,000 screen points.
- Nobody tested Windows and Linux builds.
- The random tests use one deterministic structure of the sketches with random sizes. They do not contain each possible structure.
