//! The glossary of the Help menu (spec 023). The terms and meanings are the same as in
//! `docs/glossary.md`. Change both in the same commit; a test compares them.
use crate::scene_tree_icons::Role;
use crate::theme::{DARK as T, decorate, display};
use egui::{Color32, RichText};

struct Term {
    name: &'static str,
    meaning: &'static str,
    /// Other permitted names, or the earlier name.
    note: &'static str,
    symbol: Option<(Role, Color32)>,
}

const fn term(name: &'static str, meaning: &'static str) -> Term {
    Term {
        name,
        meaning,
        note: "",
        symbol: None,
    }
}

const GLOSSARY: &[(&str, &[Term])] = &[
    (
        "The drawing",
        &[
            term(
                "Project",
                "All pages of one drawing. A project is one file.",
            ),
            term("Page", "A sheet with its own size and its own layer tree."),
            term(
                "Page tab",
                "The tab of a page on the top edge of the layer tree. A click shows the page.",
            ),
            term(
                "Scroll back",
                "The button that shows the hidden page tabs on the left.",
            ),
            term(
                "Scroll forward",
                "The button that shows the hidden page tabs on the right.",
            ),
            Term {
                note: "Earlier name: page strip.",
                ..term(
                    "View bar",
                    "The card at the bottom with the zoom, the grid, the snap settings and the coordinates.",
                )
            },
        ],
    ),
    (
        "Constraints",
        &[
            term(
                "Constraint",
                "A rule that the geometry must obey, for example Horizontal.",
            ),
            term(
                "Coincident",
                "The constraint that keeps a point on a different point, a line, a circle or an arc.",
            ),
            term(
                "Perpendicular",
                "The constraint that keeps two lines at an angle of 90 degrees.",
            ),
            term(
                "Equal",
                "The constraint that keeps the lengths of two lines equal, or the radii of two circles or arcs.",
            ),
            term(
                "Tangent",
                "The constraint that keeps a line and a curve, or two curves, in contact at one point with the same direction.",
            ),
            term(
                "Constraint list",
                "The list in the properties panel that shows the constraints of the selected element.",
            ),
            term(
                "Constraint symbol",
                "The small symbol on the canvas that shows a constraint.",
            ),
            term(
                "Dimension",
                "A constraint with a value: Distance, Radius / Diameter or Angle.",
            ),
            Term {
                note: "Earlier name: Fix.",
                ..term(
                    "Pin",
                    "The constraint that keeps a point at its position on the canvas.",
                )
            },
            Term {
                note: "Earlier name in the ribbon: Reference Dimension.",
                ..term(
                    "Derived dimension",
                    "A dimension that only shows a size, because other constraints already fix it. Its value is in parentheses.",
                )
            },
            term(
                "Acting dimension",
                "A dimension that controls the geometry.",
            ),
            term(
                "Information area",
                "The place below the title in the properties panel that explains the state of the selected item.",
            ),
            term(
                "Automatic label",
                "The label with the size of the one selected element. It does not control the geometry.",
            ),
        ],
    ),
    (
        "The layer tree",
        &[
            Term {
                note: "Other names: layers panel, sketch layers, layers.",
                ..term(
                    "Layer tree",
                    "The panel at the left side. It shows the groups, sketches and sketch elements of the page.",
                )
            },
            Term {
                symbol: Some((Role::Group, T.group_icon)),
                ..term("Group", "A folder for sketches and other groups.")
            },
            Term {
                note: "Earlier name: layer.",
                symbol: Some((Role::Sketch, T.sketch_icon)),
                ..term(
                    "Sketch",
                    "A set of sketch elements that you can show, hide and lock together.",
                )
            },
            term(
                "Active sketch",
                "The sketch that gets new sketch elements. The layer tree shows its name in blue.",
            ),
            Term {
                note: "Other name: element.",
                symbol: Some((Role::Geometry, T.geometry_icon)),
                ..term(
                    "Sketch element",
                    "One part of a sketch, for example a line, a circle or an arc.",
                )
            },
        ],
    ),
    (
        "Geometry",
        &[
            term(
                "Profile",
                "The common name for a natural profile and a composed profile.",
            ),
            Term {
                symbol: Some((Role::Circle, T.modify_icon)),
                ..term(
                    "Natural profile",
                    "A sketch element that is closed by its shape, for example a circle or a polygon. It can have a fill.",
                )
            },
            Term {
                symbol: Some((Role::Profile, T.modify_icon)),
                ..term(
                    "Composed profile",
                    "A sketch element that connects two or more other elements to one area. If it is closed, it can have a fill.",
                )
            },
            Term {
                symbol: Some((Role::Line, T.geometry_icon)),
                ..term(
                    "Open element",
                    "A sketch element that has no area of its own, for example a line, an arc or a point.",
                )
            },
            term(
                "Line series",
                "Connected lines that the Line tool draws one after the other. Each line starts at the end of the line before it.",
            ),
            term(
                "Construction geometry",
                "Elements that help you to draw. The canvas shows them with dashed lines.",
            ),
            term(
                "Projection",
                "A linked copy of geometry from a different sketch of the same page. It follows its source.",
            ),
            term(
                "Target",
                "The sketch that gets the projections while the Project tool is active.",
            ),
            term(
                "Control point",
                "A point of a selected element that you can drag.",
            ),
        ],
    ),
    (
        "Changes",
        &[term(
            "Step",
            "One change of the project that Undo can remove.",
        )],
    ),
    (
        "The application",
        &[
            term(
                "Build number",
                "The start time of the build in UTC: year, month, day, hour, minute and second. It follows the version.",
            ),
            term(
                "Tool mode",
                "One of the ways in which a tool draws its element.",
            ),
            term(
                "Mode menu",
                "The menu of a ribbon button that shows the tool modes of this tool.",
            ),
        ],
    ),
    (
        "Polygons",
        &[
            term(
                "Polygon constraint",
                "The constraint that keeps connected lines a regular polygon around a circle or in a circle. Only the Polygon tool creates it.",
            ),
            term(
                "Outer circle",
                "The circle through all corners of a regular polygon.",
            ),
            term(
                "Inner circle",
                "The circle that touches the middle of each side of a regular polygon.",
            ),
            term(
                "Polygon dimension",
                "The dimension on the canvas that shows the diameter of a polygon circle. It belongs to the polygon constraint.",
            ),
            term(
                "Value lock",
                "The button beside a value in the properties panel. It holds the value, so that no other change can change it.",
            ),
        ],
    ),
];

const WIDTH: f32 = 600.0;
const TERM_WIDTH: f32 = 150.0;

/// The glossary window. Close, Esc or a click outside closes it.
pub(crate) fn window(ctx: &egui::Context, open: &mut bool) {
    if !*open {
        return;
    }
    let screen = ctx.content_rect().size();
    let response = egui::Modal::new(egui::Id::unique("glossary")).show(ctx, |ui| {
        // A minimized window can have no size.
        ui.set_width((screen.x - 80.0).clamp(0.0, WIDTH));
        let size = egui::TextStyle::Heading.resolve(ui.style()).size;
        ui.label(
            RichText::new("Glossary")
                .font(display(size))
                .color(T.reference_edge),
        );
        egui::ScrollArea::vertical()
            // The title, the button and the frame need the other part.
            .max_height((screen.y - 150.0).max(120.0))
            .show(ui, |ui| {
                for (heading, terms) in GLOSSARY {
                    crate::heading(ui, heading);
                    for term in *terms {
                        entry(ui, term);
                    }
                }
            });
        ui.add_space(16.0);
        let close = ui.button("Close");
        decorate(ui, &close, false);
        close.clicked()
    });
    if response.inner || response.should_close() {
        *open = false;
    }
}

fn entry(ui: &mut egui::Ui, term: &Term) {
    let body = egui::TextStyle::Body.resolve(ui.style()).size;
    ui.horizontal_top(|ui| {
        let icon = crate::scene_tree_icons::SIZE;
        // The symbol is decoration: the term beside it is the text for screen readers.
        match term.symbol {
            Some((role, tint)) => {
                ui.add(egui::WidgetAtom::new(role.atom(ui, Some(tint))));
            }
            None => ui.add_space(icon + ui.spacing().item_spacing.x),
        }
        let layout = egui::Layout::top_down(egui::Align::Min);
        ui.allocate_ui_with_layout(egui::vec2(TERM_WIDTH, 0.0), layout, |ui| {
            ui.set_width(TERM_WIDTH);
            ui.label(RichText::new(term.name).font(display(body)));
        });
        ui.vertical(|ui| {
            ui.label(term.meaning);
            if !term.note.is_empty() {
                ui.label(RichText::new(term.note).small().color(T.text_dim));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// FR-012 and FR-013.
    #[test]
    fn the_window_and_the_file_have_the_same_terms() {
        let file = include_str!("../../../docs/glossary.md");
        let mut count = 0;
        for (heading, terms) in GLOSSARY {
            let mut table = format!("### {heading}\n\n| Term | Meaning | Note |\n|---|---|---|\n");
            for t in *terms {
                let note = if t.note.is_empty() { "—" } else { t.note };
                table.push_str(&format!("| **{}** | {} | {note} |\n", t.name, t.meaning));
                count += 1;
            }
            // The empty line shows that the file has no more rows.
            assert!(file.contains(&format!("{table}\n")), "{table}");
        }
        assert_eq!(count, 42);
        assert_eq!(file.matches("\n| **").count(), count);
        assert_eq!(file.matches("\n### ").count(), GLOSSARY.len());
    }

    #[test]
    fn all_terms_are_in_a_small_window_and_esc_closes_it() {
        let ctx = egui::Context::default();
        crate::theme::apply(&ctx, &T);
        let mut open = true;
        let mut run = |size: egui::Vec2, events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| window(ui.ctx(), &mut open));
            out.textures_delta.clear();
            let texts: Vec<(String, egui::Rect)> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Text(t) => {
                        Some((t.galley.text().to_owned(), t.visual_bounding_rect()))
                    }
                    _ => None,
                })
                .collect();
            (texts, open)
        };
        run(egui::Vec2::ZERO, vec![]);
        for size in [
            egui::vec2(1280., 2100.),
            egui::vec2(1280.0, 1550.0),
            egui::vec2(480.0, 300.0),
        ] {
            // The window finds its size in the first frames.
            for _ in 0..30 {
                run(size, vec![]);
            }
            let (texts, _) = run(size, vec![]);
            let find = |name: &str| texts.iter().find(|(t, _)| t == name).map(|(_, r)| *r);
            let close = find("Close").expect("the button is visible");
            assert!(close.bottom() < size.y && close.right() < size.x);
            assert!(find("Project").is_some());
            if size.y > 2000. {
                assert!(find("Value lock").unwrap().bottom() < close.top());
            }
            if size.y > 1000.0 {
                assert!(find("Step").unwrap().bottom() < close.top());
            }
        }
        let esc = egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        assert!(!run(egui::vec2(480.0, 300.0), vec![esc]).1);
    }
}
