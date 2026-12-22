# Feature Specification: SketchaNova name and mark

**Feature Branch**: `018-sketchanova-name-and-mark`

**Created**: 2026-12-22

**Status**: Implemented, Story 4 open. The user requested the merge on 2026-12-22. The GitHub repository still has the old name.

**Input**: User description (2026-12-22): "merge 017 into main and start spec 018". Specification 017 records that this feature changes the name and the mark.

**Decisions of the user** (2026-12-22):

- The new name is **SketchaNova**.
- The mark is variant B, "Nova core": an S that goes through a red four-point star.
- The rename is complete. It includes the source code names and the GitHub repository.
- New projects get the new name as file extension. Old `.sketchcraft` files continue to open.
- The work starts now. A trademark search is a condition for the first public release.
- A fork that is distributed as its own product must use a different name and mark.
- Flange 01 becomes a standard sample, ships with the application and opens by default during development.
- The application mark becomes a second new sample, drawn in SketchaNova. The start tab Logo study goes away.

## Why the name changes

A different program with the name [sketchcraft](https://github.com/jasonsutter87/sketchcraft) exists. It is a 3D modeler in Rust that also reads and writes DXF. The risk of confusion is high.

The user rejected SketchWerk, Flatwerk, Planarist, Trueplane and the "-werk" names. The new name must operate in German and in English, and must connect the sketch with the neon look.

| Examined on 2026-12-22 | Result for SketchaNova |
|---|---|
| GitHub, crates.io, npm | No entry |
| App Store (US) | No entry with this name |
| `.com`, `.de`, `.app`, `.dev`, `.io` | No name server |
| Near names | The drawing apps Sketcha and Sketcha AI, some small SketchNova projects |
| Trademarks | Sketch B.V. has the word mark SKETCH for design software |

This was a web search, not a trademark search. A domain without a name server can still have an owner.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Continue with old work (Priority: P1)

A maker has projects and settings from SketchCraft. The maker starts SketchaNova and continues without a loss.

**Why this priority**: A rename must not cost data or settings.

**Independent Test**: Use a copy of Flange 01 in the old format and a copy of the old preferences. Open, change, save and export the project.

**Acceptance Scenarios**:

1. **Given** a `.sketchcraft` file, **When** the user opens it, **Then** the project is complete and no warning shows.
2. **Given** an open `.sketchcraft` file, **When** the user selects Save, **Then** the application writes the same path.
3. **Given** an open `.sketchcraft` file, **When** the user selects Save As, **Then** the dialog proposes the same file name with the extension `.sketchanova`.
4. **Given** the preferences of SketchCraft and no preferences of SketchaNova, **When** the application starts, **Then** it uses the old window size, interface size, pins and other settings.
5. **Given** geometry that the user copied in SketchCraft, **When** the user pastes it in SketchaNova, **Then** the geometry shows.

---

### User Story 2 - See the new name (Priority: P1)

A maker sees the name SketchaNova in each part of the application and in each new file.

**Why this priority**: This is the purpose of the feature.

**Independent Test**: Examine the window, all menus, dialogs, messages and one new file. Search the repository for the old name.

**Acceptance Scenarios**:

1. **Given** the application, **When** the user examines the window title, the menu bar, About, the dialogs and the messages, **Then** each one shows SketchaNova.
2. **Given** a new project, **When** the user saves it, **Then** the file has the extension `.sketchanova` and contains the new application name.
3. **Given** a file of a different application, **When** the user opens it, **Then** the message says that it is not a SketchaNova project.
4. **Given** the README, the licence files and the project documents, **When** a person reads them, **Then** they use the new name.

---

### User Story 3 - Recognize the application by its mark (Priority: P2)

A maker finds SketchaNova in the Dock or in the taskbar from its mark.

**Why this priority**: The application has no mark now. It shows the character `◆`. The name must be correct first.

**Independent Test**: Start the application. Compare the mark in the Dock, the menu bar and About with the drawings in `mark/`.

**Acceptance Scenarios**:

1. **Given** the application, **When** it operates, **Then** the Dock or the taskbar shows the mark on the dark tile with the neon glow. On Linux with Wayland, the system shows this icon only for an installed application. An installer is not part of this feature.
2. **Given** the menu bar and About, **When** they show the name, **Then** the mark is beside it in place of `◆`.
3. **Given** a mark of 24 pixels or smaller that the application draws, **When** it shows, **Then** it uses the small drawing with the thicker line and no glow. The operating system makes the small sizes of the application icon itself.

---

### User Story 4 - Find the project at its new address (Priority: P3)

A contributor opens the repository, or an old link, and finds SketchaNova.

**Why this priority**: The step changes a public address. It must be last, after all local work is complete.

**Independent Test**: Open the old address and the new address. Get the source code from each one.

**Acceptance Scenarios**:

1. **Given** the user confirmed the step, **When** the repository gets its new name, **Then** the new address operates and the old address redirects.
2. **Given** the local checkouts, **When** a developer gets or sends changes, **Then** they use the new address.

### User Story 5 - Start with Flange 01 and the mark (Priority: P2)

A developer or a tester starts the application and sees Flange 01 immediately.

The tester also finds the application mark as an editable drawing.

**Why this priority**: Flange 01 is the reference for each review and test. Now each person must find the file and open it.

**Independent Test**: Start the program from an empty folder, without the source code. Compare the active project with the results in the sample description.

**Acceptance Scenarios**:

1. **Given** the application, **When** it starts, **Then** Flange 01 is the first project tab and is active. Application mark, Mounting plate and Structure sample follow.
2. **Given** a program without the source code folder, **When** it starts, **Then** all four samples are available.
3. **Given** the changed sample, **When** the user selects Save, **Then** the application asks for a location, and the reference file stays unchanged.
4. **Given** a changed or closed sample, **When** the user starts the application again, **Then** Flange 01 shows its original state.
5. **Given** the sample Application mark, **When** the user opens its tab, **Then** the S and the star show as closed contours of lines and arcs, and the user can edit each element.
6. **Given** the sample Application mark, **When** the user exports it as SVG, **Then** the contours agree with the drawings in `mark/`.

### Edge Cases

- If preferences of the two names exist, the application uses the SketchaNova preferences and ignores the old ones.
- If the old preferences are damaged, the application starts with the standard settings.
- If the user types a file name with the extension `.sketchcraft` in Save As, the application keeps it.
- If a file has the old extension and the new content, or the opposite, it opens. The content decides, not the extension.
- If the application cannot read the included sample, it starts with the other samples and does not stop.
- If the user opens the Flange 01 file from the repository, it gets its own tab. Save then writes that file.
- If SketchCraft opens a file that SketchaNova saved, it refuses the file with its usual message. This is accepted, because SketchaNova replaces SketchCraft.

## Requirements *(mandatory)*

### Functional Requirements

**Name (Story 2)**

- **FR-001**: The name must be written `SketchaNova`. In identifiers and file extensions it must be `sketchanova`.
- **FR-002**: All text that the application shows must use the new name.
- **FR-003**: The name of the program and all source code packages must use the new name.
- **FR-004**: The README, the agent instructions, the constitution, the architecture document, the disclaimer and all licence files must use the new name.
- **FR-005**: The old name must stay only in these locations: the compatibility rules and their tests, specifications 001 to 017, this specification, and one sentence in the README about the earlier name.

**Compatibility (Story 1)**

- **FR-006**: The application must open project files that contain the old or the new application name. A file with a different application name must be refused.
- **FR-007**: The application must write the new application name in each saved file. The version of the file format must not change.
- **FR-008**: The Open dialog must show `.sketchanova` and `.sketchcraft` files. A new project must get `.sketchanova`.
- **FR-009**: Save must keep the path of an old file. Save As must propose the new extension. If the application adds an extension and a file with that name exists, it must ask before it replaces the file.
- **FR-010**: At the first start, the application must take the preferences of SketchCraft. It must not change or delete the old preferences. If the copy fails, the application must tell the user, and the next start must try again.
- **FR-011**: Paste must accept geometry from SketchCraft and from SketchaNova.

**Mark (Story 3)**

- **FR-012**: The mark must agree with the drawings in [`mark/`](mark/): the S in ice blue, the star in brand red, on a dark tile. A version for light tiles and a version in one colour must exist.
- **FR-013**: The application icon must show the mark with the neon glow. Its star uses the brighter red `#FF2A2A`, as in the approved study. The menu bar and About must show the mark without the glow.
- **FR-014**: The mark must be recognizable without colour.

**Licences**

- **FR-015**: `LICENSE-BRAND` must cover the name and the mark in addition to the icons. `NOTICE` must agree with it.
- **FR-016**: The terms are: a fork may use the mark only to refer to SketchaNova. A fork that is distributed as its own product must use a different name and mark. Unchanged copies may circulate with the name and the mark. The current terms for the command icons stay the same. The user must approve the final text before the merge.

**Samples (Story 5)**

- **FR-020**: The program must contain Flange 01 and the sample Application mark. It must not need separate files for them.
- **FR-021**: The two samples must also be project files in `assets/samples/`. The included sample and its file must have the same source, so that they cannot differ.
- **FR-022**: Until the first public release, each build must start with Flange 01 as the first and active tab. Application mark, Mounting plate and Structure sample follow. The start tab Logo study goes away.
- **FR-023**: The two included samples must open as unsaved projects without a file path.
- **FR-024**: The sample Application mark must contain the contours of the S and the star, and the centre lines as construction geometry. It must use only the current element types.
- **FR-025**: The drawings in `mark/` and the sample must have the same geometry. Thus the curves of the star become circular arcs in the drawings also. The look of the approved mark must stay.

**Repository and release (Story 4)**

- **FR-017**: The GitHub repository must get the name `SketchaNova`. This step must have a separate confirmation of the user, immediately before it.
- **FR-018**: No public release may use the new name before the user has the result of a trademark search at DPMA, EUIPO and USPTO. The README or the release instructions must record this condition.

**No change**

- **FR-019**: The geometry, the export output, the layout, the colours and the commands must stay the same. The start projects change only as FR-022 specifies.

### Key Entities

- **Project file**: Contains the format version, the application name and the project. Only the application name changes.
- **Preferences**: The settings of one user on one computer. They are not in the project file.
- **Mark**: One drawing with a standard version and a small version, for dark tiles, light tiles and one colour.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: Flange 01 in the old format opens, and its SVG export is identical before and after this feature.
- **SC-002**: The first start with old preferences keeps all settings. The old preferences file is identical before and after.
- **SC-003**: A search for the old name finds it only in the locations of FR-005.
- **SC-004**: The user recognizes the mark at 16, 24, 32 and 48 pixels and accepts a screenshot of the Dock, the menu bar and About.
- **SC-005**: All tests of the workspace pass, together with new tests for FR-006 to FR-011.
- **SC-006**: The old and the new repository address operate after Story 4.
- **SC-007**: After a start in an empty folder, the active project is equal to the Flange 01 file, and the second tab is equal to the Application mark file.

## Assumptions

- SketchCraft has no public release and no installer. Thus this feature adds no installer, no file association and no website.
- The user registers `sketchanova.com`, `.de`, `.eu` and `.app` (2026-12-22). This feature does not use the domains and adds no website. The user also decides about a trademark and a store name.
- The application cannot fill a contour of lines and arcs yet. Thus the sample shows the contours without a fill. A later specification can add this function.
- Logo study has the same content as Mounting plate. Thus its removal loses no test content.
- "During development" means the time before the first public release, not a type of build. The user tests release builds also. A later specification decides what a released application shows at its start.
- The local project folders keep their names. The user can change them later.
- The sample Flange 01 gets the new extension. A copy in the old format stays as a test file.
- A four-point star is also a usual symbol for AI functions. The user knows this and accepts it.
- Use [Flange 01](../../assets/samples/README.md) for the plan, the previews, the review and the tests.
