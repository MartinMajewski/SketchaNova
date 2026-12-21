# Implementation Plan: Element class colours and Vitrine controls

**Branch** `014-element-class-colours` · **Date** 2026-12-22 · [Approved specification](spec.md)

**Status** — Ready for owner review. Implementation has not started.

## Summary

Apply the corporate design from preview 01.2, option A, to SketchCraft.
Keep class identity, selection and tool state separate.
Supply static Oxanium SemiBold with the application.
Keep all visual changes in the user interface.

## Technical Context

| Item | Decision |
| --- | --- |
| Language and version | Rust 2024, stable, minimum 1.95 |
| Primary dependencies | Existing egui and eframe 0.37. No new crate. |
| Storage | One embedded font and its licence. No project, clipboard or preference changes. |
| Tests | Rust unit tests, egui frame tests, visual comparison at 1× and 2× |
| Platforms | Desktop application for macOS, Windows and Linux |
| Performance | Register the font once per context. Use bounded paint work per visible selection. No animation or extra repaint loop. |
| Constraints | Offline use, local theme tokens, no system Oxanium dependency |
| Scope | Five classes, four category marks, two titles, project tabs, selected labels and ribbon tool states |

## Constitution Check

[Constitution 1.2.0](../../.specify/memory/constitution.md) applies before research and after design.

| Principle | Before research | After design |
| --- | --- | --- |
| I. Precision | Pass | Pass. No change to model units, hit tests or output. |
| II. Spec before code | Pass. Owner approved the specification for planning. | Pass. Wait for plan approval before tasks and code. |
| III. Layers | Pass | Pass. All product logic stays in L5. |
| IV. Never crash | Pass | Pass. Use a verified embedded asset and existing fallbacks. No new panic paths. |
| V. Tests and scope | Pass | Pass. Test each story in the UI crate. Reuse existing state. |
| VI. Clean room | Pass | Pass. Record the source, copyright and OFL text. No new brand artwork. |

## Project Structure

### Documentation

- [Research and alternatives](research.md)
- [Data and state rules](data-model.md)
- [Interface contract](contracts/interface.md)
- [Validation guide](quickstart.md)

### Source code

Paths below refer to `crates/ui-egui/src/` unless specified otherwise.

| File | Responsibility |
| --- | --- |
| `theme.rs` | All colour, font, mark and glow values. Register the named font family. Share the inset paint routine. |
| `layers.rs` | Separate the icon tint from the name tint. Decorate the selected label only. |
| `ribbon.rs` | Measure and draw category marks. Apply local tool states to both icon paths. |
| `cards.rs` | Apply the display style in `side_header`. Keep the grip and controls. |
| `lib.rs` | Style project names and the lower edge of the active project tab. Keep the shared section heading unchanged. |
| `assets/fonts/oxanium/` at the repository root | Static `Oxanium-SemiBold.ttf` and upstream `OFL.txt` |
| Root `ATTRIBUTION.md`, `NOTICE` and `docs/architecture.md` | Record sources, licence, token version, font scope and fallback behaviour. |

### Integration order

1. After plan approval, create the task list. Record the corporate token dependency as a prerequisite.
2. Before consumer edits, publish the additive roles locally in the corporate token repository under its own workflow.
3. Update its CSS and the Vitrine token copy under their applicable rules. Verify that existing Vitrine values stay unchanged.
4. Record the actual token revision in SketchCraft. Copy the approved values into its theme. Keep each product build independent.
5. Deliver Story 1 first. Test class identity and existing state tints.
6. Deliver Story 4 next. Add the font, credits and glow. Test the selection and active tab.
7. Deliver Story 2. Test category marks and width changes.
8. Deliver Story 3. Apply the card surface, heading style and local tool states. Test the combined result.

Keep each story independently testable. Commit each story with its tests and task updates.
For the first change to an earlier contract, add a reference to specification 014 in the same commit.
Keep the command catalogue unchanged. No command changes location.
The shared token prerequisite changes data only. It adds no Vitrine interface feature.

## Complexity Tracking

No constitutional exception is necessary.
