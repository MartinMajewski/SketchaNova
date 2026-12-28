//! Constraint symbols use screen coordinates. They take no pointer input.
use crate::{catalogue::CATALOGUE, scene_tree_icons, theme::DARK as T};
use egui::{Painter, Pos2, Rect, Response, pos2, vec2};
use sketchanova_geom::Point;
use sketchanova_sketch::{
    ConstraintKind as K, ConstraintState as State, Geometry, Id, Index, Ref, Shape,
};
use std::collections::{BTreeMap, BTreeSet};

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

#[derive(Default)]
pub(super) struct Marks {
    pub causes: BTreeSet<Id>,
    pub hide_causes: bool,
    pub warning_box: Option<Rect>,
    controls: Vec<Pos2>,
    items: Vec<(Pos2, K, State, String)>,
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
        K::Fixed => "Fix",
        K::Radius(_) => "Radius / Diameter",
        _ => k.name(),
    }
}

fn reason(k: &K) -> &'static str {
    match k {
        K::Horizontal => "The ends have different Y coordinates.",
        K::Vertical => "The ends have different X coordinates.",
        K::Perpendicular => "The angle between the lines is not 90 degrees.",
        K::Coincident => "The point is away from the other part.",
        _ => "This constraint has no effect yet.",
    }
}

pub(super) fn symbol(p: &Painter, rect: Rect, k: &K, side: f32, color: egui::Color32) {
    let (size, uv) = match k {
        K::Horizontal => (vec2(side, side / 2.), [88., 172., 240., 244.]),
        K::Vertical => (vec2(side / 2., side), [20., 16., 92., 168.]),
        _ => (vec2(side, side), [0., 0., 256., 256.]),
    };
    let Some(icon) = CATALOGUE[0]
        .find(command(k))
        .and_then(|c| scene_tree_icons::texture(p.ctx(), c.icon, 32.))
    else {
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

pub(super) fn tooltip(g: &Geometry, c: &sketchanova_sketch::Constraint, state: State) -> String {
    let parts = c
        .refs
        .iter()
        .map(|&r| g.ref_name(r))
        .collect::<Vec<_>>()
        .join(", ");
    let mut tip = format!("{} ({parts})", c.kind.label());
    if state == State::Satisfied {
        tip.push_str("\nSatisfied");
    } else {
        tip.push_str(&format!("\n{} — {}", state_text(state), reason(&c.kind)));
    }
    tip
}

impl Marks {
    pub fn add(
        &mut self,
        g: &Geometry,
        index: Option<&Index>,
        ids: &BTreeSet<Id>,
        screen: impl Fn(Point) -> Pos2,
    ) {
        let mut anchors = BTreeMap::new();
        let mut extra = BTreeMap::new();
        let forced: BTreeSet<_> = if self.causes.is_empty() {
            BTreeSet::new()
        } else {
            g.constraints
                .iter()
                .filter(|c| self.causes.contains(&c.id))
                .flat_map(|c| c.refs.iter().copied())
                .collect()
        };
        for e in g
            .drawing()
            .into_iter()
            .filter(|item| item.visible)
            .map(|item| item.element)
        {
            let anchors = if ids.contains(&e.id) {
                &mut anchors
            } else if !forced.is_empty()
                && (forced.contains(&Ref::Element(e.id))
                    || e.shape
                        .points()
                        .iter()
                        .any(|&p| forced.contains(&Ref::Point(p))))
            {
                &mut extra
            } else {
                continue;
            };
            let controls = g.control_points_of(e);
            self.controls.extend(controls.iter().map(|p| screen(p.pos)));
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
            let cause = self.causes.contains(&c.id);
            if cause && self.hide_causes {
                continue;
            }
            let Some(&at) = c.refs.iter().find_map(|r| {
                anchors
                    .get(r)
                    .or_else(|| if cause { extra.get(r) } else { None })
            }) else {
                continue;
            };
            let state = index.map_or_else(|| g.constraint_state(c), |i| i.constraint_state(c));
            let tip = tooltip(g, c, state);
            self.items.push((at, c.kind.clone(), state, tip));
        }
    }

    fn boxes(&self, clip: Rect) -> Vec<Rect> {
        let mut boxes = Vec::new();
        let mut used = BTreeSet::new();
        let cell = |at: Pos2| ((at.x / 22.).round() as i32, (at.y / 22.).round() as i32);
        let center = |(x, y): (i32, i32)| pos2(x as f32 * 22., y as f32 * 22.);
        for &p in &self.controls {
            let (x, y) = cell(p);
            for i in -1..=1 {
                for j in -1..=1 {
                    let key = (x.saturating_add(i), y.saturating_add(j));
                    if Rect::from_center_size(center(key), vec2(32., 32.)).contains(p) {
                        used.insert(key);
                    }
                }
            }
        }
        for (at, k, _, _) in &self.items {
            if !clip.expand(22.).contains(*at) {
                boxes.push(Rect::NOTHING);
                continue;
            }
            let offset = if *k == K::Vertical {
                vec2(22., 0.)
            } else {
                vec2(0., 26.)
            };
            let (x, y) = cell(*at + offset);
            let mut place = Rect::NOTHING;
            // Fill the row first. If it is full, use the next row.
            let shift = |i: i32| if i % 2 == 1 { i / 2 + 1 } else { -i / 2 };
            let limit =
                (used.len() as i32).saturating_add(if self.warning_box.is_some() { 32 } else { 5 });
            'rows: for j in 0..limit.min((clip.height() / 11.) as i32) {
                for i in 0..limit.min((clip.width() / 11.) as i32) {
                    let key = (x.saturating_add(shift(i)), y.saturating_add(shift(j)));
                    let rect = Rect::from_center_size(center(key), vec2(20., 20.));
                    if clip.contains_rect(rect)
                        && !self.warning_box.is_some_and(|b| b.intersects(rect))
                        && used.insert(key)
                    {
                        place = rect;
                        break 'rows;
                    }
                }
            }
            boxes.push(place);
        }
        boxes
    }

    pub fn paint(&self, p: &Painter, response: &Response) -> Vec<Rect> {
        let boxes = self.boxes(p.clip_rect());
        for (rect, (_, k, state, tip)) in boxes.iter().copied().zip(&self.items) {
            if rect == Rect::NOTHING {
                continue;
            }
            let color = if *state == State::NotSatisfied {
                T.danger
            } else {
                T.constraint
            };
            symbol(p, rect, k, 16., color);
            if response.hover_pos().is_some_and(|at| rect.contains(at)) {
                response.clone().on_hover_text_at_pointer(tip);
            }
        }
        boxes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::Project;
    use sketchanova_io::svg::{SvgOptions, to_svg};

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
            marks.add(g, None, &BTreeSet::from([line]), |p| {
                pos2(p.x as f32 * zoom, 0.)
            });
            let boxes = marks.boxes(Rect::EVERYTHING);
            assert_eq!(boxes.len(), 2);
            assert!(!boxes[0].intersects(boxes[1]));
            assert!(boxes.iter().all(|b| b.size() == vec2(20., 20.)
                && marks.controls.iter().all(|&p| !b.expand(6.).contains(p))));
            assert!(marks.items[1].3.contains("different X"));
            assert!(marks.items[1].3.contains(&g.ref_name(Ref::Element(line))));
        }
        assert_eq!(before, svg(page));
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
        marks.add(&g, None, &BTreeSet::from([l]), |_| Pos2::ZERO);
        assert!(marks.items.is_empty());
    }
}
