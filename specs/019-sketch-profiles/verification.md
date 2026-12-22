# Verification: Sketch profiles

**Date**: 2026-12-23, macOS

## Automatic checks

- `cargo fmt`, `cargo clippy` with `-D warnings` and `scripts/third-party-licenses.sh --check` pass.
- All 382 workspace tests pass. Before this feature, there were 316.
- One timing test runs only on request in a release build.

## Success criteria

| Criterion | Result |
|---|---|
| SC-001 | One edge, Create Profile and Fill give the filled profile. Checked with the Mounting plate. |
| SC-002 | A ring of 20 arcs stays connected after 1 000 drags, with 0 constraints. The end error is less than 0.001 mm. |
| SC-003 | Equal ends: no point moves. Other gaps: no end moves by more than 0.001 mm, or the command is refused. |
| SC-004 | Five old project files, 27 exports with three option sets: identical text before and after the feature. |
| SC-005 | Two profiles with a common edge: seven lines in the file, each one time. |
| SC-006 | Plate with a round corner and a hole: the area agrees to 0.01%. |
| SC-007 | One drag step with 1 000 elements in 100 filled profiles: median 1 ms. Limit: 16 ms. |
| SC-008 | The tests of each refused command compare the project before and after. |

## Inkscape

Inkscape opened the exported plate as one object with the exact corner and the hole. The file with two adjacent profiles shows the common edge one time.

## Tests by the user

The user tested each stage on 2026-12-22 and 2026-12-23. These changes came from the tests:

- A line connects if Snap grid puts its end on an existing end point.
- A draw tool stays active after each shape.
- The icon of a profile has the Modify colour. The icon of the active layer keeps the Layer colour.
- A profile has the settings Stroke and Construction with a mixed state (FR-044).

## Independent reviews

Models of a different family reviewed the specification, the plan and the code.

| Subject | Reviewer | Findings | Result |
|---|---|---|---|
| Specification | Gemini | 14 | 13 corrected. The user decided on the division. |
| Plan | GPT | 12 | Corrected |
| Stage 1 | GPT | 10 | Corrected |
| Stage 2 | Gemini | 12 | Corrected |
| Final code | GPT | 10 | Corrected |

**Limit**: No reviewer examined the corrections of the final review. New tests examine them. Two of these tests ran also without the correction and failed, as expected.

## Known limits

- A selection of all 1 100 elements needs about 22 ms for one drag step.
- A drag does not keep a Tangent constraint. The constraint solver does not exist yet.
- Lines that cross without a common end point do not make a profile.
- Windows and Linux had no visual check.

## Captures

| File | Content |
|---|---|
| [profile-1x.webp](evidence/profile-1x.webp), [profile-2x.webp](evidence/profile-2x.webp) | The filled plate with its rows in the layer tree |
| [open-1x.webp](evidence/open-1x.webp) | An open profile with the marks at its ends |
| [settings-1x.webp](evidence/settings-1x.webp) | The settings window |
| [icons.png](evidence/icons.png) | The four new icons, approved on 2026-12-22 |
