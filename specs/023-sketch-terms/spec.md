# Feature Specification: One name for a sketch, and a glossary in the Help menu

**Feature Branch**: `023-sketch-terms`

**Created**: 2026-12-23

**Status**: Implemented. The user approved this specification and the merge on 2026-12-23.

**Input**: User description (2026-12-23):

> Let us clear the terminology and write/correct it in the project's glossary. […] The grouping with the sheet of paper icon are "sketches" or "sketch" when singular. […]
>
> [As a separate feature], but the code and the project file definition also change to keep everything consistent.
>
> While doing the renaming change, add a glossary page into the Help menu of the app where the glossary is available to the user explaining the terminology.

## Terms

The [glossary](../../docs/glossary.md) gives the approved terms. In this document, "layer" is only the old name of a sketch, or a part of the names "layer tree" and "layers panel".

## User Scenarios & Testing

### User Story 1 - Read one name for a sketch (Priority: P1)

The user sees the word "sketch" for each row with the sheet symbol, in all parts of the application.

**Why this priority**: Two names for one thing cause misunderstandings between the user, the application and the documents.

**Independent Test**: Open Flange 01. Read the texts of the layer tree, the properties panel, the menus, the tools and the messages.

**Acceptance Scenarios**:

1. **Given** the layer tree, **When** the user adds a sketch, **Then** the button has the tooltip "Add sketch", the new row has the name "Sketch 1" or the next number, and the Edit menu shows "Undo Add Sketch".
2. **Given** one selected sketch, **When** the user looks at the properties panel, **Then** its title is "Sketch".
3. **Given** two selected sketches with the same parent, **When** the user opens the context menu, **Then** it contains "Group Sketches".
4. **Given** a locked active sketch, **When** the user points to a draw tool, **Then** the tooltip is "The active sketch is locked."
5. **Given** the panel at the left side, **When** the user looks at its title, **Then** the title is still "Layers".

### User Story 2 - Open old projects without a loss (Priority: P1)

The user opens a project from an earlier version and continues to work.

**Why this priority**: The project file changes. A loss of a drawing is not acceptable.

**Independent Test**: Open files of format 1 and format 2. Compare all contents. Save, and open them again.

**Acceptance Scenarios**:

1. **Given** a file of format 1 or 2, **When** the user opens it, **Then** all pages, groups, sketches, elements, constraints and projections are the same as before.
2. **Given** an old file with a sketch that has the name "Layer 1", **When** the user opens it, **Then** the sketch keeps this name.
3. **Given** an open project from an old file, **When** the user saves it to the same file, **Then** the application asks first, as today, because older versions cannot open the new file.
4. **Given** a new file, **When** an older version of the application opens it, **Then** the older version refuses it with its present message about a newer format.

### User Story 3 - Read the glossary in the application (Priority: P2)

The user wants to know the meaning of a term during the work.

**Why this priority**: The terms are the base for the communication with the application, but the drawing functions do not depend on the page.

**Independent Test**: Open Help, then Glossary. Compare the terms with the glossary file of the project.

**Acceptance Scenarios**:

1. **Given** the menu bar, **When** the user opens Help, **Then** the menu contains Glossary.
2. **Given** the open glossary, **When** the user reads an entry, **Then** the entry shows the term, its meaning and, if available, its other names and the symbol from the application.
3. **Given** a small window, **When** the glossary is open, **Then** the user can scroll to all entries and close the window.
4. **Given** the open glossary, **When** the user presses Esc, clicks Close or clicks outside, **Then** the window closes and the project does not change.

### Edge Cases

- **Name of the user that contains "Layer"**: it does not change.
- **Copied geometry from an older version**: a paste still operates.
- **Damaged old file**: the application refuses it with a reason and does not change the file.
- **SVG export**: a sketch stays an Inkscape layer in the file, because "layer" is the word of Inkscape. The options in the application use "sketch".
- **Saved width of the layers panel**: it stays after the update.
- **Active tool or text edit when the glossary opens**: the tool stays active. The edit ends, as for the Settings window.

## Requirements

### Functional Requirements

**Names**

- **FR-001**: All texts of the application MUST use "sketch" for a row with the sheet symbol. The word "layer" MUST be used only in "Layers", "layer tree" and "layers panel", and for the layers of Inkscape.
- **FR-002**: A new sketch MUST get the name "Sketch N". A new project MUST start with "Sketch 1".
- **FR-003**: Names that exist in a project MUST NOT change.
- **FR-004**: The code and the documents that describe the present state MUST use the terms of the glossary. Specifications of earlier features keep their text and get a note.

**Project file**

- **FR-005**: The project file MUST use the name "sketch" for a sketch. This MUST be a new format version, 3.
- **FR-006**: The application MUST open files of the formats 1 and 2 without a loss.
- **FR-007**: The application MUST NOT change an old file before the user saves it. The present question before this save stays.
- **FR-008**: The samples of the application MUST use the new format.
- **FR-009**: This feature MUST NOT change the geometry, the behaviour of a command or the look of the layer tree.

**Glossary**

- **FR-010**: The Help menu MUST contain Glossary. It replaces the entry "Coming later".
- **FR-011**: The glossary window MUST show the approved terms with their meaning, permitted other names and symbols.
- **FR-012**: The terms and meanings in the application and in the glossary file MUST be the same. An automatic check MUST fail if they are different.
- **FR-013**: The glossary MUST contain these terms: project, page, layer tree, group, sketch, active sketch, sketch element, profile, construction geometry, projection, control point, and step.
- **FR-014**: The entry "sketch" MUST tell the user that its earlier name was "layer".

### Glossary entries

| Term | Meaning |
|---|---|
| Project | All pages of one drawing. A project is one file. |
| Page | A sheet with its own size and its own layer tree. |
| Layer tree | The panel at the left side. It shows the groups, sketches and sketch elements of the page. Other names: layers panel, sketch layers, layers. |
| Group | A folder for sketches and other groups. |
| Sketch | A set of sketch elements that you can show, hide and lock together. Earlier name: layer. |
| Active sketch | The sketch that gets new sketch elements. The layer tree shows its name in blue. |
| Sketch element | One part of a sketch, for example a line, a circle or an arc. Other name: element. |
| Profile | A sketch element that connects other elements to one area. A closed profile can have a fill. |
| Construction geometry | Elements that help you to draw. The canvas shows them with dashed lines. |
| Projection | A linked copy of geometry from a different sketch of the same page. It follows its source. |
| Control point | A point of a selected element that you can drag. |
| Step | One change of the project that Undo can remove. |

### Changes to earlier specifications

| Specification | Rule | Change |
|---|---|---|
| 003 | FR-006, Help contains "Coming later" | FR-010 adds Glossary |
| 004, 019 | Project file, formats 1 and 2 | FR-005 adds format 3 |
| 004 to 022 | "Layer" as the name of a sketch | FR-001 replaces it |

## Success Criteria

- **SC-001**: No text of the application uses "layer" for a sketch.
- **SC-002**: 100% of the sample files and test files of the formats 1 and 2 open with the same content as before.
- **SC-003**: The user opens the glossary with two clicks.
- **SC-004**: All tests of the present behaviour pass with only changed names.

## Assumptions

- The glossary is in English, as all texts of the application.
- The glossary window has no search, no links and no help for commands.
- The new workflow of the Project tool is specification 024. This feature changes only the words of the tool.
- Constraints are not in the glossary, because the application does not apply them yet. The specification of the solver adds them.
