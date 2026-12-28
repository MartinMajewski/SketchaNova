# Validation guide for 038

Use a Mac and temporary copies of [Flange 01](../../assets/samples/README.md). Record the original preference and restore it after the tests.

## Build and automated checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
scripts/third-party-licenses.sh --check
cargo run -p sketchanova
cargo build --release -p sketchanova
```

## Manual checks

1. Start target/release/sketchanova directly. Repeat with a copy under a different file name. Verify the exact title SketchaNova.
2. In each mode, switch to Finder and back ten times. Record the title and menus on each return.
3. Use Settings to switch modes five times in each direction. Compare both bars with the [contract](contracts/menu.md). Check the old click areas and the tab position. Test a narrow window and a large interface size.
4. Restart once per mode. Verify the choice. Open Settings with ⌘ , and from the application menu.
5. Compare every command with the integrated menu. Test with no project, one page, two pages and two tabs. Verify disabled items and dynamic labels.
6. Make two separate changes. Use Undo once and verify one change remains. Test Redo and rapid shortcuts. Repeat in a name field. Verify that text Undo leaves project history intact.
7. Test a drag, a modal question and the Close Profile exception. Verify that a blocked command cannot run later.
8. Change two temporary projects. For each mode, test the native Quit item, ⌘ Q and window close. Also test integrated Quit when available.
9. Repeat with Cancel, Save All, Discard All, a cancelled save and an unwritable destination. Verify the files and open tabs after each result.
10. Capture both menu bars and Settings in each mode. Record the build label, macOS version and results. Verify unchanged menus on Windows and Linux when available.

Use automated fault injection for candidate construction failure and an incorrect installed menu. Verify recovery, the error message and a successful retry.
