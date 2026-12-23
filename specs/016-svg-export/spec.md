# Feature Specification: SVG export

**Feature Branch**: `016-svg-export`

**Created**: 2026-12-22

**Status**: Implemented. The user approved this specification on 2026-12-22.

**Changed by [specification 023](../023-sketch-terms/spec.md)**, FR-001: the texts of the options use "sketch" for a layer of the application. The file keeps the word "layer" of Inkscape.

**Input**: User description (2026-12-22), with a screenshot of the Export tab. The workspace button and the four format buttons show text characters as icons.

> New feature: SVG exporter. The currently opened and active project should have an SVG exporter that packs all layers into an SVG file (use layers in SVG if supported by the format).
>
> 1. Create an Export Icon for the Export Workspace instead of using an Unicode character.
> 2. Create an SVG Export icon for that utility
> 3. Plan and implement an export utility for SVG
>    1. Activating the SVG export opens up the properties panel to the right
>    2. The properties panel provides a list of exporting options, like e.g. including construction geometry into the export, yes or no. Other (propose to me) options that make sense
>    3. clicking export opens the save as dialog where the user can chose a filename and a saving destination
>    4. If exporting takes longer, show a progress bar in the properties panel.

## Clarifications

### Session 2026-12-22

- Q: Which content options are necessary in addition to construction geometry? → A: Hidden sketches, projected geometry and fills. Each option has a detailed tooltip. The tooltip of projected geometry clearly states that the geometry appears more than one time in the file. It also gives an example of the result, for example on a laser engraver.
- Q: Which output options are necessary? → A: The area (page or drawing) and the lines (as drawn or hairline). The user did not select "Connect lines into paths" or "Selection only".
- Q: What does one export contain if the project has more than one page? → A: The current page, in one file.

### Does the SVG format support layers?

The SVG standard has groups, but it has no layers. Inkscape reads a marked group as a layer, and other programs show the named groups in their object tree. Thus, the export writes each SketchCraft layer and each layer group as a named SVG group. It also adds the Inkscape layer mark. Programs that do not know the mark ignore it.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Export the current page as an SVG file (Priority: P1)

A maker completes a drawing and wants to cut it with a laser. The maker opens the Exporting workspace and clicks **SVG**. The properties panel shows the SVG export. The maker clicks **Export…**, selects a file name and a folder, and gets an SVG file with all visible layers.

**Why this priority**: This story is the purpose of the feature. Without it, no drawing leaves SketchCraft.

**Independent Test**: Open the sample project. Export the current page with the default options. Open the file in a browser and in Inkscape. Compare the size, the geometry and the layers with the drawing.

**Acceptance Scenarios**:

1. **Given** the Exporting workspace, **When** the user clicks SVG, **Then** the properties panel on the right shows the SVG export with an Export button and a Cancel button.
2. **Given** the SVG export panel, **When** the user clicks Export, **Then** the system save window opens with a proposed file name that ends in `.svg`.
3. **Given** the save window, **When** the user confirms a name and a folder, **Then** the app writes the file there and the panel shows the file name as the result.
4. **Given** the save window, **When** the user cancels it, **Then** the app writes no file and the panel stays open with the same options.
5. **Given** a page with layers and layer groups, **When** the user opens the file in Inkscape, **Then** the layers panel of Inkscape shows the same names, the same nesting and the same drawing order.
6. **Given** a circle with a radius of 10 mm at a known page position, **When** the user measures it in Inkscape, **Then** the circle has a radius of 10 mm, the same position on the page and the same orientation.
7. **Given** a project with two or more pages, **When** the user exports, **Then** the file contains only the current page.
8. **Given** the save fails, for example because the folder is read-only, **When** the export stops, **Then** the app shows the cause and an existing file at that location stays unchanged.

---

### User Story 2 - Set the export options (Priority: P2)

The maker needs different files for different uses: a cut file with thin lines and no fills, or a print file with the look of the drawing. The maker sets the options in the properties panel before the export. Each option has a tooltip that explains its effect.

**Why this priority**: The default options give a useful file. The options make the file fit the machine.

**Independent Test**: Use a drawing with construction geometry, a hidden layer, a projection and a filled polygon. Change one option at a time, export, and compare the files.

**Acceptance Scenarios**:

1. **Given** the SVG export panel opens for the first time after the app start, **When** the user looks at the options, **Then** each option has the default value from the option table.
2. **Given** an option, **When** the pointer stays on its label or its control, **Then** the tooltip shows the text from the option table.
3. **Given** "Construction geometry" is off, **When** the user exports, **Then** the file contains no construction geometry. **Given** it is on, **Then** the file contains it with dashed lines.
4. **Given** "Hidden sketches" is on, **When** the user exports, **Then** the file contains the hidden layers and elements, and they stay hidden in the file.
5. **Given** "Projected geometry" is off, **When** the user exports a page with a projection, **Then** each projected line is in the file one time, in its source layer.
6. **Given** "Fills" is off, **When** the user exports a filled polygon, **Then** the file contains only its outline.
7. **Given** the area is "Drawing" with a margin of 5 mm, **When** the user exports a rectangle of 40 × 20 mm made with thin lines, **Then** the file has a size of 50 × 30 mm plus the line width.
8. **Given** the lines are "Hairline", **When** the user exports, **Then** all lines in the file have the hairline width and keep their colours.
9. **Given** the options select no geometry, **When** the user looks at the panel, **Then** the Export button is disabled and its tooltip gives the reason.

---

### User Story 3 - See the progress of a long export (Priority: P3)

The maker exports a large pattern, for example a Voronoi pattern with very many lines. The panel shows a progress bar, and the app continues to react.

**Why this priority**: Usual drawings export immediately. The progress bar helps only for very large drawings.

**Independent Test**: Export a generated page with 100 000 lines. Watch the panel and move the canvas during the export.

**Acceptance Scenarios**:

1. **Given** an export that takes more than 0.5 seconds, **When** it continues, **Then** the properties panel shows a progress bar that moves from 0 to 100 %.
2. **Given** an export in progress, **When** the user pans the canvas, **Then** the app reacts as usual and the Export button is disabled.
3. **Given** an export in progress, **When** the user changes the drawing, **Then** the file contains the drawing as it was when the export started.
4. **Given** an export that takes less than 0.5 seconds, **When** it completes, **Then** no progress bar flashes.

---

### User Story 4 - Recognise the export commands by their icons (Priority: P2)

The Exporting workspace button and the SVG button show drawn icons that agree with the other icons of the app.

**Why this priority**: The text characters look like missing icons. The change is small and does not depend on the export.

**Independent Test**: Open both workspaces and the workspace menu. Compare the icons with the other icons of the ribbon.

**Acceptance Scenarios**:

1. **Given** the Exporting workspace is active, **When** the user looks at the workspace button and the workspace menu, **Then** Exporting has a drawn export icon and no text character.
2. **Given** the Export tab, **When** the user looks at the SVG command in the ribbon, in the category menu and in the command search, **Then** each place that shows command icons shows the drawn SVG file icon.
3. **Given** the disabled, hover or active state of a button, **When** the button shows, **Then** the icon has the same colour change as the other drawn icons.

### Edge Cases

- **Geometry outside the page**: With the area "Page", the file keeps this geometry, but a viewer shows only the page area. The tooltip of the area option tells the user about this effect.
- **Empty layers**: The file contains an empty layer, so that the layer list agrees with the project.
- **Names with special characters** (`<`, `&`, quotes, control characters, emoji): The file stays valid. Equal names of two layers are permitted.
- **Projection with a hidden or lost source**: If "Projected geometry" is off, the file does not contain this line, because its source is not in the file. The tooltip tells the user about this effect.
- **Point elements**: The export never contains Point elements, because they have no outline. A page with only Point elements has no exportable geometry.
- **Full or missing disk, missing permission**: The app shows the cause. No incomplete file stays at the selected location.
- **File name without `.svg`**: The app adds the extension. If this gives the name of an existing file, the app does not overwrite it without a confirmation.
- **The user changes the page or the project tab while the panel is open**: The panel uses the page that is now open. An export in progress is not affected.
- **The user closes the app during an export**: The selected location holds the complete new file or its earlier content.

## Requirements *(mandatory)*

### Functional Requirements

**Icons (Story 4)**

- **FR-001**: The Exporting workspace MUST show a drawn export icon in place of the text character.
- **FR-002**: The SVG command MUST show a drawn icon that identifies an SVG file.
- **FR-003**: Both icons MUST come from the icon family that the app uses today, and they MUST follow the same size and colour rules.

**Panel (Story 1)**

- **FR-004**: The SVG command MUST be available. DXF, DWG, PDF and the Laser category stay "Coming later".
- **FR-005**: The SVG command MUST show the SVG export in the properties panel on the right, in place of the selection settings.
- **FR-006**: The panel MUST contain the options, the Export button and the Cancel button. Cancel, `Esc`, a different tool or a change of the workspace MUST close the SVG export.
- **FR-007**: The Export button MUST open the system save window. The proposed name MUST be the project name. If the project has two or more pages, the page name MUST follow the project name.
- **FR-008**: After a successful export, the panel MUST show the name of the written file.
- **FR-009**: The export MUST NOT change the project and MUST NOT set its "not saved" mark.

**File content (Story 1)**

- **FR-010**: The file MUST contain the layers of the current page in the drawing order of the canvas.
- **FR-011**: Each layer and each layer group MUST be a named group with the same nesting. The file MUST mark them so that Inkscape shows them as layers.
- **FR-012**: The file MUST have a scale of 1:1 in millimetres. It MUST show the drawing with the same orientation as the canvas.
- **FR-013**: Lines, circles, arcs and polygons MUST be exact shapes of the format. The export MUST NOT approximate a circle or an arc with short lines.
- **FR-014**: Each element MUST keep its line colour, its opacity and its line width, unless an option changes them.
- **FR-015**: The file MUST NOT contain constraints, dimensions, the grid, the paper colour, the selection look or Point elements.
- **FR-016**: The file MUST be valid for each permitted name in a project.
- **FR-017**: If an export fails, an existing file at the selected location MUST stay unchanged, and the app MUST show the cause.
- **FR-018**: The app MUST NOT overwrite an existing file without a confirmation from the user.

**Options (Story 2)**

- **FR-019**: The panel MUST contain the options of the table below, with these defaults and these tooltip texts.
- **FR-020**: The app MUST keep the selected options until the user closes the app.
- **FR-021**: If the page has no geometry for the selected options, the Export button MUST be disabled and MUST show the reason.
- **FR-022**: The margin MUST use the project unit, MUST NOT be less than 0 and MUST show only when the area is "Drawing".

| Option | Values (default in bold) | Tooltip text |
|---|---|---|
| Construction geometry | on, **off** | "Construction geometry only helps you to draw. If you include it, the file contains it as dashed lines. A laser would cut or engrave these lines as part of the workpiece." |
| Hidden sketches | on, **off** | "Include sketches and elements that are hidden on the canvas. They stay hidden in the file, and you can show them in Inkscape, for example. Caution: some laser programs ignore the hidden state and cut this geometry." |
| Projected geometry | on, **off** | "Projected geometry is a copy of geometry from a different sketch. The file usually contains the source already. If you include projected geometry, the same line appears two or more times in the file, exactly on top of itself. Example: a laser cuts or engraves this line two times. This burns the edge, makes the cut wider and takes more time. Include it only if you use each sketch separately, or if the source sketch is hidden or deleted." |
| Fills | **on**, off | "Include the fill colours of closed shapes. Example: many laser programs engrave a filled area line by line and do not only cut its outline. Set this option to off for a file that you only want to cut." |
| Area | **Page**, Drawing | "Page: the file has the size of the page, and all positions on the page stay the same. Geometry outside the page stays in the file, but a viewer does not show it. Drawing: the file fits tightly around the exported geometry, plus the margin. The scale is 1:1 in the two cases." |
| Margin | **0 mm** | "The empty space between the exported geometry and the edge of the file, on all four sides." |
| Lines | **As drawn**, Hairline | "As drawn: each line keeps its width from the drawing. Hairline: all lines are 0.01 mm wide and keep their colours. Many laser programs cut only very thin lines and engrave thicker lines. Hairlines are almost invisible on a screen." |

**Progress (Story 3)**

- **FR-023**: If an export takes more than 0.5 seconds, the properties panel MUST show a progress bar with the completed part.
- **FR-024**: The app MUST react to the user during an export. A second export MUST NOT start before the first export stops.
- **FR-025**: The file MUST contain the drawing and the options from the time at which the export started.

### Key Entities

- **Export options**: The seven values of the option table. They belong to the running app, not to the project file.
- **Export job**: One export in progress: the drawing at the start time, the options, the target file, the completed part and the result.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: From the Sketching workspace, a user gets an SVG file with four clicks or fewer before the save window opens.
- **SC-002**: Each exported position and size agrees with the drawing to 0.001 mm or better.
- **SC-003**: The exported sample projects open without an error in Inkscape and in one browser, and the layer names, nesting and order agree in 100 % of the layers.
- **SC-004**: With the default options, no projected copy and no construction line is in the file.
- **SC-005**: A page with 1 000 elements exports in less than 0.5 seconds.
- **SC-006**: During the export of a page with 100 000 elements, the app does not stop its reaction for more than 0.1 seconds.
- **SC-007**: No text character stays as the icon of the Exporting workspace or of the SVG command.

## Assumptions

- The hairline width of 0.01 mm is a proposal. The laser programs of the user can need a different value.
- The page area is the default, because it keeps the positions of the workpiece.
- The export cannot be cancelled while it is in progress. An export is short, and a cancel function adds states to test.
- The icons of DXF, DWG and PDF stay as they are until those exports exist.
- SVG import, "Connect lines into paths", "Selection only", all pages in one export, kerf compensation and cut sequence are out of scope.
- The implementation starts from `main` after the merge of 014 and 015 (user decision, 2026-12-22).
