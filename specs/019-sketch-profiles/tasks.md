# Tasks: Sketch profiles

**Input**: [plan.md](plan.md), [spec.md](spec.md), [research.md](research.md), [data-model.md](data-model.md), [contracts/](contracts/), [quickstart.md](quickstart.md)

**Tests**: The constitution (principle V) requires a unit test in the same crate for new logic. Each task includes its tests.

**Stop points**: Stop after stage 1, stage 2 and stage 3. The user tests each stage.

`[P]`: the task uses different files and has no open dependency.

## Phase 1: Setup

- [x] T001 Record the baseline: run the workspace tests and save the SVG export of the start samples and the structure sample for the comparison of SC-004, in a temporary folder outside the repository

---

## Phase 2: Foundation for stage 1

- [x] T002 Add `move_points` with the arc rule (research R3), the check of FR-011 and the lock check in `crates/sketch/src/connect.rs`. Tests: typed start, free opposite end, shift, common centre of two arcs, two arcs with the same ends, wrong radius before the change, ring of 20 arcs with 1 000 drags
- [x] T003 Use `move_points` in `Sketch::drag_control` in `crates/sketch/src/control.rs`, with the two cases of specification 012 that stay. Change the tests that expect the old movement in `crates/sketch/src/control.rs` and `crates/doc/src/sample.rs`
- [x] T004 Use `move_points` in `Sketch::move_point` in `crates/sketch/src/model.rs`

---

## Phase 3: User Story 1 - Connect elements at their end points (P1, stage 1)

**Goal**: Elements are connected at common end points without a constraint.

**Independent test**: quickstart, stage 1.

- [x] T005 [US1] Add `Sketch::join` (FR-004 to FR-006, FR-008, research R6) in `crates/sketch/src/connect.rs`, with a test for each refused case in the data model
- [x] T006 [US1] Add `Sketch::separate` (FR-007, FR-008) in `crates/sketch/src/connect.rs`, with tests for constraints and for all elements selected
- [x] T007 [US1] Let `Sketch::add_line` accept existing end points in `crates/sketch/src/model.rs`. Refuse an identical line between the same end points
- [x] T008 [US1] Add the end point snap to `crates/ui-egui/src/line_tool.rs` and `crates/ui-egui/src/canvas.rs` (FR-002, FR-003): the raw pointer before the grid snap, the ring, and only the position for projected geometry
- [x] T009 [US1] Add real ribbon actions with a disabled reason (research R8) in `crates/ui-egui/src/ribbon.rs` and `crates/ui-egui/src/lib.rs`, for the ribbon and the search
- [x] T010 [US1] Add Join and Separate below the heading "Profile" in `crates/ui-egui/src/catalogue.rs`, `specs/002-ribbon-structure/spec.md` and `specs/002-ribbon-structure/contracts/command-catalogue.md` in one commit
- [x] T011 [US1] Show Join and Separate in the context menu in `crates/ui-egui/src/canvas.rs`, with the full selection (contract commands.md)
- [x] T012 [US1] Show the reason for a refused coordinate in `crates/ui-egui/src/properties.rs`
- [x] T013 [US1] Record the changed rules in `specs/005-line-tool/spec.md`, `specs/012-geometry-control-points/spec.md` and `docs/architecture.md`
- [x] T014 [US1] Run the workspace checks and the quickstart of stage 1. Take a screenshot. Get an independent code review

**Stop point 1**: The user tests stage 1.

---

## Phase 4: Foundation for stage 2

- [x] T015 Add `drawing()`, `rows()` and `geometry()` in `crates/sketch/src/model.rs` and use them as in data-model.md, "Users of the element list", without a change of behaviour
- [x] T016 [P] Add functions for a path with exact arcs in `crates/io/src/svg.rs`
- [x] T017 Add `Edge`, `Loops`, `loops` and `rings` with the area test (research R2) in `crates/sketch/src/profile.rs`

---

## Phase 5: User Stories 2 and 5 - Profile with a fill, and existing projects (P1, stage 2)

**Goal**: A profile owns the fill. All old projects keep their look.

**Independent test**: quickstart, stage 2, steps 1, 3, 4 and 8.

T018 to T025 are one commit, because the fill changes its owner.

- [x] T018 [US2] Add `Shape::Profile` and remove `Style.fill` in `crates/sketch/src/model.rs`. Obey `Shape.Profile.elements` and `Shape.Profile.fill` in data-model.md. Change `add_element`, `set_shape`, `delete_element`, `reorder_element`, `extract` and `insert`
- [x] T019 [US2] Refuse a constraint and a projection of a profile in `crates/sketch/src/constraint.rs`, `crates/doc/src/lib.rs` and `crates/ui-egui/src/project_tool.rs`
- [x] T020 [US5] Add the step 1 → 2 in `crates/io/src/migrate.rs` with the fixtures of contracts/project-file.md
- [x] T021 [US5] Add version 2 and the checks before a paste in `crates/io/src/clipboard.rs`
- [x] T022 [US5] Add the rules 7 and 8 in `crates/doc/src/validate.rs`
- [x] T023 [US2] Add `lyon_tessellation` and the fill in `crates/ui-egui/src/fill.rs` and `crates/ui-egui/src/canvas.rs`. Update `THIRD-PARTY-LICENSES.txt`
- [x] T024 [US2] Show the profile in `crates/ui-egui/src/properties.rs` (FR-029), and a simple row in `crates/ui-egui/src/layers.rs`
- [x] T025 [US5] Export fills from profiles in `crates/io/src/svg.rs`. Compare with the files of T001 (SC-004)
- [x] T026 [US2] Add `create_profile` in `crates/sketch/src/profile.rs`, and Create Profile in the ribbon and the context menu
- [x] T027 [US2] Draw the four icons. Get the approval of the user for the contact sheet and for `LICENSE-BRAND`. Update `ATTRIBUTION.md` and `NOTICE`

---

## Phase 6: User Story 6 - Export a profile as one shape (P2, stage 2)

**Independent test**: quickstart, stage 2, step 6.

- [x] T028 [US6] Write one shape, or the fill and the elements, in `crates/io/src/svg.rs` (contracts/svg-profile.md), with all its tests

---

## Phase 7: User Stories 4 and 3 - Tree and changes (P2, stage 2)

**Independent test**: quickstart, stage 2, steps 2, 5 and 7.

- [x] T029 [US4] Show nested profile rows with visibility, lock, grip and "Open" in `crates/ui-egui/src/layers.rs`
- [x] T030 [US4] Add the fill pick, the highlight and the control points of a selected profile in `crates/doc/src/lib.rs`, `crates/ui-egui/src/canvas.rs` and `crates/ui-egui/src/control.rs`
- [x] T031 [US3] Add `add_to_profile`, `remove_from_profile` and Dissolve Profile in `crates/sketch/src/profile.rs` and in the ribbon and the context menu
- [x] T032 [US3] Mark the open ends of a selected profile in `crates/ui-egui/src/canvas.rs`
- [x] T033 [US4] Update `docs/architecture.md` and the contracts of specifications 004, 011 and 016. Run the checks, the quickstart and an independent code review

- [x] T038 [US3] Add Stroke and Construction to the panel of a profile, with the mixed state (FR-044), in `crates/sketch/src/profile.rs`, `crates/ui-egui/src/controls.rs` and `crates/ui-egui/src/properties.rs`

**Stop point 2**: The user tests stage 2.

---

## Phase 8: User Story 7 - Create profiles automatically (P3, stage 3)

**Independent test**: quickstart, stage 3.

- [ ] T034 [US7] Add the settings window in `crates/ui-egui/src/settings.rs`, `menu_bar.rs` and `lib.rs`. Obey `Settings.auto_profile` in data-model.md. Update the contract of specification 003
- [ ] T035 [US7] Create profiles for new loops (research R11) in `crates/sketch/src/profile.rs` and `crates/ui-egui/src/lib.rs`

**Stop point 3**: The user tests stage 3.

---

## Phase 9: Verification

- [ ] T036 Measure SC-007 with an ignored release test in `crates/ui-egui/src/canvas.rs`
- [ ] T037 Run the full quickstart, take the screenshots at 1× and 2×, and write `specs/019-sketch-profiles/verification.md`

## Dependencies

```text
T001 → T002 → T003, T004 → T005, T006, T007 → T008 to T013 → T014 (stop)
     → T015, T016, T017 → T018 to T025 → T026, T027 → T028
     → T029 to T033 (stop) → T034, T035 (stop) → T036, T037
```

## Parallel work

T016 can run beside T015 and T017. In stage 1, most tasks change the same files, so one agent does them in sequence.

## First useful version

Stage 1 is useful alone: connected outlines without constraints. Stage 2 gives the profile with its fill.
