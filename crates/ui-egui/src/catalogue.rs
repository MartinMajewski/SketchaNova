//! The command catalogue: workspaces, ribbon tabs, categories and commands.
//! This is the source of `specs/002-ribbon-structure/contracts/command-catalogue.md`.
//! Change both in the same commit (FR-033).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Starts an interaction on the canvas.
    Tool,
    /// Changes the document immediately.
    Action,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// The "enabled" state of FR-008. A click makes the command the active tool.
    Placeholder,
    /// Planned. The command shows, but does not start.
    ComingLater,
    /// The command works. A click makes a tool the active tool (spec 002, catalogue contract).
    Implemented,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    TextEdit,
}

pub struct Command {
    pub label: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub kind: Kind,
    pub shortcut: Option<&'static str>,
    pub synonyms: &'static [&'static str],
    pub heading: Option<&'static str>,
    pub status: Status,
    /// The entity kinds for the context menu. `"all"` = all kinds.
    pub input: &'static [&'static str],
}

pub struct Category {
    pub name: &'static str,
    pub commands: &'static [Command],
    pub promoted: &'static [&'static str],
}

pub struct RibbonTab {
    pub name: &'static str,
    /// `None` = a fixed tab.
    pub context: Option<Context>,
    pub categories: &'static [Category],
}

pub struct Workspace {
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
    pub tabs: &'static [RibbonTab],
}

use Kind::{Action as A, Tool as T};
use Status::{ComingLater as L, Implemented as I, Placeholder as P};

const fn c(
    label: &'static str,
    icon: &'static str,
    kind: Kind,
    status: Status,
    description: &'static str,
) -> Command {
    Command {
        label,
        icon,
        description,
        kind,
        shortcut: None,
        synonyms: &[],
        heading: None,
        status,
        input: &[],
    }
}

impl Command {
    const fn syn(mut self, synonyms: &'static [&'static str]) -> Self {
        self.synonyms = synonyms;
        self
    }
    const fn head(mut self, heading: &'static str) -> Self {
        self.heading = Some(heading);
        self
    }
    const fn on(mut self, input: &'static [&'static str]) -> Self {
        self.input = input;
        self
    }
}

const ARCS: &[&str] = &["line", "arc", "circle"];
const SHAPES: &[&str] = &["polygon", "circle"];
const ALL: &[&str] = &["all"];

const DRAW: Category = Category {
    name: "Draw",
    promoted: &["Line", "Rectangle", "Circle", "Arc"],
    commands: &[
        c(
            "Line",
            "╱",
            T,
            I,
            "Draw a straight line between two points.",
        )
        .syn(&["segment"]),
        c("Rectangle", "▭", T, P, "Draw a rectangle from two corners.").syn(&["box", "square"]),
        c(
            "Circle",
            "○",
            T,
            P,
            "Draw a circle from its centre and radius.",
        )
        .syn(&["round"]),
        c("Arc", "◠", T, P, "Draw a part of a circle.").syn(&["curve"]),
        c("Polyline", "⌇", T, L, "Draw a chain of connected lines.").syn(&["path"]),
        c(
            "Polygon",
            "⬡",
            T,
            P,
            "Draw a regular polygon with a number of sides.",
        )
        .syn(&["hexagon"]),
        c(
            "Ellipse",
            "⬭",
            T,
            L,
            "Draw an ellipse from its centre and two radii.",
        )
        .syn(&["oval"]),
        c("Slot", "⊂⊃", T, L, "Draw a slot with two round ends."),
        c("Spline", "∿", T, P, "Draw a smooth curve through points.").syn(&["bezier", "curve"]),
        c("Point", "•", T, P, "Put a point on the sketch."),
        c("Text", "T", T, P, "Put text on the sketch.").syn(&["label", "font"]),
        c(
            "Helper Geometry",
            "⊹",
            T,
            P,
            "Draw a guide that helps the construction and is not exported.",
        )
        .syn(&["construction", "guide"]),
        c("Centre Line", "⊺", T, L, "Draw a centre line for symmetry.").syn(&["axis"]),
        c("Voronoi", "⬢", T, P, "Make Voronoi cells from points.")
            .syn(&["cells"])
            .head("Generators"),
        c(
            "Gear",
            "⚙",
            T,
            P,
            "Make a gear outline from its parameters.",
        )
        .syn(&["cog"])
        .head("Generators"),
        c("Spiral", "@", T, P, "Make a spiral from its parameters.").head("Generators"),
        c(
            "Lattice",
            "#",
            T,
            P,
            "Make a lattice pattern from its parameters.",
        )
        .syn(&["grid", "mesh"])
        .head("Generators"),
        c(
            "Function Curve",
            "ƒ",
            T,
            L,
            "Make a curve from a mathematical function.",
        )
        .syn(&["equation", "plot"])
        .head("Generators"),
    ],
};

const MODIFY: Category = Category {
    name: "Modify",
    promoted: &["Trim", "Extend", "Offset", "Fillet"],
    commands: &[
        c(
            "Trim",
            "✂",
            T,
            P,
            "Remove the part of an element between two intersections.",
        )
        .syn(&["cut"])
        .on(ARCS),
        c(
            "Extend",
            "⇥",
            T,
            P,
            "Make an element longer to the next element.",
        )
        .syn(&["lengthen"])
        .on(&["line", "arc"]),
        c(
            "Offset",
            "⧉",
            T,
            P,
            "Make a copy of an element at a constant distance.",
        )
        .syn(&["parallel copy"])
        .on(&["line", "arc", "circle", "polygon"]),
        c(
            "Fillet",
            "◜",
            T,
            P,
            "Make a round corner between two elements.",
        )
        .syn(&["round"]),
        c(
            "Chamfer",
            "◸",
            T,
            P,
            "Make a straight corner between two elements.",
        )
        .syn(&["bevel"]),
        c("Split", "⌿", T, L, "Divide an element at a point.")
            .syn(&["break"])
            .on(ARCS),
        c("Join", "⊷", A, L, "Connect elements into one path.")
            .syn(&["merge", "weld"])
            .on(&["line", "arc"]),
        c("Union", "∪", A, P, "Combine closed shapes into one shape.")
            .syn(&["add", "combine"])
            .head("Boolean")
            .on(SHAPES),
        c(
            "Subtract",
            "∖",
            A,
            P,
            "Remove one closed shape from a different closed shape.",
        )
        .syn(&["difference", "minus"])
        .head("Boolean")
        .on(SHAPES),
        c(
            "Intersect",
            "∩",
            A,
            P,
            "Keep only the common area of closed shapes.",
        )
        .syn(&["common"])
        .head("Boolean")
        .on(SHAPES),
        c(
            "Exclude",
            "⊻",
            A,
            L,
            "Keep only the areas that are not common to closed shapes.",
        )
        .syn(&["xor"])
        .head("Boolean")
        .on(SHAPES),
    ],
};

const CONSTRAIN: Category = Category {
    name: "Constrain",
    promoted: &[
        "Dimension",
        "Horizontal / Vertical",
        "Coincident",
        "Perpendicular",
    ],
    commands: &[
        c(
            "Dimension",
            "↔",
            T,
            L,
            "Add the applicable dimension to the selected element.",
        )
        .syn(&["measure"]),
        c(
            "Horizontal / Vertical",
            "—",
            T,
            P,
            "Keep a line horizontal or vertical.",
        )
        .syn(&["level", "plumb"])
        .on(&["line"]),
        c(
            "Coincident",
            "⊙",
            T,
            P,
            "Keep two points at the same position.",
        )
        .syn(&["connect"]),
        c(
            "Perpendicular",
            "⊥",
            T,
            P,
            "Keep two lines at a right angle.",
        )
        .syn(&["square", "normal"])
        .on(&["line"]),
        c("Parallel", "∥", T, P, "Keep two lines parallel.").on(&["line"]),
        c(
            "Tangent",
            "◡",
            T,
            P,
            "Keep a curve tangent to a different element.",
        )
        .syn(&["touch"])
        .on(&["arc", "circle"]),
        c("Equal", "=", T, P, "Keep two lengths or two radii equal.").syn(&["same"]),
        c(
            "Symmetric",
            "⋈",
            T,
            P,
            "Keep two elements symmetric about a line.",
        ),
        c(
            "Concentric",
            "◎",
            T,
            L,
            "Keep two curves on the same centre.",
        )
        .on(&["arc", "circle"]),
        c(
            "Midpoint",
            "⊸",
            T,
            L,
            "Keep a point at the middle of a line.",
        )
        .syn(&["centre"]),
        c(
            "Fix",
            "⚓",
            T,
            P,
            "Keep an element at its current position.",
        )
        .syn(&["lock", "anchor"]),
        c(
            "Distance",
            "↦",
            T,
            P,
            "Set the distance between two elements.",
        )
        .syn(&["length"])
        .head("Dimensions"),
        c(
            "Radius / Diameter",
            "R",
            T,
            P,
            "Set the radius or the diameter of a curve.",
        )
        .head("Dimensions")
        .on(&["arc", "circle"]),
        c("Angle", "∠", T, P, "Set the angle between two lines.").head("Dimensions"),
        c(
            "Reference Dimension",
            "⟷",
            T,
            L,
            "Show a dimension that does not control the geometry.",
        )
        .syn(&["driven"])
        .head("Dimensions"),
        c(
            "Auto Constrain",
            "⊕",
            A,
            L,
            "Add the constraints that the geometry already obeys.",
        )
        .syn(&["infer"])
        .head("Automatic"),
        c(
            "Remove Constraints",
            "⌫",
            A,
            L,
            "Remove all constraints from the selected elements.",
        )
        .syn(&["clear"])
        .head("Automatic")
        .on(ALL),
    ],
};

/// Changes the position of elements or repeats them (spec 017, FR-024).
const ARRANGE: Category = Category {
    name: "Arrange",
    promoted: &["Move", "Mirror", "Linear Pattern", "Circular Pattern"],
    commands: &[
        c("Move", "⇆", T, P, "Move elements to a different position.")
            .syn(&["translate"])
            .on(ALL),
        c("Rotate", "↻", T, P, "Turn elements around a point.")
            .syn(&["turn"])
            .on(ALL),
        c("Scale", "⤢", T, P, "Make elements larger or smaller.")
            .syn(&["resize"])
            .on(ALL),
        c(
            "Copy",
            "⎘",
            T,
            L,
            "Make a copy of elements at a different position.",
        )
        .syn(&["duplicate"])
        .on(ALL),
        c(
            "Mirror",
            "⇋",
            T,
            P,
            "Make a mirror copy of elements about a line.",
        )
        .syn(&["flip", "reflect"])
        .on(ALL),
        c("Linear Pattern", "⋯", T, P, "Repeat elements along a line.")
            .syn(&["array", "repeat"])
            .head("Patterns")
            .on(ALL),
        c(
            "Circular Pattern",
            "⊛",
            T,
            P,
            "Repeat elements around a centre.",
        )
        .syn(&["polar array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Grid Pattern",
            "⊞",
            T,
            L,
            "Repeat elements in rows and columns.",
        )
        .syn(&["rectangular array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Pattern Along Path",
            "⤳",
            T,
            P,
            "Repeat elements along a path.",
        )
        .syn(&["path array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Spiral Pattern",
            "꩜",
            T,
            L,
            "Repeat elements along a spiral.",
        )
        .head("Patterns")
        .on(ALL),
        c(
            "Align",
            "⇤",
            T,
            P,
            "Put elements on a common edge or centre.",
        )
        .syn(&["left", "right", "centre"])
        .head("Position")
        .on(ALL),
        c(
            "Distribute",
            "⇅",
            T,
            P,
            "Put equal spaces between elements.",
        )
        .syn(&["spacing"])
        .head("Position")
        .on(ALL),
        c(
            "Place Next To",
            "⇉",
            T,
            L,
            "Put an element against a different element with a gap.",
        )
        .syn(&["neighbour", "snap to"])
        .head("Position")
        .on(ALL),
    ],
};

/// Brings content into the active sketch: geometry from a different sketch, as a copy or as a
/// linked projection (spec 004, FR-033), an image or a drawing file.
const INSERT: Category = Category {
    name: "Insert",
    promoted: &["Insert from Sketch", "Project"],
    commands: &[
        c(
            "Insert from Sketch",
            "📥",
            T,
            I,
            "Insert from Other Page and Sketch",
        )
        .syn(&["copy", "import", "other page"]),
        c("Project", "⤓", T, I, "Project Geometry from Other Sketch").syn(&[
            "projection",
            "reference",
            "link",
            "include",
        ]),
        c(
            "Reference Image",
            "▣",
            T,
            L,
            "Put an image on the sketch to trace it.",
        )
        .syn(&["picture", "trace"]),
        c(
            "Import Drawing",
            "⇩",
            A,
            L,
            "Put the content of a drawing file into the sketch.",
        )
        .syn(&["svg", "dxf"]),
    ],
};

const MEASURE: Category = Category {
    name: "Measure",
    promoted: &["Measure", "Measure Angle", "Area"],
    commands: &[
        c(
            "Measure",
            "📏",
            T,
            L,
            "Measure the distance between two points or elements.",
        )
        .syn(&["distance", "ruler"]),
        c(
            "Measure Angle",
            "∡",
            T,
            L,
            "Measure the angle between two lines.",
        ),
        c("Area", "▨", T, L, "Measure the area of a closed shape.").syn(&["surface"]),
        c(
            "Perimeter",
            "⬠",
            T,
            L,
            "Measure the length of the outline of a shape.",
        )
        .syn(&["length"]),
        c("Ruler", "📐", T, L, "Put a temporary ruler on the canvas."),
    ],
};

const CHECK: Category = Category {
    name: "Check",
    promoted: &["Constraint Status", "Open Paths", "Duplicates"],
    commands: &[
        c(
            "Constraint Status",
            "✓",
            T,
            L,
            "Show which elements are not fully constrained.",
        )
        .syn(&["dof", "solved"]),
        c("Open Paths", "⊃", T, L, "Find paths that are not closed.").syn(&["gap", "closed"]),
        c(
            "Duplicates",
            "⧉",
            T,
            L,
            "Find elements that are on top of other elements.",
        )
        .syn(&["double lines"]),
        c(
            "Overlaps",
            "◫",
            T,
            L,
            "Find elements that partly cover other elements.",
        ),
        c(
            "Self-Intersections",
            "⨯",
            T,
            L,
            "Find paths that cross themselves.",
        )
        .syn(&["crossing"]),
        c(
            "Minimum Feature Size",
            "⇹",
            T,
            L,
            "Find features that are too small to cut.",
        )
        .syn(&["small", "kerf"]),
    ],
};

const TEXT: Category = Category {
    name: "Text",
    promoted: &["Convert to Paths", "Text on Path", "Finish Text"],
    commands: &[
        c("Convert to Paths", "⤬", A, L, "Change the text into paths."),
        c("Text on Path", "⤻", T, L, "Put the text along a path."),
        c("Finish Text", "✔", A, L, "Stop the text edit."),
    ],
};

const FORMAT: Category = Category {
    name: "Format",
    promoted: &["SVG", "DXF", "DWG", "PDF"],
    commands: &[
        c("SVG", "S", T, I, "Export the drawing as an SVG file."),
        c("DXF", "D", A, L, "Export the drawing as a DXF file."),
        c("DWG", "W", A, L, "Export the drawing as a DWG file."),
        c("PDF", "P", A, L, "Export the drawing as a PDF file."),
    ],
};

const LASER: Category = Category {
    name: "Laser",
    promoted: &["Kerf Compensation", "Cut Sequence"],
    commands: &[
        c(
            "Kerf Compensation",
            "≋",
            T,
            L,
            "Move the cut paths by half the kerf width.",
        ),
        c(
            "Cut Sequence",
            "↯",
            T,
            L,
            "Set the sequence in which the laser cuts the paths.",
        ),
    ],
};

pub static CATALOGUE: &[Workspace] = &[
    Workspace {
        name: "Sketching",
        icon: "△",
        description: "Make and analyse the drawing.",
        tabs: &[
            RibbonTab {
                name: "Sketch",
                context: None,
                categories: &[DRAW, MODIFY, CONSTRAIN, ARRANGE, INSERT],
            },
            RibbonTab {
                name: "Analyse",
                context: None,
                categories: &[MEASURE, CHECK],
            },
            RibbonTab {
                name: "Text",
                context: Some(Context::TextEdit),
                categories: &[TEXT],
            },
        ],
    },
    Workspace {
        name: "Exporting",
        icon: "⇪",
        description: "Change the completed drawing into files for production.",
        tabs: &[RibbonTab {
            name: "Export",
            context: None,
            categories: &[FORMAT, LASER],
        }],
    },
];

impl Workspace {
    /// All commands with their tab and category.
    pub fn commands(&self) -> impl Iterator<Item = (&RibbonTab, &Category, &Command)> {
        self.tabs.iter().flat_map(|t| {
            t.categories
                .iter()
                .flat_map(move |cat| cat.commands.iter().map(move |cmd| (t, cat, cmd)))
        })
    }

    pub fn find(&self, label: &str) -> Option<&Command> {
        self.commands()
            .map(|(_, _, c)| c)
            .find(|c| c.label == label)
    }
}

/// The commands for the context menu of an entity kind (FR-014), in catalogue sequence.
pub fn commands_for(workspace: &'static Workspace, kind: &str) -> Vec<&'static Command> {
    workspace
        .commands()
        .map(|(_, _, c)| c)
        .filter(|c| {
            c.input
                .iter()
                .any(|i| *i == "all" || i.eq_ignore_ascii_case(kind))
        })
        .collect()
}

#[cfg(test)]
mod tests {

    #[test]
    fn line_is_an_implemented_promoted_sketch_command() {
        let workspace = &CATALOGUE[0];
        let (tab, category, line) = workspace
            .commands()
            .find(|(_, _, c)| c.label == "Line")
            .unwrap();
        assert_eq!(
            (workspace.name, tab.name, category.name),
            ("Sketching", "Sketch", "Draw")
        );
        assert_eq!(line.status, Status::Implemented);
        assert!(category.promoted.contains(&line.label));
    }

    use super::*;
    use std::collections::HashSet;

    const JOINING: &[&str] = &["to", "on", "of", "from", "/"];

    fn fixed_tabs(ws: &Workspace) -> impl Iterator<Item = &RibbonTab> {
        ws.tabs.iter().filter(|t| t.context.is_none())
    }

    #[test]
    fn labels_are_unique_in_each_workspace() {
        for ws in CATALOGUE {
            let mut seen = HashSet::new();
            for (_, _, c) in ws.commands() {
                assert!(seen.insert(c.label), "{} twice in {}", c.label, ws.name);
            }
        }
    }

    #[test]
    fn labels_have_one_to_three_words_in_title_case() {
        for ws in CATALOGUE {
            for (_, _, c) in ws.commands() {
                let words: Vec<&str> = c.label.split_whitespace().filter(|w| *w != "/").collect();
                assert!((1..=3).contains(&words.len()), "{}", c.label);
                for (i, w) in words.iter().enumerate() {
                    let capital = w.chars().next().is_some_and(char::is_uppercase);
                    assert!(capital || (i > 0 && JOINING.contains(w)), "{}", c.label);
                }
            }
        }
    }

    #[test]
    fn tab_and_category_limits() {
        for ws in CATALOGUE {
            for t in fixed_tabs(ws) {
                assert!((2..=5).contains(&t.categories.len()), "{}", t.name);
            }
            for t in ws.tabs {
                for cat in t.categories {
                    assert!((1..=24).contains(&cat.commands.len()), "{}", cat.name);
                    assert!(cat.promoted.len() <= 4, "{}", cat.name);
                    for p in cat.promoted {
                        assert!(cat.commands.iter().any(|c| c.label == *p), "{p}");
                    }
                    if cat.commands.len() > 8 {
                        assert!(
                            cat.commands.iter().any(|c| c.heading.is_some()),
                            "{}",
                            cat.name
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn shortcuts_are_unique_in_each_workspace() {
        for ws in CATALOGUE {
            let mut seen = HashSet::new();
            for (_, _, c) in ws.commands() {
                if let Some(s) = c.shortcut {
                    assert!(seen.insert(s), "{s}");
                }
            }
        }
    }

    #[test]
    fn no_command_changes_the_scene_tree() {
        for ws in CATALOGUE {
            for (_, _, c) in ws.commands() {
                assert!(!["Group", "Create Group"].contains(&c.label), "{}", c.label);
            }
        }
    }

    #[test]
    fn sketching_has_the_tabs_and_categories_of_fr_004() {
        let ws = &CATALOGUE[0];
        assert_eq!(ws.name, "Sketching");
        let tabs: Vec<_> = fixed_tabs(ws).map(|t| t.name).collect();
        assert_eq!(tabs, ["Sketch", "Analyse"]);
        let names = |t: &RibbonTab| t.categories.iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(
            names(&ws.tabs[0]),
            ["Draw", "Modify", "Constrain", "Arrange", "Insert"]
        );
        assert_eq!(names(&ws.tabs[1]), ["Measure", "Check"]);
    }

    #[test]
    fn context_menu_for_a_line() {
        let labels: Vec<_> = commands_for(&CATALOGUE[0], "Line")
            .iter()
            .map(|c| c.label)
            .collect();
        assert!(labels.contains(&"Trim") && labels.contains(&"Mirror"));
        assert!(!labels.contains(&"Union") && !labels.contains(&"Line"));
    }
}
