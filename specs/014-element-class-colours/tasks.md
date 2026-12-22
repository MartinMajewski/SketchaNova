# Tasks — Element class colours and Vitrine controls

## Phase 1 — Setup

- [X] T001 Verify the approved plan, checklist and Rust workspace in Cargo.toml.

## Phase 2 — Shared values

- [X] T002 Add the roles to corporate tokens.json, index.html and tokens.css. Verify the old values.
- [X] T003 Copy the verified file to Vitrine/assets/design-tokens.json. Run the theme tests.

## Phase 3 — US1 · P1 · Identify each row

Verify all three icon colours and the existing state overrides in the Layers panel.

- [X] T004 [US1] Test the class and state tints in crates/ui-egui/src/layers.rs and theme.rs.
- [X] T005 [US1] Apply the row role and tint rules from data-model.md in crates/ui-egui/src/layers.rs and theme.rs. Update ATTRIBUTION.md.

## Phase 4 — US4 · P1 · Find selections

Compare two project tabs, multiple selected labels and a hover at both densities.

- [X] T006 [P] [US4] Verify assets/fonts/oxanium/Oxanium-SemiBold.ttf and OFL.txt. Update NOTICE and ATTRIBUTION.md.
- [X] T007 [P] [US4] Test the font and glow in crates/ui-egui/src/theme.rs and layers.rs.
- [X] T008 [US4] Register the named family and bounded glow in crates/ui-egui/src/theme.rs.
- [X] T009 [US4] Apply the selected label and active project rules from data-model.md in crates/ui-egui/src/layers.rs and lib.rs.

## Phase 5 — US2 · P2 · Find categories

Verify four category marks in three modes without a command change.

- [X] T010 [US2] Test mark visibility and width boundaries in crates/ui-egui/src/ribbon.rs.
- [X] T011 [US2] Measure and paint category buttons per data-model.md in crates/ui-egui/src/ribbon.rs and theme.rs.

## Phase 6 — US3 · P3 · Recognize controls

Compare both titles and inactive, hover and active tool states.

- [X] T012 [P] [US3] Test and apply the card and title styles in crates/ui-egui/src/cards.rs and theme.rs.
- [X] T013 [P] [US3] Test and apply the tool priority from data-model.md in crates/ui-egui/src/ribbon.rs.

## Phase 7 — Verification

- [X] T014 Update docs/architecture.md and the earlier theme contract. Run the workspace checks.
- [X] T015 Run the interface checks from quickstart.md. Record screenshots and limits in verification.md.

## Dependencies and implementation strategy

Setup → shared values → US1 → US4 → US2 → US3 → verification.
Deliver US1 as the first independent change. Commit each story after its tests.
Within US1 and US2, compare reference screenshots while tests run.
Within US4, T006 and T007 are independent. In US3, T012 and T013 use separate files.
The [state rules](data-model.md) describe derived values only. There are no new stored fields.
