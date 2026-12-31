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

/// The SVG of an icon (spec 017, contracts/icons.md). The compiler makes sure that the file exists.
macro_rules! icon {
    ($path:literal) => {
        include_str!(concat!("../../../assets/icons/", $path, ".svg"))
    };
}
pub struct ToolMode {
    pub name: &'static str,
    pub icon: &'static str,
    pub description: &'static str,
}

pub struct Command {
    pub modes: &'static [ToolMode],
    pub label: &'static str,
    /// The SVG of the icon.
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
        modes: &[],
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
    const fn modes(mut self, modes: &'static [ToolMode]) -> Self {
        self.modes = modes;
        self
    }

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
            icon!("phosphor/line-segment"),
            T,
            I,
            "Draw a straight line between two points.",
        )
        .syn(&["segment"]),
        c(
            "Rectangle",
            icon!("phosphor/rectangle"),
            T,
            I,
            "Draw a rectangle from two corners.",
        )
        .syn(&["box", "square"]),
        c(
            "Circle",
            icon!("phosphor/circle"),
            T,
            I,
            "Draw a circle from its centre and radius.",
        )
        .syn(&["round"]),
        c(
            "Arc",
            icon!("scene-tree/arc"),
            T,
            I,
            "Draw a part of a circle.",
        )
        .modes(&[
            ToolMode {
                name: crate::draw_tool::ArcMode::ThreePoints.name(),
                icon: icon!("commands/arc-three-points"),
                description: "Click the start, the end and a point on the arc.",
            },
            ToolMode {
                name: crate::draw_tool::ArcMode::FromCentre.name(),
                icon: icon!("commands/arc-from-centre"),
                description: "Click the centre, the start and the direction of the end.",
            },
        ])
        .syn(&["curve"]),
        c(
            "Polyline",
            icon!("phosphor/line-segments"),
            T,
            L,
            "Draw a chain of connected lines.",
        )
        .syn(&["path"]),
        c(
            "Polygon",
            icon!("phosphor/hexagon"),
            T,
            I,
            "Draw a regular polygon from its centre.",
        )
        .modes(&[
            ToolMode {
                name: crate::draw_tool::TO_CORNER,
                icon: icon!("commands/polygon-to-corner"),
                description: "Click the centre and a corner.",
            },
            ToolMode {
                name: crate::draw_tool::TO_SIDE,
                icon: icon!("commands/polygon-to-side"),
                description: "Click the centre and the middle of a side.",
            },
        ])
        .syn(&["hexagon"]),
        c(
            "Ellipse",
            icon!("commands/ellipse"),
            T,
            L,
            "Draw an ellipse from its centre and two radii.",
        )
        .syn(&["oval"]),
        c(
            "Slot",
            icon!("commands/slot"),
            T,
            L,
            "Draw a slot with two round ends.",
        ),
        c(
            "Spline",
            icon!("phosphor/bezier-curve"),
            T,
            P,
            "Draw a smooth curve through points.",
        )
        .syn(&["bezier", "curve"]),
        c(
            "Point",
            icon!("phosphor/dot-outline"),
            T,
            P,
            "Put a point on the sketch.",
        ),
        c(
            "Text",
            icon!("phosphor/text-t"),
            T,
            P,
            "Put text on the sketch.",
        )
        .syn(&["label", "font"]),
        c(
            "Helper Geometry",
            icon!("commands/helper-geometry"),
            T,
            P,
            "Draw a guide that helps the construction and is not exported.",
        )
        .syn(&["construction", "guide"]),
        c(
            "Centre Line",
            icon!("commands/centre-line"),
            T,
            L,
            "Draw a centre line for symmetry.",
        )
        .syn(&["axis"]),
        c(
            "Voronoi",
            icon!("commands/voronoi"),
            T,
            P,
            "Make Voronoi cells from points.",
        )
        .syn(&["cells"])
        .head("Generators"),
        c(
            "Gear",
            icon!("phosphor/gear"),
            T,
            P,
            "Make a gear outline from its parameters.",
        )
        .syn(&["cog"])
        .head("Generators"),
        c(
            "Spiral",
            icon!("phosphor/spiral"),
            T,
            P,
            "Make a spiral from its parameters.",
        )
        .head("Generators"),
        c(
            "Lattice",
            icon!("phosphor/grid-nine"),
            T,
            P,
            "Make a lattice pattern from its parameters.",
        )
        .syn(&["grid", "mesh"])
        .head("Generators"),
        c(
            "Function Curve",
            icon!("phosphor/function"),
            T,
            L,
            "Make a curve from a mathematical function.",
        )
        .syn(&["equation", "plot"])
        .head("Generators"),
    ],
};

/// The labels of the actions that the application does (spec 019).
pub const CREATE_PROFILE: &str = "Create Profile";
pub const ADD_TO_PROFILE: &str = "Add to Profile";
pub const REMOVE_FROM_PROFILE: &str = "Remove from Profile";
pub const DISSOLVE_PROFILE: &str = "Dissolve Profile";
pub const JOIN: &str = "Join";
pub const SEPARATE: &str = "Separate";

const MODIFY: Category = Category {
    name: "Modify",
    promoted: &["Trim", "Extend", "Offset", "Fillet"],
    commands: &[
        c(
            "Trim",
            icon!("phosphor/scissors"),
            T,
            P,
            "Remove the part of an element between two intersections.",
        )
        .syn(&["cut"])
        .on(ARCS),
        c(
            "Extend",
            icon!("phosphor/arrow-line-right"),
            T,
            P,
            "Make an element longer to the next element.",
        )
        .syn(&["lengthen"])
        .on(&["line", "arc"]),
        c(
            "Offset",
            icon!("commands/offset"),
            T,
            P,
            "Make a copy of an element at a constant distance.",
        )
        .syn(&["parallel copy"])
        .on(&["line", "arc", "circle", "polygon"]),
        c(
            "Fillet",
            icon!("commands/fillet"),
            T,
            P,
            "Make a round corner between two elements.",
        )
        .syn(&["round"]),
        c(
            "Chamfer",
            icon!("commands/chamfer"),
            T,
            P,
            "Make a straight corner between two elements.",
        )
        .syn(&["bevel"]),
        c(
            "Split",
            icon!("commands/split"),
            T,
            L,
            "Divide an element at a point.",
        )
        .syn(&["break"])
        .on(ARCS),
        c(
            CREATE_PROFILE,
            icon!("commands/create-profile"),
            A,
            I,
            "Connect the edges of an outline to one shape that can have a fill.",
        )
        .syn(&["outline", "region", "area", "closed path"])
        .on(&["line", "arc", "circle", "polygon"])
        .head("Profile"),
        c(
            ADD_TO_PROFILE,
            icon!("commands/add-to-profile"),
            A,
            I,
            "Add the selected elements to the selected profile.",
        )
        .syn(&["append"])
        .head("Profile"),
        c(
            REMOVE_FROM_PROFILE,
            icon!("commands/remove-from-profile"),
            A,
            I,
            "Remove the selected elements from their profile. They stay in the sketch.",
        )
        .syn(&["detach"])
        .head("Profile"),
        c(
            DISSOLVE_PROFILE,
            icon!("commands/dissolve-profile"),
            A,
            I,
            "Remove the profile and its fill. All its elements stay.",
        )
        .syn(&["ungroup", "explode"])
        .on(&["profile"])
        .head("Profile"),
        c(
            JOIN,
            icon!("commands/join"),
            A,
            I,
            "Connect the ends of lines and arcs. Connected elements move together.",
        )
        .syn(&["merge", "weld", "connect"])
        .on(&["line", "arc"])
        .head("Profile"),
        c(
            SEPARATE,
            icon!("phosphor/link-simple-horizontal-break"),
            A,
            I,
            "Give the selected lines and arcs their own end points.",
        )
        .syn(&["disconnect", "unweld"])
        .on(&["line", "arc"])
        .head("Profile"),
        c(
            "Union",
            icon!("commands/union"),
            A,
            P,
            "Combine closed shapes into one shape.",
        )
        .syn(&["add", "combine"])
        .head("Boolean")
        .on(SHAPES),
        c(
            "Subtract",
            icon!("phosphor/subtract"),
            A,
            P,
            "Remove one closed shape from a different closed shape.",
        )
        .syn(&["difference", "minus"])
        .head("Boolean")
        .on(SHAPES),
        c(
            "Intersect",
            icon!("phosphor/intersect"),
            A,
            P,
            "Keep only the common area of closed shapes.",
        )
        .syn(&["common"])
        .head("Boolean")
        .on(SHAPES),
        c(
            "Exclude",
            icon!("phosphor/exclude"),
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
            icon!("commands/dimension"),
            T,
            I,
            "Add the applicable dimension to the selected element.",
        )
        .syn(&["measure"]),
        c(
            "Horizontal / Vertical",
            icon!("commands/horizontal-vertical"),
            T,
            I,
            "Keep a line or two points horizontal or vertical.",
        )
        .syn(&["level", "plumb"])
        .on(&["line"]),
        c(
            "Coincident",
            icon!("commands/coincident"),
            T,
            I,
            "Keep a point on another point, a line, a circle or an arc.",
        )
        .syn(&["connect"]),
        c(
            "Perpendicular",
            icon!("commands/perpendicular"),
            T,
            I,
            "Keep two lines at a right angle.",
        )
        .syn(&["square", "normal"])
        .on(&["line"]),
        c(
            "Parallel",
            icon!("commands/parallel"),
            T,
            P,
            "Keep two lines parallel.",
        )
        .on(&["line"]),
        c(
            "Tangent",
            icon!("commands/tangent"),
            T,
            I,
            "Keep a line tangent to a circle or an arc, or keep two curves tangent.",
        )
        .syn(&["touch"])
        .on(&["line", "arc", "circle"]),
        c(
            "Equal",
            icon!("phosphor/equals"),
            T,
            I,
            "Keep two lengths or two radii equal.",
        )
        .syn(&["same"])
        .on(&["line", "arc", "circle"]),
        c(
            "Symmetric",
            icon!("commands/symmetric"),
            T,
            P,
            "Keep two elements symmetric about a line.",
        ),
        c(
            "Concentric",
            icon!("commands/concentric"),
            T,
            L,
            "Keep two curves on the same centre.",
        )
        .on(&["arc", "circle"]),
        c(
            "Midpoint",
            icon!("commands/midpoint"),
            T,
            L,
            "Keep a point at the middle of a line.",
        )
        .syn(&["centre"]),
        c(
            "Pin",
            icon!("phosphor/push-pin"),
            T,
            I,
            "Keep a point at its position on the canvas.",
        )
        .syn(&["fix", "lock", "anchor"]),
        c(
            "Distance",
            icon!("commands/distance"),
            T,
            I,
            "Set the distance between two elements.",
        )
        .syn(&["length"])
        .head("Dimensions"),
        c(
            "Radius / Diameter",
            icon!("commands/radius-diameter"),
            T,
            I,
            "Set the radius or the diameter of a curve.",
        )
        .head("Dimensions")
        .on(&["arc", "circle"]),
        c(
            "Angle",
            icon!("phosphor/angle"),
            T,
            I,
            "Set the angle between two lines.",
        )
        .head("Dimensions"),
        c(
            "Derived Dimension",
            icon!("commands/derived-dimension"),
            T,
            L,
            "Show a dimension that does not control the geometry.",
        )
        .syn(&["driven"])
        .head("Dimensions"),
        c(
            "Auto Constrain",
            icon!("phosphor/magic-wand"),
            A,
            L,
            "Add the constraints that the geometry already obeys.",
        )
        .syn(&["infer"])
        .head("Automatic"),
        c(
            "Remove Constraints",
            icon!("phosphor/link-break"),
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
        c(
            "Move",
            icon!("phosphor/arrows-out-cardinal"),
            T,
            P,
            "Move elements to a different position.",
        )
        .syn(&["translate"])
        .on(ALL),
        c(
            "Rotate",
            icon!("phosphor/arrow-clockwise"),
            T,
            P,
            "Turn elements around a point.",
        )
        .syn(&["turn"])
        .on(ALL),
        c(
            "Scale",
            icon!("phosphor/resize"),
            T,
            P,
            "Make elements larger or smaller.",
        )
        .syn(&["resize"])
        .on(ALL),
        c(
            "Copy",
            icon!("phosphor/copy"),
            T,
            L,
            "Make a copy of elements at a different position.",
        )
        .syn(&["duplicate"])
        .on(ALL),
        c(
            "Mirror",
            icon!("phosphor/flip-horizontal"),
            T,
            P,
            "Make a mirror copy of elements about a line.",
        )
        .syn(&["flip", "reflect"])
        .on(ALL),
        c(
            "Linear Pattern",
            icon!("commands/linear-pattern"),
            T,
            P,
            "Repeat elements along a line.",
        )
        .syn(&["array", "repeat"])
        .head("Patterns")
        .on(ALL),
        c(
            "Circular Pattern",
            icon!("commands/circular-pattern"),
            T,
            P,
            "Repeat elements around a centre.",
        )
        .syn(&["polar array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Grid Pattern",
            icon!("phosphor/grid-four"),
            T,
            L,
            "Repeat elements in rows and columns.",
        )
        .syn(&["rectangular array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Pattern Along Path",
            icon!("commands/pattern-along-path"),
            T,
            P,
            "Repeat elements along a path.",
        )
        .syn(&["path array"])
        .head("Patterns")
        .on(ALL),
        c(
            "Spiral Pattern",
            icon!("commands/spiral-pattern"),
            T,
            L,
            "Repeat elements along a spiral.",
        )
        .head("Patterns")
        .on(ALL),
        c(
            "Align",
            icon!("phosphor/align-left"),
            T,
            P,
            "Put elements on a common edge or centre.",
        )
        .syn(&["left", "right", "centre"])
        .head("Position")
        .on(ALL),
        c(
            "Distribute",
            icon!("commands/distribute"),
            T,
            P,
            "Put equal spaces between elements.",
        )
        .syn(&["spacing"])
        .head("Position")
        .on(ALL),
        c(
            "Place Next To",
            icon!("commands/place-next-to"),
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
            icon!("phosphor/download-simple"),
            T,
            I,
            "Insert from Other Page and Sketch",
        )
        .syn(&["copy", "import", "other page"]),
        c(
            "Project",
            icon!("commands/project"),
            T,
            I,
            "Project Geometry from Other Sketch",
        )
        .syn(&["projection", "reference", "link", "include"]),
        c(
            "Reference Image",
            icon!("phosphor/image"),
            T,
            L,
            "Put an image on the sketch to trace it.",
        )
        .syn(&["picture", "trace"]),
        c(
            "Import Drawing",
            icon!("phosphor/file-arrow-down"),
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
            icon!("phosphor/ruler"),
            T,
            L,
            "Measure the distance between two points or elements.",
        )
        .syn(&["distance", "ruler"]),
        c(
            "Measure Angle",
            icon!("commands/measure-angle"),
            T,
            L,
            "Measure the angle between two lines.",
        ),
        c(
            "Area",
            icon!("phosphor/selection"),
            T,
            L,
            "Measure the area of a closed shape.",
        )
        .syn(&["surface"]),
        c(
            "Perimeter",
            icon!("commands/perimeter"),
            T,
            L,
            "Measure the length of the outline of a shape.",
        )
        .syn(&["length"]),
        c(
            "Ruler",
            icon!("phosphor/pencil-ruler"),
            T,
            L,
            "Put a temporary ruler on the canvas.",
        ),
    ],
};

const CHECK: Category = Category {
    name: "Check",
    promoted: &["Constraint Status", "Open Paths", "Duplicates"],
    commands: &[
        c(
            "Constraint Status",
            icon!("phosphor/check-circle"),
            T,
            L,
            "Show which elements are not fully constrained.",
        )
        .syn(&["dof", "solved"]),
        c(
            "Open Paths",
            icon!("commands/open-paths"),
            T,
            L,
            "Find paths that are not closed.",
        )
        .syn(&["gap", "closed"]),
        c(
            "Duplicates",
            icon!("phosphor/copy-simple"),
            T,
            L,
            "Find elements that are on top of other elements.",
        )
        .syn(&["double lines"]),
        c(
            "Overlaps",
            icon!("commands/overlaps"),
            T,
            L,
            "Find elements that partly cover other elements.",
        ),
        c(
            "Self-Intersections",
            icon!("commands/self-intersections"),
            T,
            L,
            "Find paths that cross themselves.",
        )
        .syn(&["crossing"]),
        c(
            "Minimum Feature Size",
            icon!("commands/minimum-feature-size"),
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
        c(
            "Convert to Paths",
            icon!("commands/convert-to-paths"),
            A,
            L,
            "Change the text into paths.",
        ),
        c(
            "Text on Path",
            icon!("commands/text-on-path"),
            T,
            L,
            "Put the text along a path.",
        ),
        c(
            "Finish Text",
            icon!("phosphor/check"),
            A,
            L,
            "Stop the text edit.",
        ),
    ],
};

const FORMAT: Category = Category {
    name: "Format",
    promoted: &["SVG", "DXF", "DWG", "PDF"],
    commands: &[
        c(
            "SVG",
            icon!("phosphor/file-svg"),
            T,
            I,
            "Export the drawing as an SVG file.",
        ),
        c(
            "DXF",
            icon!("commands/dxf"),
            A,
            L,
            "Export the drawing as a DXF file.",
        ),
        c(
            "DWG",
            icon!("commands/dwg"),
            A,
            L,
            "Export the drawing as a DWG file.",
        ),
        c(
            "PDF",
            icon!("phosphor/file-pdf"),
            A,
            L,
            "Export the drawing as a PDF file.",
        ),
    ],
};

const LASER: Category = Category {
    name: "Laser",
    promoted: &["Kerf Compensation", "Cut Sequence"],
    commands: &[
        c(
            "Kerf Compensation",
            icon!("commands/kerf-compensation"),
            T,
            L,
            "Move the cut paths by half the kerf width.",
        ),
        c(
            "Cut Sequence",
            icon!("phosphor/path"),
            T,
            L,
            "Set the sequence in which the laser cuts the paths.",
        ),
    ],
};

pub static CATALOGUE: &[Workspace] = &[
    Workspace {
        name: "Sketching",
        icon: icon!("phosphor/compass-tool"),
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
        icon: icon!("phosphor/export"),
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
    fn implemented_draw_tools_keep_their_locations() {
        for label in ["Line", "Rectangle", "Circle", "Arc", "Polygon"] {
            let workspace = &CATALOGUE[0];
            let (tab, category, command) = workspace
                .commands()
                .find(|(_, _, c)| c.label == label)
                .unwrap();
            assert_eq!(
                (workspace.name, tab.name, category.name),
                ("Sketching", "Sketch", "Draw")
            );
            assert_eq!(command.status, Status::Implemented);
            assert_eq!(
                category.promoted.contains(&command.label),
                label != "Polygon"
            );
        }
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
        assert!(ws.commands().any(|(_, category, command)| category.name == "Arrange" && command.label == "Copy"));
    }

    /// The icons agree with contracts/icons.md of spec 017, and no icon occurs two times.
    #[test]
    fn icons_agree_with_the_contract() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let contract =
            std::fs::read_to_string(root.join("specs/017-modern-interface/contracts/icons.md"))
                .unwrap();
        let mut count = 0;
        for ws in CATALOGUE {
            let mut seen = HashSet::new();
            for (_, _, cmd) in ws.commands() {
                let icon = contract
                    .lines()
                    .find_map(|l| l.split_once(&format!(" | {} | ", cmd.label)))
                    .unwrap_or_else(|| panic!("{} is not in the contract", cmd.label))
                    .1;
                let path = if icon.starts_with("Phosphor") {
                    format!("phosphor/{}", icon.split('`').nth(1).unwrap())
                } else if icon.starts_with("Current") {
                    "scene-tree/arc".to_owned()
                } else {
                    let words: Vec<_> = cmd
                        .label
                        .split(|c: char| !c.is_ascii_alphabetic())
                        .filter(|w| !w.is_empty())
                        .collect();
                    format!("commands/{}", words.join("-").to_lowercase())
                };
                let file = root.join(format!("assets/icons/{path}.svg"));
                assert_eq!(cmd.icon, std::fs::read_to_string(file).unwrap(), "{path}");
                assert!(seen.insert(cmd.icon), "{} repeats an icon", cmd.label);
                count += 1;
            }
        }
        assert_eq!(count, 88);
    }

    #[test]
    fn equal_and_tangent_are_available_for_lines_circles_and_arcs() {
        for label in ["Equal", "Tangent"] {
            assert_eq!(
                CATALOGUE[0].find(label).unwrap().status,
                Status::Implemented
            );
            for kind in ["Line", "Circle", "Arc", "Point", "Polygon", "Profile"] {
                assert_eq!(
                    commands_for(&CATALOGUE[0], kind)
                        .iter()
                        .any(|c| c.label == label),
                    matches!(kind, "Line" | "Circle" | "Arc")
                );
            }
        }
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
