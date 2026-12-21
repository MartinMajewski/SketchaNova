# Phase 0 research — Corporate design 01.2

The owner selected Oxanium and the soft glow on 2026-12-22.
The [specification](spec.md) defines the visible result.
The Second Brain catalogue preserves the comparison with Exo 2 and the original selection.

## Shared values

**Decision** — Add the new roles to the corporate token source before the first consumer change.
Use a minor version increment from 1.2.0 for the additive roles.
Keep the existing core values and the Vitrine red selection.

**Rationale** — The corporate repository owns the values.
Its instructions require a version increment and a copy in Vitrine.
The SketchCraft constitution requires local theme tokens.

**Alternatives** — A direct dependency on the corporate repository would prevent an independent build.
A global change to the selection colour would change Vitrine.

## Font

**Decision** — Bundle the unmodified static [Oxanium-SemiBold.ttf](https://github.com/googlefonts/oxanium/blob/a8f39e0c71186190027a093e9001459410192d1e/fonts/ttf/Oxanium-SemiBold.ttf) version 2.000.
Use the [licence from the same revision](https://github.com/googlefonts/oxanium/blob/a8f39e0c71186190027a093e9001459410192d1e/OFL.txt).

**Rationale** — The static file in preview 01.2 has the following SHA-256 value.
The application needs only weight 600.
A named font family preserves the current proportional fallback order and the monospaced family.

```text
e2d77ec4ee67b0152166adf5d6393360550a012c2066e0d4589053e14a733cdc
```

**Alternatives** — A system font can be absent or have a different version.
A variable font adds weights that the application does not use.
The owner selected Oxanium after comparison with Exo 2.
The text of a drawing is outside this decision.

## Class and state

**Decision** — Give the existing row icon a class tint only if the row has no explicit state tint.
Use a short mark on the category button for commands.

**Rationale** — The current `row_label` shares a tint between the name and the icon.
The layer and geometry callers already resolve the state.
The mark can identify Measure even when its commands are unavailable.

**Alternatives** — A permanent class tint would hide active, source or refused states.
A colour on each command would compete with the disabled appearance.
A colour on the stored stroke would change document data.

## Selection effect

**Decision** — Use clipped, static inset strokes with decreasing opacity.
Calibrate the falloff against the preview at both display densities.
Keep the edge and glow separate from the existing row frame.

**Rationale** — The preview uses a six-unit inner blur.
A bounded set of strokes can approximate the effect without a separate render pass.
Limit the effect to the selected label and the active project tab.

**Alternatives** — A window shadow extends beyond the control.
A global selection change would affect popups and other controls.
A pulse needs repeated repaints and conflicts with the steady effect.
