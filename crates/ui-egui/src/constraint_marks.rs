//! Constraint symbols use screen coordinates. They take no pointer input.
use crate::{
    catalogue::CATALOGUE, dimension_marks as dimensions, scene_tree_icons, theme::DARK as T,
};
use egui::{Painter, Pos2, Rect, Response, pos2, vec2};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{
    ConstraintKind as K, ConstraintState as State, DimensionLayout, Geometry, Id, Index, Ref, Shape,
};
use std::collections::{BTreeMap, BTreeSet};

fn visible_elements(g: &Geometry) -> impl Iterator<Item = &sketchanova_sketch::Element> {
    g.drawing()
        .into_iter()
        .filter(|item| item.visible)
        .map(|item| item.element)
}

pub(super) fn dimension_visible(g: &Geometry, id: Id) -> bool {
    let Some(c) = g.constraint(id).filter(|c| c.kind.accepts_place()) else {
        return false;
    };
    visible_elements(g).any(|e| {
        c.refs.iter().any(|r| match *r {
            Ref::Element(id) => e.id == id,
            Ref::Point(id) => e.shape.points().contains(&id),
        })
    })
}

pub(super) struct Warning {
    pub target: crate::draw_tool::DrawTarget,
    pub text: String,
    pub constraints: BTreeSet<Id>,
    pub locked: Vec<Id>,
    pub start: Option<f64>,
}

impl Warning {
    pub fn new(
        target: crate::draw_tool::DrawTarget,
        error: sketchanova_sketch::SketchError,
    ) -> Self {
        let text = error.to_string();
        let (constraints, locked) = match error {
            sketchanova_sketch::SketchError::ConstraintRefused {
                constraints,
                locked,
                ..
            } => (constraints.into_iter().collect(), locked),
            _ => Default::default(),
        };
        Self {
            target,
            text,
            constraints,
            locked,
            start: None,
        }
    }

    pub fn layout(&self, p: &Painter, clear: Rect) -> (Rect, std::sync::Arc<egui::Galley>) {
        let pad = crate::theme::TEXT_SPACE;
        let width = (clear.width() - 2. * pad.x - 2. * T.card_gap).clamp(1., 520.);
        let galley = p.layout(
            self.text.clone(),
            egui::FontId::proportional(14.),
            T.text,
            width,
        );
        let size = galley.size() + 2. * pad;
        let rect = Rect::from_center_size(clear.center_top() + vec2(0., 32. + size.y / 2.), size);
        (rect, galley)
    }

    pub fn paint(p: &Painter, (rect, galley): (Rect, std::sync::Arc<egui::Galley>)) {
        let card = crate::cards::card_frame();
        p.add(card.shadow.as_shape(rect, card.corner_radius));
        p.rect(
            rect,
            card.corner_radius,
            card.fill,
            egui::Stroke::new(1., T.danger),
            egui::StrokeKind::Outside,
        );
        p.galley(rect.min + crate::theme::TEXT_SPACE, galley, T.text);
    }
}

pub(super) type Hit<'a> = (Rect, Id, &'a Geometry, &'a sketchanova_sketch::Constraint);

struct Mark<'a> {
    sketch: Id,
    at: Pos2,
    geometry: &'a Geometry,
    constraint: &'a sketchanova_sketch::Constraint,
    state: State,
}

impl Mark<'_> {
    fn tip(&self, unit: Unit) -> String {
        tooltip(self.geometry, self.constraint, self.state, unit)
    }
}

#[derive(Default)]
pub(super) struct Marks<'a> {
    pub selected: Option<&'a crate::SelectedDimension>,
    pub hide_causes: bool,
    pub glow: Option<Id>,
    pub warning_box: Option<Rect>,
    items: Vec<Mark<'a>>,
    /// The visible dimensions. They show in place of a symbol (specification 039, FR-013).
    pub dimensions: Vec<Dimension<'a>>,
    /// The display unit for the tooltips.
    pub unit: Unit,
}

pub(super) struct Dimension<'a> {
    sketch: Id,
    pub geometry: &'a Geometry,
    pub constraint: &'a sketchanova_sketch::Constraint,
    pub state: State,
    /// The layout and the sign come from the index, one time for each picture.
    pub layout: DimensionLayout,
    pub sign: &'static str,
    /// A refusal cause in the dark phase of its blink.
    pub hidden: bool,
}

pub(super) fn state_text(state: State) -> &'static str {
    match state {
        State::Satisfied => "Satisfied",
        State::NotSatisfied => "Not satisfied",
        State::NoEffect => "No effect yet",
    }
}

fn command(k: &K) -> &'static str {
    match k {
        K::Horizontal | K::Vertical => crate::constrain_tool::AXIS,
        K::Radius(_) => "Radius / Diameter",
        _ => k.name(),
    }
}

fn reason(k: &K) -> &'static str {
    match k {
        K::Horizontal => "The ends have different Y coordinates.",
        K::Vertical => "The ends have different X coordinates.",
        K::Perpendicular => "The angle between the lines is not 90 degrees.",
        K::Polygon { .. } => "The polygon is not regular around its circle.",
        K::Equal => "The lengths or radii are different.",
        K::Tangent => "The elements do not have one point of contact with the same direction.",
        K::Coincident => "The point is away from the other part.",
        K::Distance(_) | K::Radius(_) | K::Angle(_) => "The geometry does not have this value.",
        _ => "This constraint has no effect yet.",
    }
}

pub(super) fn symbol(p: &Painter, rect: Rect, k: &K, side: f32, color: egui::Color32) {
    let (size, uv) = match k {
        K::Horizontal => (vec2(side, side / 2.), [88., 172., 240., 244.]),
        K::Vertical => (vec2(side / 2., side), [20., 16., 92., 168.]),
        _ => (vec2(side, side), [0., 0., 256., 256.]),
    };
    let svg = if matches!(k, K::Polygon { .. }) {
        include_str!("../../../assets/icons/commands/polygon-constraint.svg")
    } else if let Some(cmd) = CATALOGUE[0].find(command(k)) {
        cmd.icon
    } else {
        return;
    };
    let Some(icon) = scene_tree_icons::texture(p.ctx(), svg, 32.) else {
        return;
    };
    p.rect_filled(rect, 3., T.panel);
    let [x, y, a, b] = uv.map(|n| n / 256.);
    p.image(
        icon.id(),
        Rect::from_center_size(rect.center(), size),
        Rect::from_min_max(pos2(x, y), pos2(a, b)),
        color,
    );
}

pub(super) fn tooltip(
    g: &Geometry,
    c: &sketchanova_sketch::Constraint,
    state: State,
    unit: Unit,
) -> String {
    if c.derived {
        return dimensions::DERIVED.to_owned();
    }
    let parts = c
        .refs
        .iter()
        .map(|&r| g.ref_name(r))
        .collect::<Vec<_>>()
        .join(", ");
    let mut tip = format!("{} ({parts})", dimensions::title(g, c, unit));
    if state == State::Satisfied {
        tip.push_str("\nSatisfied");
    } else {
        let why = match state {
            State::NoEffect => "This constraint has no effect yet.",
            _ => reason(&c.kind),
        };
        tip.push_str(&format!("\n{} — {why}", state_text(state)));
    }
    tip
}

impl<'a> Marks<'a> {
    pub fn is_empty(&self) -> bool {
        self.items.is_empty() && self.dimensions.is_empty()
    }

    /// None selects the entire sketch. An empty set selects only refusal causes.
    pub fn add(
        &mut self,
        sketch: Id,
        g: &'a Geometry,
        index: Option<&Index>,
        ids: Option<&BTreeSet<Id>>,
        causes: Option<&BTreeSet<Id>>,
        screen: impl Fn(Point) -> Pos2,
    ) {
        let local;
        let index = match index {
            Some(i) => i,
            None => {
                local = g.index();
                &local
            }
        };
        let mut anchors = BTreeMap::new();
        let mut extra = BTreeMap::new();
        for e in visible_elements(g) {
            let anchors = if ids.is_none_or(|set| set.contains(&e.id)) {
                &mut anchors
            } else if causes.is_some() || self.selected.is_some() {
                &mut extra
            } else {
                continue;
            };
            let controls = g.control_points_of(e);
            for p in e.shape.points() {
                if let Some(point) = g.point(p) {
                    anchors.insert(Ref::Point(p), screen(point.pos));
                }
            }
            if let Some(last) = controls.last() {
                let at = match e.shape {
                    Shape::Line { .. } => screen(controls[0].pos).lerp(screen(last.pos), 0.5),
                    _ => screen(last.pos),
                };
                anchors.insert(Ref::Element(e.id), at);
            }
        }
        for c in &g.constraints {
            let cause = causes.is_some_and(|set| set.contains(&c.id));
            let kept = self.selected.is_some_and(|d| d.visible.contains(&c.id));
            let hidden = cause && self.hide_causes;
            if hidden && !c.kind.is_dimension() {
                continue;
            }
            let Some(&at) = c.refs.iter().find_map(|r| {
                anchors
                    .get(r)
                    .or_else(|| if cause || kept { extra.get(r) } else { None })
            }) else {
                continue;
            };
            if c.kind.accepts_place()
                && let Some(layout) = index.dimension_layout(c)
            {
                self.dimensions.push(Dimension {
                    sketch,
                    layout,
                    sign: dimensions::sign_of(c, |id| index.element(id)),
                    geometry: g,
                    constraint: c,
                    state: index.constraint_state(c),
                    hidden,
                });
                if c.kind.is_dimension() {
                    continue;
                }
            }
            self.items.push(Mark {
                sketch,
                at,
                geometry: g,
                constraint: c,
                state: index.constraint_state(c),
            });
        }
    }

    fn boxes(&self, clip: Rect, controls: impl Iterator<Item = Pos2>) -> Vec<Rect> {
        let cell = |p: Pos2| ((p.x / 22.).round() as i32, (p.y / 22.).round() as i32);
        let center = |x: i32, y: i32| pos2(x as f32 * 22., y as f32 * 22.);
        let mut blocked = BTreeSet::new();
        for p in controls.filter(|p| clip.expand(16.).contains(*p)) {
            let (x, y) = cell(p);
            for i in x - 1..=x + 1 {
                for j in y - 1..=y + 1 {
                    if Rect::from_center_size(center(i, j), vec2(32., 32.)).contains(p) {
                        blocked.insert((i, j));
                    }
                }
            }
        }
        // Only a row that receives a symbol needs a set of free columns.
        let (left, top) = cell(clip.min);
        let (right, bottom) = cell(clip.max);
        let mut rows: BTreeMap<i32, Option<BTreeSet<i32>>> =
            (top..=bottom).map(|y| (y, None)).collect();
        let mut boxes = Vec::with_capacity(self.items.len());
        for mark in &self.items {
            if rows.is_empty() {
                break;
            }
            if !clip.expand(22.).contains(mark.at) {
                boxes.push(Rect::NOTHING);
                continue;
            }
            let offset = if mark.constraint.kind == K::Vertical {
                vec2(22., 0.)
            } else {
                vec2(0., 26.)
            };
            let (x, y) = cell(mark.at + offset);
            let mut place = Rect::NOTHING;
            while let Some(row) = nearest(
                y,
                rows.range(..=y).next_back().map(|(&r, _)| r),
                rows.range(y..).next().map(|(&r, _)| r),
            ) {
                let Some(cols) = rows.get_mut(&row) else {
                    break;
                };
                let free = cols.get_or_insert_with(|| {
                    (left..=right)
                        .filter(|&col| {
                            let rect = Rect::from_center_size(center(col, row), vec2(20., 20.));
                            clip.contains_rect(rect)
                                && !blocked.contains(&(col, row))
                                && !self.warning_box.is_some_and(|b| b.intersects(rect))
                        })
                        .collect()
                });
                let column = nearest(
                    x,
                    free.range(..=x).next_back().copied(),
                    free.range(x..).next().copied(),
                );
                if let Some(col) = column {
                    free.remove(&col);
                    place = Rect::from_center_size(center(col, row), vec2(20., 20.));
                }
                if free.is_empty() {
                    rows.remove(&row);
                }
                if column.is_some() {
                    break;
                }
            }
            boxes.push(place);
        }
        boxes
    }

    pub fn paint_dimensions(
        &self,
        p: &Painter,
        response: &Response,
        unit: sketchanova_geom::Unit,
        screen: impl Fn(Point) -> Pos2,
    ) -> Option<Hit<'_>> {
        let mut hit = None;
        for d in self.dimensions.iter().filter(|d| !d.hidden) {
            let (g, c) = (d.geometry, d.constraint);
            let layout = &d.layout;
            let selected = self.selected.is_some_and(|s| s.id == c.id);
            let color = if selected {
                T.selection
            } else if d.state == State::NotSatisfied {
                T.danger
            } else {
                T.constraint
            };
            let text = dimensions::text(d.sign, c, layout.value, unit);
            let rect =
                dimensions::text_rect(p, screen(layout.text), text.clone(), dimensions::locked(c));
            dimensions::paint(p, &screen, layout, text, color, dimensions::locked(c));
            if selected {
                p.rect_stroke(
                    rect,
                    4.,
                    egui::Stroke::new(1.5, T.selection),
                    egui::StrokeKind::Outside,
                );
            }
            if self.glow == Some(c.id) {
                p.extend(crate::theme::glow(rect.expand(2.), false));
            }
            if response.hover_pos().is_some_and(|at| {
                rect.contains(at) && !self.warning_box.is_some_and(|b| b.contains(at))
            }) {
                hit = Some((rect, d.sketch, g, c));
                let tip = dimensions::tooltip(g, c, d.state, unit);
                response.clone().on_hover_text_at_pointer(tip);
            }
        }
        hit
    }

    pub fn paint(
        &self,
        p: &Painter,
        response: &Response,
        controls: impl Iterator<Item = Pos2>,
    ) -> Option<Hit<'_>> {
        let mut hit = None;
        let boxes = self.boxes(p.clip_rect(), controls);
        for (rect, mark) in boxes.into_iter().zip(&self.items) {
            let k = &mark.constraint.kind;
            if rect == Rect::NOTHING {
                continue;
            }
            let color = if mark.state == State::NotSatisfied {
                T.danger
            } else {
                T.constraint
            };
            symbol(p, rect, k, 16., color);
            if self.glow == Some(mark.constraint.id) {
                p.extend(crate::theme::glow(rect.expand(2.), false));
            }
            if response.hover_pos().is_some_and(|at| rect.contains(at)) {
                hit = Some((rect, mark.sketch, mark.geometry, mark.constraint));
                response
                    .clone()
                    .on_hover_text_at_pointer(mark.tip(self.unit));
            }
        }
        hit
    }
}

/// Prefer the positive direction when two cells have the same distance.
fn nearest(at: i32, lower: Option<i32>, upper: Option<i32>) -> Option<i32> {
    match (lower, upper) {
        (Some(a), Some(b)) if at.abs_diff(a) < at.abs_diff(b) => Some(a),
        _ => upper.or(lower),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Project;
    use sketchanova_io::svg::{SvgOptions, to_svg};

    #[test]
    fn unequal_sizes_and_missing_contact_have_a_reason() {
        assert!(reason(&K::Equal).contains("lengths or radii"));
        assert!(reason(&K::Tangent).contains("point of contact"));
    }

    #[test]
    fn each_stored_kind_has_a_command_icon() {
        for kind in [
            K::Fixed,
            K::Coincident,
            K::Horizontal,
            K::Vertical,
            K::Parallel,
            K::Perpendicular,
            K::Tangent,
            K::Equal,
            K::Symmetric,
            K::Distance(1.),
            K::Radius(1.),
            K::Angle(90.),
        ] {
            assert!(CATALOGUE[0].find(command(&kind)).is_some(), "{kind:?}");
        }
    }

    #[test]
    fn symbols_keep_their_size_and_stay_out_of_the_export() {
        let mut project = Project::new("Test");
        let page = &mut project.pages[0];
        let id = page.sketches()[0].sketch.id;
        let g = &mut page.sketch_mut(id).unwrap().geometry;
        let line = g
            .add_line(&mut project.ids, Point::default(), Point::new(4., 0.))
            .unwrap();
        let svg = |page: &sketchanova_doc::Page| to_svg(page, &SvgOptions::default(), |_| {});
        let before = svg(page);
        let g = &mut page.sketch_mut(id).unwrap().geometry;
        for kind in [K::Horizontal, K::Vertical] {
            g.add_constraint(&mut project.ids, kind, vec![Ref::Element(line)])
                .unwrap();
        }
        for zoom in [0.01, 1., 100.] {
            let mut marks = Marks::default();
            marks.add(Id(1), g, None, Some(&BTreeSet::from([line])), None, |p| {
                pos2(p.x as f32 * zoom, 0.)
            });
            let controls = [Pos2::ZERO, pos2(4. * zoom, 0.)];
            let boxes = marks.boxes(
                Rect::from_center_size(Pos2::ZERO, vec2(1000., 800.)),
                controls.into_iter(),
            );
            assert_eq!(boxes.len(), 2);
            assert!(!boxes[0].intersects(boxes[1]));
            assert!(boxes.iter().all(|b| b.size() == vec2(20., 20.)
                && controls.iter().all(|&p| !b.expand(6.).contains(p))));
            assert!(marks.items[1].tip(Unit::Mm).contains("different X"));
            assert!(
                marks.items[1]
                    .tip(Unit::Mm)
                    .contains(&g.ref_name(Ref::Element(line)))
            );
        }
        assert_eq!(before, svg(page));
    }

    #[test]
    fn one_shared_symbol_and_a_bounded_search_for_a_full_grid() {
        let mut g = Geometry::default();
        let mut ids = sketchanova_sketch::Ids::default();
        let lines = [Point::new(0., 2.), Point::new(3., 0.)]
            .map(|p| g.add_line(&mut ids, Point::default(), p).unwrap());
        g.add_constraint(&mut ids, K::Perpendicular, lines.map(Ref::Element).to_vec())
            .unwrap();
        let mut marks = Marks::default();
        marks.add(
            Id(1),
            &g,
            None,
            Some(&lines.into_iter().collect()),
            None,
            |_| Pos2::ZERO,
        );
        assert_eq!(marks.items.len(), 1);
        let mut crowded = Marks::default();
        for _ in 0..10000 {
            crowded.items.push(Mark {
                sketch: Id(1),
                at: Pos2::ZERO,
                geometry: &g,
                constraint: &g.constraints[0],
                state: State::Satisfied,
            });
        }
        let clip = Rect::from_center_size(Pos2::ZERO, vec2(65., 65.));
        let boxes = crowded.boxes(clip, std::iter::once(Pos2::ZERO));
        assert_eq!(boxes.len(), 8);
        for (i, b) in boxes.iter().enumerate() {
            assert!(clip.contains_rect(*b) && !b.contains(Pos2::ZERO));
            assert!(boxes[..i].iter().all(|other| !other.intersects(*b)));
        }
    }

    #[test]
    fn review_hidden_line_has_no_symbol() {
        let mut g = Geometry::default();
        let mut ids = sketchanova_sketch::Ids::default();
        let l = g
            .add_line(&mut ids, Point::default(), Point::new(10., 0.))
            .unwrap();
        g.add_constraint(&mut ids, K::Horizontal, vec![Ref::Element(l)])
            .unwrap();
        g.element_mut(l).unwrap().visible = false;
        let mut marks = Marks::default();
        marks.add(Id(1), &g, None, Some(&BTreeSet::from([l])), None, |_| {
            Pos2::ZERO
        });
        assert!(marks.items.is_empty());
    }
}
