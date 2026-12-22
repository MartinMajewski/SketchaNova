# Quickstart: validate the name and the mark

## Preparation

Use a separate temporary home directory for each version. Never start one of the versions with the real home directory during these checks.

```sh
P="Library/Application Support/SketchCraft"
export OLD_HOME=$(mktemp -d) NEW_HOME=$(mktemp -d)
mkdir -p "$OLD_HOME/$P" "$NEW_HOME/$P"
cp ~/"$P/app.ron" "$OLD_HOME/$P/"
cp ~/"$P/app.ron" "$NEW_HOME/$P/"
shasum "$NEW_HOME/$P/app.ron"
```

1. Build the version before this feature in a separate directory. Start it with `HOME="$OLD_HOME"`.
2. Export an unchanged copy of Flange 01 as SVG with the standard options. Keep the file. Copy one circle of the layer Profile.
3. Run the checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
cargo build -p sketchanova
```

4. Start the new program from an empty directory:

```sh
bin="$PWD/target/debug/sketchanova"
(cd "$(mktemp -d)" && HOME="$NEW_HOME" "$bin")
```

## Checks

| Story | Step | Expected result |
|---|---|---|
| 1 | Export an unchanged copy of Flange 01 as SVG with the standard options. Do this first. | The file is identical to the file from the preparation. |
| 1 | Start with the old preferences. Close the program. | The window size, the interface size and the pins are the same. The checksum of the old file is the same after the program closed. |
| 1 | Make a third temporary home with only the old file and an empty, read-only new folder. Start. Then permit writing and start again. | The first start shows standard settings and a message. The second start has the old settings. |
| 1 | Open a copy of `crates/io/tests/fixtures/Flange 01.sketchcraft`. | The project is complete. No message shows. |
| 1 | Change it and select Save. | The same file changes. No new file shows. |
| 1 | Select Save As. | The dialog proposes `Flange 01.sketchanova`. |
| 1 | Save As with the name `Part.v2` while `Part.v2.sketchanova` exists. Cancel the question. | The system asks. The existing file does not change. |
| 1 | Make a new project. Paste the circle from the preparation. | The circle shows. |
| 2 | Examine the window title, the menu bar, About and the dialogs. | Each one shows SketchaNova. |
| 2 | Run the name check below. | No result |
| 3 | Look at the Dock. | The mark with the glow shows. Its size agrees with its neighbours. On Linux, do this check with X11. |
| 3 | Look at the menu bar and About at 1× and 2×. | The mark is beside the name and has its own colours. |
| 3 | Examine the mark at 16, 24, 32 and 48 pixels. | The user accepts it (SC-004). |
| 3 | Set the screen to monochrome. | The S and the star are clear. |
| 4 | After the confirmed rename, open the two addresses. Run `git ls-remote` with each address and `git remote -v`. | The old address redirects. The two lists are identical. Fetch and push use the new address. |
| 5 | Examine the tabs after the start. | Flange 01 (active), Application mark, Mounting plate, Structure sample |
| 5 | Change Flange 01 and select Save. | The dialog asks for a location. `git status` shows no change. |
| 5 | Export Application mark as SVG. Compare it with `mark/mark.svg`. | The contours agree. |

## Name check (FR-005)

```sh
git grep -n -i sketchcraft -- ':!specs' ':!crates/io' ':!apps/sketchanova/src/preferences.rs' \
  ':!crates/ui-egui/src/lib.rs' ':!README.md' ':!assets/samples/README.md'
```

Examine also the file names (`git ls-files | grep -i sketchcraft`) and the images outside `specs/`.

Examine the results in the excluded files by hand. Each one must be a compatibility rule, its test or the sentence about the earlier name.
