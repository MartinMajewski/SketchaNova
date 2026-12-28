//! Control points on the canvas: which ones show, and how they look
//! (`specs/012-geometry-control-points/contracts/canvas-control-points.md`, L5).
use crate::theme::DARK as T;
use egui::{Painter, Pos2, Stroke};
use sketchanova_doc::{ElementRef, Id, Page};
use sketchanova_geom::Point;
use sketchanova_sketch::{ControlKey, ControlPoint};
use std::collections::BTreeSet;

/// The diameter of a control point in screen points. It does not change with the zoom.
pub(crate) const DOT: f32 = 8.0;

/// The diameter of the hover and drag look, in screen points.
const DOT_HOT: f32 = 10.0;

/// The picking tolerance around the centre of a control point, in screen points.
pub(crate) const PICK: f32 = 6.0;

/// What a drag on the canvas moves.
#[derive(Clone, Copy)]
pub(crate) enum Grab {
    /// A control point and the element that owns its key.
    Point(ElementRef, ControlKey),
    /// The text of a dimension, with the distance from the pointer to the text in millimetres.
    Dimension { id: Id, offset: (f64, f64) },
}

/// A press on an editable control point or on a dimension text, until its release or cancel (data model §4).
pub(crate) struct ControlDrag {
    /// The index of the page in `Tab.project.pages`.
    pub page: usize,
    /// The active sketch at the press.
    pub sketch: Id,
    pub grab: Grab,
    /// The screen position of the press.
    pub press: Pos2,
    /// True after more than 3 screen points of movement.
    pub started: bool,
    /// An exact copy of the page at the press.
    pub before: Page,
    /// The ribbon tool at the press. A different tool cancels the drag (FR-023).
    pub tool: Option<&'static str>,
}

/// A control point on the canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Shown {
    /// The element that owns the control point.
    pub target: ElementRef,
    pub cp: ControlPoint,
    pub editable: bool,
}

/// The control points of the selected, visible elements of the active sketch, in drawing order.
/// A shared sketch point shows one time. The last element in drawing order owns it (FR-008).
#[cfg(test)]
pub(crate) fn collect(page: &Page, selection: &[ElementRef], active: Id) -> Vec<Shown> {
    let Some(s) = page.sketch(active) else {
        return Vec::new();
    };
    collect_with_index(page, selection, active, &s.geometry.index())
}

pub(crate) fn collect_with_index(
    page: &Page,
    selection: &[ElementRef],
    active: Id,
    index: &sketchanova_sketch::Index,
) -> Vec<Shown> {
    let Some(view) = page.sketches().into_iter().find(|v| v.sketch.id == active) else {
        return Vec::new();
    };
    if !view.visible {
        return Vec::new();
    }
    let geometry = &view.sketch.geometry;
    // Walk the elements, not the selection, so that the result is in drawing order.
    // A selected profile shows the control points of its elements (spec 019, FR-042).
    let selected = crate::canvas::with_members(geometry, active, selection);
    if selected.is_empty() {
        return Vec::new();
    }
    let mut all: Vec<(Id, ControlPoint)> = Vec::new();
    for item in geometry.drawing().into_iter().filter(|item| item.visible) {
        let e = item.element;
        if selected.contains(&e.id) {
            all.extend(
                geometry
                    .control_points_of(e)
                    .into_iter()
                    .map(|cp| (e.id, cp)),
            );
        }
    }
    // From the front, so that the first user of a shared point is its owner.

    let mut seen = BTreeSet::new();
    let mut out: Vec<Shown> = Vec::with_capacity(all.len());
    for (element, cp) in all.into_iter().rev() {
        if let ControlKey::Point(p) = cp.key
            && !seen.insert(p)
        {
            continue;
        }
        out.push(Shown {
            target: ElementRef {
                sketch: active,
                element,
            },
            cp,
            editable: view.control_editable(index, element, cp.key),
        });
    }
    out.reverse();
    out
}

/// The index of the control point nearest to `pointer` within [`PICK`] screen points. On equal
/// distance the later one wins, as the top element does.
pub(crate) fn hit(
    shown: &[Shown],
    to_screen: impl Fn(Point) -> Pos2,
    pointer: Pos2,
) -> Option<usize> {
    let mut best: Option<(f32, usize)> = None;
    for (i, s) in shown.iter().enumerate() {
        let d = to_screen(s.cp.pos).distance(pointer);
        if d <= PICK && best.is_none_or(|(bd, _)| d <= bd) {
            best = Some((d, i));
        }
    }
    best.map(|(_, i)| i)
}

/// Draws the control points after all elements. `to_screen` maps a model point to the screen.
/// `hot` is the editable control point under the pointer or in a drag.
pub(crate) fn draw(
    painter: &Painter,
    to_screen: impl Fn(Point) -> Pos2,
    shown: &[Shown],
    hot: Option<(ElementRef, ControlKey)>,
) {
    for s in shown {
        let at = to_screen(s.cp.pos);
        if s.editable && hot == Some((s.target, s.cp.key)) {
            painter.circle(at, DOT_HOT / 2.0, T.accent, Stroke::new(1.5, T.chrome));
        } else if s.editable {
            painter.circle(at, DOT / 2.0, T.sheet, Stroke::new(1.5, T.chrome));
        } else {
            painter.circle_stroke(at, DOT / 2.0, Stroke::new(1.5, T.text_dim));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Project;
    use sketchanova_sketch::Shape;

    #[test]
    fn hit_takes_the_nearest_and_the_top_control_point() {
        let target = ElementRef {
            sketch: Id(1),
            element: Id(2),
        };
        let at = |x| Shown {
            target,
            cp: ControlPoint {
                key: ControlKey::Corner(0),
                pos: Point::new(x, 0.0),
            },
            editable: true,
        };
        let map = |p: Point| Pos2::new(p.x as f32, p.y as f32);
        let shown = [at(0.0), at(4.0), at(4.0)];
        // The nearest wins. On equal distance the later one wins.
        assert_eq!(hit(&shown, map, Pos2::new(1.0, 0.0)), Some(0));
        assert_eq!(hit(&shown, map, Pos2::new(3.0, 0.0)), Some(2));
        // The tolerance is 6.0 points from the centre.
        assert_eq!(hit(&shown, map, Pos2::new(10.0, 0.0)), Some(2));
        assert_eq!(hit(&shown, map, Pos2::new(10.5, 0.0)), None);
        assert_eq!(hit(&[], map, Pos2::ZERO), None);
    }

    #[test]
    fn collect_keeps_active_visible_selection_and_merges_shared_points() {
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let active = page.sketches()[0].sketch.id;
        let other = sketchanova_doc::Sketch::new(&mut project.ids, "Other");
        let other_id = other.id;
        page.layers.push(sketchanova_doc::TreeNode::Sketch(other));
        let ids = &mut project.ids;
        let s = &mut page.sketch_mut(active).unwrap().geometry;
        let [a, b, c] = [0.0, 10.0, 20.0].map(|x| s.add_point(ids, Point::new(x, 0.0)).unwrap());
        let l1 = s.add_element(ids, "L1", Shape::Line { a, b }).unwrap();
        let l2 = s
            .add_element(ids, "L2", Shape::Line { a: b, b: c })
            .unwrap();
        let hidden = s
            .add_line(ids, Point::new(0.0, 5.0), Point::new(9.0, 5.0))
            .unwrap();
        let locked = s
            .add_line(ids, Point::new(0.0, 7.0), Point::new(9.0, 7.0))
            .unwrap();
        s.element_mut(hidden).unwrap().visible = false;
        s.element_mut(locked).unwrap().locked = true;
        let foreign = page
            .sketch_mut(other_id)
            .unwrap()
            .geometry
            .add_line(ids, Point::new(0.0, 9.0), Point::new(9.0, 9.0))
            .unwrap();
        let r = |sketch, element| ElementRef { sketch, element };

        // The selection order does not matter. The shared point b shows one time, with L2.
        let sel = [r(active, l2), r(active, l1)];
        let shown = collect(page, &sel, active);
        assert_eq!(shown.len(), 3);
        assert!(shown.iter().all(|s| s.editable));
        let at_b = shown
            .iter()
            .find(|s| s.cp.key == ControlKey::Point(b))
            .unwrap();
        assert_eq!(at_b.target, r(active, l2));
        assert_eq!(shown.last().unwrap().target, r(active, l2));

        // Hidden elements and elements of a different sketch show nothing. A locked element shows
        // the non-editable look.
        let sel = [r(active, hidden), r(other_id, foreign), r(active, locked)];
        let shown = collect(page, &sel, active);
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|s| !s.editable));
        assert!(collect(page, &sel, other_id).len() == 2);
        assert!(collect(page, &[], active).is_empty());
        page.sketch_mut(active).unwrap().visible = false;
        assert!(collect(page, &sel, active).is_empty());
    }
}
