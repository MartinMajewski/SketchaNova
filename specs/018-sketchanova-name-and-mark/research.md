# Research: SketchaNova name and mark

All tests ran on 2026-12-22 in temporary directories on macOS.

## R1. Rename in one automatic step

**Decision**: Replace `sketchcraft` with `sketchanova` and `SketchCraft` with `SketchaNova` in all tracked files outside `specs/`. Then restore the compatibility names by hand.

**Reason**: A test on a copy of the repository changed only the names of the six own packages in `Cargo.lock`. All 449 packages and their versions stayed. `cargo fmt` found no difference.

**Exceptions**: The script writes `THIRD-PARTY-LICENSES.txt` again. Symbolic links stay. `crates/io/tests/fixtures/format-1-sample.json` stays unchanged, because it is a file of the old application. `specs/001` to `specs/017` stay as history.

## R2. One commit for the name and the compatibility

**Decision**: The new application name, the preferences step and the acceptance of old files are in the same commit.

**Reason**: `eframe` makes the preferences folder from the application name. If a version with the new name starts without the preferences step, it creates new preferences. The later step then finds them and does not copy the old ones.

## R3. Preferences

**Decision**: Before the window opens, copy `app.ron` from the old folder to the new folder, but only if the new file does not exist. Use `eframe::storage_dir` for the two folders. Write to a temporary file with a unique name in the new folder, then rename it. Do this before `eframe::run_native`, because `eframe` reads the preferences before it creates the application.

**Reason**: `eframe::storage_dir` is public and gives the correct folder on macOS, Windows and Linux. The complete file contains the window position, the interface size and the pins. `eframe` uses standard values if it cannot read the file, so a damaged file needs no special rule.

**If the copy fails**: Write a message to the error output. Use a temporary `persistence_path` in a new folder for this run, so that `eframe` does not create the new file with standard values. Remove the folder at the end. The same rule applies if the new file is not readable or is a symbolic link to the old file. The next start tries again.

**Limit**: If two instances start for the first time at the same moment, the second can replace the first copy. The two copies come from the same file, so the loss is one window position at most.

**Alternative**: Keep the old folder with `persistence_path`. Rejected, because the old name then stays on the computer of each user.

## R4. Project file and clipboard

**Decision**: Write `"app": "SketchaNova"`. Accept this name and `"SketchCraft"`. Keep format version 1. For the clipboard, write the key `sketchanova_geometry` and accept the old key also. The reader examines the key in two places, first for the version and then for the content. The two places must accept the old key.

**Reason**: The structure of the project does not change, so a new format version gives no value. It also starts the upgrade question at each save of an old file.

**Consequence**: SketchCraft cannot open a new file. The specification accepts this.

## R5. The mark as contours

**Decision**: Draw the mark with closed contours of lines and circular arcs. The current drawings used a wide line, a mask and Bézier curves. The new drawings replace them in [`mark/`](mark/).

**Reason**: FR-025 requires the same geometry in the drawings and in the sample. The application has lines and arcs, but no Bézier curves and no masks. A star edge with an arc of radius 21.587 differs from the approved curve by 0.03 units of 96. The two versions look identical side by side.

`resvg` in the application drew the glow correctly with the current features. It took 9 ms at 512 pixels.

**Direction of the arcs**: The model draws each arc counter-clockwise with Y up, and it uses only the angle of the end point. Thus three arcs of each hook need their start and end in the opposite sequence. The sample also needs the exact intersection points. Rounded values leave a gap of 0.00005 mm at two joints ([contracts/mark.md](contracts/mark.md)).

The small drawing has a line of 11 units and a star of 18 units. The first version had a small notch at each end of the line. The new version has none.

## R6. Application icon

**Decision**: `app_icon()` in `ui-egui` gives a square image of 512 pixels from `app-icon.svg`. The application gives it to `ViewportBuilder::with_icon`. On macOS, the image gets a margin of 12 units on each side.

**Reason**: Applications in the macOS Dock use approximately 80 % of the icon area. Without the margin, the icon is larger than its neighbours.

**Limit**: `eframe` accepts one image. The operating system scales it for the taskbar and the window title. The small drawing is thus not possible there. An installer can supply all sizes later. On Linux with Wayland, `winit` ignores the icon of the window. The desktop shows the icon only for an installed application. X11, Windows and macOS show it.

The renderer gives premultiplied colours, but the icon data needs straight colours. The function converts them.

If the image cannot be made, the application starts with the standard icon of `eframe`.

## R7. Start projects

**Decision**: `include_str!` puts the two project files of `assets/samples/` into the program. `SketchApp::with_fonts` opens them, because the program and the tests both use this function. It calls `from_json` and `Tab::new`, so the tabs have no path. If one cannot open, the other tabs still open.

**Reason**: The file in the repository is the only source, so the two versions cannot differ (FR-021). The two files are smaller than 40 KB.

**Tests**: Some of the 28 calls of `SketchApp::new` need the content of Mounting plate in the first two tabs. Only these tests get a helper. New tests examine the real start projects, each invalid file alone, and the two invalid files together.

## R8. Save As

**Decision**: If the project has a file, Save As proposes the name of that file with the new extension. If not, it proposes the project name. The dialog accepts the two extensions. If the name has neither, the application adds `.sketchanova`. If that file exists, the dialog opens again with the complete name, so that the system asks before it replaces the file. The SVG export already has this loop. The current Save As does not have it, so it can replace a file on Linux with no question.

**Reason**: Now the dialog always proposes the project name. The specification requires the file name. The filter is one list with the new extension first and the old extension second. macOS and Windows add the first extension or show a message. Linux adds nothing. Thus the application examines the returned path, with no difference between capital and small letters.

## R9. Repository name

**Decision**: Do this step after the local merge and after a separate confirmation. The sequence is: check the repository on GitHub, rename it, change the remote address, push.

**Reason**: The new documents contain the new address. If the push comes first, the published links do not operate until the rename. The repository is public. It has no fork, no release, no open issue and no website. GitHub redirects the old address for the web and for Git.

The three local worktrees share one Git configuration, so one change of the remote address is sufficient. The push also needs the permission of the user. Before this feature, `main` already has ten commits that are not on GitHub, with specification 017. The push publishes them also.
