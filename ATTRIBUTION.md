# Attribution

| What | From | Licence | Where |
|---|---|---|---|
| Cursor steps and the correction of a drag | [SolidCraft `crates/sketch/src/cursor.rs` at `80b6a368753a2e63836b88cb6806eae6cc8507fd`](https://github.com/tangency-labs/solidcraft/blob/80b6a368753a2e63836b88cb6806eae6cc8507fd/crates/sketch/src/cursor.rs) | MIT OR Apache-2.0 | `crates/sketch/src/solver.rs` |
| Constraint errors, local equations and iteration | [SolidCraft `crates/sketch/src/solver.rs` at `80b6a368753a2e63836b88cb6806eae6cc8507fd`](https://github.com/tangency-labs/solidcraft/blob/80b6a368753a2e63836b88cb6806eae6cc8507fd/crates/sketch/src/solver.rs) | MIT OR Apache-2.0 | `crates/sketch/src/solver.rs` |
| Dense matrix, elimination, rank and tests | [SolidCraft `crates/sketch/src/linalg.rs` at `80b6a368753a2e63836b88cb6806eae6cc8507fd`](https://github.com/tangency-labs/solidcraft/blob/80b6a368753a2e63836b88cb6806eae6cc8507fd/crates/sketch/src/linalg.rs) | MIT OR Apache-2.0 | `crates/sketch/src/linalg.rs` |
| Workspace layout idea (layered `crates/*`, `apps/*`), "never crash" and "colours from tokens" rules, and constraint (193,99,88) colour | [SolidCraft](https://github.com/tangency-labs/solidcraft) | MIT OR Apache-2.0 | `Cargo.toml`, `AGENTS.md`, `crates/ui-egui/src/theme.rs` |
| Structure and wording of the licence files: `NOTICE`, `DISCLAIMER.md`, `LICENSE-BRAND` outline, `THIRD-PARTY-LICENSES.txt` header | [SolidCraft](https://github.com/tangency-labs/solidcraft) | MIT OR Apache-2.0 | adapted for SketchaNova |
| Design ideas for the data model: shared points with ids, linked projected geometry, arc by centre and end points, format number with a chain of migration steps | [SolidCraft](https://github.com/tangency-labs/solidcraft) | MIT OR Apache-2.0 | `crates/sketch`, `crates/doc`, `crates/io` |
| Design idea for profiles: a stored area refers to the ids of its curves, and the curves stay independent. No code is copied. | [SolidCraft](https://github.com/tangency-labs/solidcraft) (Apache-2.0) and the public [Figma documentation](https://developers.figma.com/docs/plugins/api/VectorNetwork/) | Idea only | `crates/sketch/src/profile.rs` |
| Spec-driven workflow templates and commands | [GitHub Spec Kit](https://github.com/github/spec-kit) | MIT | `.specify/`, `.agents/commands/` |
| UI toolkit | [egui / eframe](https://github.com/emilk/egui) | MIT OR Apache-2.0 | dependency |
| Application mark (3 files) | SketchaNova contributors | LicenseRef-SketchaNova-Brand | `assets/brand/`; used by `scene_tree_icons.rs`, `menu_bar.rs` |
| Original icon artwork (50 files) | SketchaNova contributors | LicenseRef-SketchaNova-Brand | `assets/icons/scene-tree/arc.svg`, `assets/icons/commands/` |
| Icons (73 files, fill changed to white). Copyright (c) 2023 Phosphor Icons | [Phosphor Icons 2.1.1](https://github.com/phosphor-icons/core) | MIT | `assets/icons/phosphor/`; used by `scene_tree_icons.rs`, `ribbon.rs`, `hand_cursor.rs`, `layers.rs`, `cards.rs`, `canvas.rs`, `lib.rs` |
| Brand colours, type and radii, design tokens v1.4.0 | MartinMajewski.net: the corporate `tokens.json` v1.4.0 and https://www.martinmajewski.net/styles.css | Project owner's own brand values | `crates/ui-egui/src/theme.rs` |
| Separate the SVG masters, row roles and texture cache | [SolidCraft, revision 3e8251a58b](https://github.com/tangency-labs/solidcraft/tree/3e8251a58b), `crates/look/src/icons.rs` and `crates/ui-egui/src/icons.rs` | MIT OR Apache-2.0 | `crates/ui-egui/src/scene_tree_icons.rs` |
| Oxanium Regular and SemiBold 2.000 | [The Oxanium Project Authors](https://github.com/googlefonts/oxanium/tree/a8f39e0c71186190027a093e9001459410192d1e) | SIL OFL 1.1 | `assets/fonts/oxanium/`, application interface |
