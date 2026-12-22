# Quickstart: validate the name and the mark

## Preparation

1. Build the version before this feature. Export Flange 01 as SVG and keep the file.
2. Make a temporary home directory. Copy the old preferences into it:

```sh
export TEST_HOME=$(mktemp -d)
mkdir -p "$TEST_HOME/Library/Application Support/SketchCraft"
cp ~/"Library/Application Support/SketchCraft/app.ron" "$TEST_HOME/Library/Application Support/SketchCraft/"
shasum "$TEST_HOME/Library/Application Support/SketchCraft/app.ron"
```

3. Run the checks:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
cargo build -p sketchanova
```

4. Start the program from an empty directory with the temporary home directory:

```sh
bin="$PWD/target/debug/sketchanova"
(cd "$(mktemp -d)" && HOME="$TEST_HOME" "$bin")
```

**Do not start the new version with the real home directory before the user test.** The first start copies the preferences one time only.

## Checks

| Story | Step | Expected result |
|---|---|---|
| 1 | Start with the old preferences. | The window size, the interface size and the pins are the same. The checksum of the old file is the same. |
| 1 | Open a copy of `crates/io/tests/fixtures/Flange 01.sketchcraft`. | The project is complete. No message shows. |
| 1 | Change it and select Save. | The same file changes. No new file shows. |
| 1 | Select Save As. | The dialog proposes `Flange 01.sketchanova`. |
| 1 | Copy geometry in the version before this feature. Paste it. | The geometry shows. |
| 1 | Export Flange 01 as SVG. | The file is identical to the file from the preparation. |
| 2 | Examine the window title, the menu bar, About and the dialogs. | Each one shows SketchaNova. |
| 2 | Run the name check below. | No result |
| 3 | Look at the Dock. | The mark with the glow shows. Its size agrees with its neighbours. |
| 3 | Look at the menu bar and About. | The mark is beside the name. |
| 3 | Set the screen to monochrome. | The S and the star are clear. |
| 4 | After the confirmed rename, open the two addresses. Run `git fetch`. | The new address opens, the old address redirects, and `git fetch` operates. |
| 5 | Examine the tabs after the start. | Flange 01 (active), Application mark, Mounting plate, Structure sample |
| 5 | Change Flange 01 and select Save. | The dialog asks for a location. `git status` shows no change. |
| 5 | Export Application mark as SVG. Compare it with `mark/mark.svg`. | The contours agree. |

## Name check (FR-005)

```sh
git grep -n -i sketchcraft -- ':!specs' ':!crates/io' ':!apps/sketchanova/src/preferences.rs' \
  ':!crates/ui-egui/src/lib.rs' ':!README.md' ':!assets/samples/README.md'
```

Examine the results in the excluded files by hand. Each one must be a compatibility rule, its test or the sentence about the earlier name.
