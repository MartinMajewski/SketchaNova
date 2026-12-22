# Implementation plan for SketchCraft revision 01.4

**Branch** `015-interface-wide-oxanium` · **Date** 2026-12-22 · [Approved specification](spec.md)

**Status** — The owner approved the specification, including group-only selection. The owner approved the implementation plan on 2026-12-22.

## Summary

Apply Oxanium to the full application interface. Extend the existing soft glow to active controls and focus.
Replace label selection with one indented row response. Keep each child control independent.
Use [Flange 01](../../assets/samples/README.md) for the plan, previews, reviews and tests.

## Technical context

| Item | Decision |
| --- | --- |
| Product | Rust 2024 desktop application, minimum Rust 1.95, egui and eframe 0.37 |
| Platforms | macOS, Windows and Linux |
| Dependencies | Existing UI stack and static Oxanium Regular 2.000. No new crate. |
| Storage | One optional group ID per tab. No file, clipboard or preference migration. |
| Performance | Load fonts once per context. Use at most six glow bands per decorated control. No animation or continuous repaint. |
| Scope | Four user stories, all application text and active controls, full Layers rows |
| Tests | Same-crate Rust tests, egui input and paint tests, native visual checks at 1× and 2× |
| Constraints | Offline fonts, existing theme tokens, 960 × 600 minimum window, unchanged document geometry |

## Constitution check

[Constitution 1.2.0](../../.specify/memory/constitution.md) applies before research and after design.

| Principle | Before | After design |
| --- | --- | --- |
| Precision | Pass | Pass. Only presentation changes. The model stays in millimetres. |
| Spec before code | Pass | Pass. Approval of this plan precedes tasks and implementation. |
| Layer boundaries | Pass | Pass. Application changes remain in the L5 UI crate. |
| Error handling | Pass | Pass. Keep fallback fonts and validate IDs. No new panic paths. |
| Tests and scope | Pass | Pass. Extend existing frame tests and use the native reference project. |
| Clean room | Pass | Pass. Use the same OFL source as SemiBold and update the credits. |

## Project structure

### Documentation

- [Research](research.md) records font checks, drag semantics and the independent review.
- [Data model](data-model.md) defines selection ownership and state transitions.
- [Interface contract](contracts/interface.md) defines paint order, input ownership and layout.
- [Validation guide](quickstart.md) covers SC-001 through SC-007.

### Source code

All Rust paths below are relative to `crates/ui-egui/src/`.

| Area | Files | Responsibility |
| --- | --- | --- |
| Type and light | `theme.rs`, `cards.rs` | Font families, text styles, clipping, focus and shared glow |
| Application | `lib.rs`, `menu_bar.rs` | Tab state, page resets, headings, dialogs and menus |
| Commands and fields | `ribbon.rs`, `properties.rs`, `page_strip.rs` | Caption metrics, active controls, inputs, toggles and coordinates |
| Tree | `layers.rs`, `scene_tree_icons.rs` | Row layout, control bounds, input, selection, drag cues and icon priority |
| Canvas | `canvas.rs` | Verify annotation fonts and selection transitions. Preserve the sheet paint rules. |

Add the Regular face under `assets/fonts/oxanium/`. Keep the shared OFL text. Update NOTICE and ATTRIBUTION.md.
Update architecture references and cross-link the affected 011, 013 and 014 contracts after implementation.

## Delivery sequence after approval

1. **US1 · Type** — Establish the flange baseline. Test both font families, fallback, measurements and narrow layouts. Apply the type rules.
2. **US2 · Active controls** — Extend the existing glow helper. Test selected, disabled and hover states across menus, tools, tabs and options.
3. **US3 · Focus** — Add keyboard and editor focus. Test combined states, caret visibility and focus removal.
4. **US4 · Tree** — Test control isolation and group selection first. Replace borders, route body clicks and apply full-box paint.
   Update previous border tests to check physical offsets. Retain the drag, projection, lock and grouping regression cases.
5. **Verification** — Run the complete matrix and record screenshots, differences and unavailable checks. Keep generated licence files unchanged unless dependencies change.

Commit each story separately. Check the [approved outcomes](spec.md#success-criteria) before review.

## Complexity tracking

No constitutional exception is necessary. No new public API, command, preference or persistent document field is necessary.
