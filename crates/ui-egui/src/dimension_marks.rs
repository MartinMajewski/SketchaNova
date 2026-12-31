//! The drawing of dimensions (specification 039, FR-013 to FR-017). Text and arrows have a
//! constant screen size.
use crate::theme::DARK as T;
use egui::{Color32, FontId, Painter, Pos2, Rect, Shape as Paint, Stroke, vec2};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{
    Constraint, ConstraintKind as K, ConstraintState as State, DimensionCurve, DimensionLayout,
    Element, Geometry, Id, Ref, Shape,
};

pub(crate) const DERIVED: &str = "Derived dimension. It does not control the geometry.";

const ARROW: f32 = 9.0;
/// The part of an extension line after the dimension line.
const OVERSHOOT: f32 = 4.0;

/// The sign before a value: "Ø" for a diameter and "R" for a radius.
pub(crate) fn sign(g: &Geometry, c: &Constraint) -> &'static str {
    sign_of(c, |id| g.element(id))
}

/// As [`sign`], with an element search of the caller.
pub(crate) fn sign_of<'a>(
    c: &Constraint,
    element: impl Fn(Id) -> Option<&'a Element>,
) -> &'static str {
    match (&c.kind, c.refs.first()) {
        (K::Radius(_) | K::Polygon { .. }, Some(&Ref::Element(id))) => {
            match element(id).map(|e| &e.shape) {
                Some(Shape::Circle { .. }) => "Ø ",
                _ => "R ",
            }
        }
        _ => "",
    }
}

/// The text of a dimension: 2 decimals for lengths and 1 decimal for angles.
pub(crate) fn text(sign: &str, c: &Constraint, value: f64, unit: Unit) -> String {
    let label = match c.kind {
        K::Angle(_) => format!("{value:.1}°"),
        _ => format!("{sign}{:.2} {}", unit.from_mm(value), unit.suffix()),
    };
    if c.derived {
        format!("({label})")
    } else {
        label
    }
}

/// The start of a tooltip and of a question: the type, and the value as the canvas shows it.
pub(crate) fn title(g: &Geometry, c: &Constraint, unit: Unit) -> String {
    let Some(value) = g.shown_value(c).filter(|_| c.kind.is_dimension()) else {
        return c.kind.label();
    };
    let sign = sign(g, c);
    let name = if sign == "Ø " {
        "Diameter"
    } else {
        c.kind.name()
    };
    format!("{name} {}", text(sign, c, value, unit))
}

/// The exact value, if the text hides a part of it.
fn exact(g: &Geometry, c: &Constraint, unit: Unit) -> Option<String> {
    let value = g.shown_value(c)?;
    let (shown, scale) = match c.kind {
        K::Angle(_) => (value, 10.),
        _ => (unit.from_mm(value), 100.),
    };
    let exact = || match c.kind {
        K::Angle(_) => format!("Exact value: {shown}°"),
        _ => format!("Exact value: {}{shown} {}", sign(g, c), unit.suffix()),
    };
    ((shown * scale - (shown * scale).round()).abs() > 1e-6).then(exact)
}

pub(crate) fn tooltip(g: &Geometry, c: &Constraint, state: State, unit: Unit) -> String {
    let mut tip = crate::constraint_marks::tooltip(g, c, state, unit);
    if !c.derived
        && let Some(exact) = exact(g, c, unit)
    {
        tip.push('\n');
        tip.push_str(&exact);
    }
    tip
}

fn galley(p: &Painter, text: String, color: Color32) -> std::sync::Arc<egui::Galley> {
    p.layout_no_wrap(text, FontId::proportional(12.0), color)
}

/// The rectangle of the text. A click or a drag in it belongs to the dimension.
pub(crate) fn text_rect(p: &Painter, center: Pos2, text: String, locked: bool) -> Rect {
    let size = galley(p, text, T.constraint).size() + vec2(if locked { 28. } else { 10. }, 4.0);
    Rect::from_center_size(center, size)
}

/// Draws the extension lines, the dimension line or arc, the arrows and the value.
pub(crate) fn paint(
    p: &Painter,
    screen: impl Fn(Point) -> Pos2,
    layout: &DimensionLayout,
    text: String,
    color: Color32,
    locked: bool,
) {
    let stroke = Stroke::new(1.0, color);
    for [a, b] in &layout.extensions {
        let (a, b) = (screen(*a), screen(*b));
        let more = (b - a).normalized() * OVERSHOOT;
        p.line_segment([a, b + more], stroke);
    }
    match layout.curve {
        DimensionCurve::Line([a, b]) => {
            p.line_segment([screen(a), screen(b)], stroke);
        }
        DimensionCurve::Arc {
            center,
            radius,
            start_deg,
            sweep_deg,
        } => {
            let points = (0..=48).map(|i| {
                let t = (start_deg + sweep_deg * f64::from(i) / 48.).to_radians();
                screen(Point::new(
                    center.x + radius * t.cos(),
                    center.y + radius * t.sin(),
                ))
            });
            p.add(Paint::line(points.collect(), stroke));
        }
    }
    for &(tip, (x, y)) in &layout.arrows {
        // The model has y up, and the screen has y down.
        let along = vec2(x as f32, -y as f32);
        let side = vec2(-along.y, along.x) * (ARROW / 3.0);
        let tip = screen(tip);
        let base = tip - along * ARROW;
        p.add(Paint::convex_polygon(
            vec![tip, base + side, base - side],
            color,
            Stroke::NONE,
        ));
    }
    let center = screen(layout.text);
    let rect = text_rect(p, center, text.clone(), locked);
    // The sheet colour keeps the text readable on the sheet and on the dark canvas.
    p.rect_filled(rect, 4, T.sheet);
    if locked && let Some(icon) = crate::scene_tree_icons::Role::ValueLock.texture(p.ctx()) {
        crate::scene_tree_icons::paint(p, lock_rect(rect), &icon, color);
    }
    p.galley(rect.min + vec2(5.0, 2.0), galley(p, text, color), color);
}

pub fn lock_rect(rect: Rect) -> Rect {
    Rect::from_center_size(rect.right_center() - vec2(11., 0.), vec2(16., 16.))
}
pub fn locked(c: &Constraint) -> bool {
    matches!(c.kind, K::Polygon { locked: true, .. })
}
pub const KEEP: &str =
    "Delete the polygon constraint in the constraint list to remove this dimension.";
#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_sketch::Ids;

    #[test]
    fn the_text_has_the_unit_the_sign_and_the_exact_value_in_the_tooltip() {
        let (mut g, mut ids) = (Geometry::default(), Ids::default());
        let circle = g.add_circle(&mut ids, Point::default(), 3.).unwrap();
        let d = g.dimension_of(&[Ref::Element(circle)]).unwrap();
        let c = Constraint {
            derived: false,
            id: ids.fresh(),
            kind: d.kind,
            refs: d.refs,
            place: None,
        };
        assert_eq!(title(&g, &c, Unit::Mm), "Diameter Ø 6.00 mm");
        assert_eq!(exact(&g, &c, Unit::Mm), None);
        let shown = tooltip(&g, &c, State::Satisfied, Unit::In);
        assert!(shown.starts_with("Diameter Ø 0.24 in ("), "{shown}");
        let exact = format!("Exact value: Ø {} in", 6. / 25.4);
        assert!(shown.ends_with(&exact), "{shown}");
    }
}
