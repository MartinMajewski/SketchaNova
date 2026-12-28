# Verification of specification 035

On 2026-12-28, I checked code commit `b8a690a` on branch `035-rectangle-tool`.

## Checks

| Command | Result |
|---|---|
| `cargo fmt --all --check` | Pass |
| `CARGO_TARGET_DIR=target/lint cargo clippy --workspace --all-targets -- -D warnings` | Pass |
| `CARGO_TARGET_DIR=target/debugtest cargo test --workspace` | 653 passed, 0 failed, 11 ignored |
| `CARGO_TARGET_DIR=target/rel cargo build --release -p sketchanova` | Pass. The executable is `target/rel/release/sketchanova`. |

The three Cargo jobs used separate target directories in parallel. The executable contains the prompt for the opposite corner.

## Regression tests

- The model tests check all four directions, exact points, line order, satisfied constraints and one profile without a fill.
- A missing point, a short side and insufficient IDs leave the geometry and IDs unchanged.
- The first rectangle starts at a line end. The second rectangle starts at the opposite corner of the first rectangle.
  The test moves both shared points and checks all eight positions and all constraints.
- The tool tests check the prompts and a second corner with the same X or Y. They also check the size limit.
- The application tests check both ends with connections on and off, projected ends, and automatic profiles off.
  They check the step name, Undo, the active tool and a project file round trip in memory.
- The cancellation test checks Undo, a right-click and Escape. The target test includes hidden, locked and deleted sketches.
- The preview test checks both labels, clearance from the tool badge and the unchanged project.

## Changes to existing tests

Rectangle now has a tool cursor and the connection setting. The cursor and Circle panel tests include these checks.
The ribbon placeholder test uses Arc. The stale point test uses Arc as the replacement tool because Rectangle now starts a draw tool.
That test now checks both Line and Rectangle. The catalogue test checks both commands in Sketching, Sketch, Draw.

## Visual checks and limits

I used a temporary copy of Flange 01 in memory. A temporary CPU rasterizer drew the egui meshes offscreen at 1440 × 900 pixels.
I inspected the following pictures.

- The [preview](evidence/preview.png) shows the first corner at (20, 10) mm and the pointer at (165, 130) mm.
  The labels show 145.00 mm and 120.00 mm.
- The [completed rectangle](evidence/rectangle.png) shows the selected profile, the four lines in the open row and the four constraint symbols.
  Properties shows a closed profile without a fill.
- A separate 0.10 mm × 0.20 mm preview first showed the badge over part of the height.
  I increased the clearance and put the height below the right edge for short edges.
  The second check showed both labels in full. Only the two requested pictures are in the repository.

The labels use the precision of the other dimension labels. A card or the canvas boundary can hide a label.
The offscreen check does not test native GPU edge smoothing or the application build label.

## Acceptance

The coordinator examined the code and both pictures and ran the workspace checks again: 653 passed, 0 failed, 11 ignored.
The user tested the app and approved the merge on 2026-12-28. No separate independent review took place, as the approved plan specifies.
