//! The SVG export of one page (`specs/016-svg-export/contracts/svg-file.md`). One SVG unit is
//! 1 mm. Sketches and groups become `<g>` elements with the layer mark of Inkscape.
use crate::{FileError, write_atomic};
use sketchanova_doc::{Element, Geometry, Id, Page, Rgba, Sketch, TreeNode};
use sketchanova_geom::{Point, Rect};
use sketchanova_sketch::{Edge, Entity, Shape};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// The line width of "Hairline", and the minimum width of all lines.
pub const HAIRLINE_MM: f64 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Area {
    /// The full page. Positions on the page stay the same.
    Page,
    /// The bounds of the exported geometry with the margin.
    Drawing,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SvgOptions {
    pub construction: bool,
    /// Hidden sketches, groups and elements. They stay hidden in the file.
    pub hidden: bool,
    pub projected: bool,
    pub fills: bool,
    pub area: Area,
    /// Only for [`Area::Drawing`].
    pub margin_mm: f64,
    pub hairline: bool,
}

impl Default for SvgOptions {
    fn default() -> Self {
        Self {
            construction: false,
            hidden: false,
            projected: false,
            fills: true,
            area: Area::Page,
            margin_mm: 0.0,
            hairline: false,
        }
    }
}

impl SvgOptions {
    /// The options that depend only on the element. `visible` includes its profiles; the sketch
    /// tree is a different check.
    fn takes(&self, e: &Element, visible: bool) -> bool {
        !matches!(e.shape, Shape::Point { .. } | Shape::Profile { .. })
            && (self.hidden || visible)
            && (self.construction || !e.style.construction)
            && (self.projected || e.link.is_none())
    }

    fn width(&self, e: &Element) -> f64 {
        let width = f64::from(e.style.stroke_mm);
        if self.hairline || !width.is_finite() {
            HAIRLINE_MM
        } else {
            width.max(HAIRLINE_MM)
        }
    }
}

/// One shape of the file (spec 019, contracts/svg-profile.md).
struct Item<'a> {
    element: &'a Element,
    visible: bool,
    /// The closed loops of a profile. Empty for a single element.
    loops: Vec<Vec<Edge>>,
    /// The line of the shape: from the element, or from the elements of a profile in one shape.
    line: Option<&'a Element>,
    fill: Option<Rgba>,
}

/// The shapes of one sketch, back to front.
fn items<'a>(geometry: &'a Geometry, options: &SvgOptions) -> Vec<Item<'a>> {
    let drawing = geometry.drawing();
    let mut shared = BTreeMap::new();
    for id in geometry.elements.iter().flat_map(|e| e.members()) {
        *shared.entry(*id).or_insert(0_u32) += 1;
    }
    let states: BTreeMap<Id, bool> = drawing.iter().map(|d| (d.element.id, d.visible)).collect();
    // The elements that are in the file as a part of their profile.
    let mut done = BTreeSet::new();
    let mut out = Vec::new();
    for d in &drawing {
        let e = d.element;
        let own_fill = |e: &Element| e.fill.filter(|_| options.fills && e.is_natural());
        let Shape::Profile { elements } = &e.shape else {
            // A fill without a line leaves nothing if the export has no fills.
            let empty = e.shape.is_closed() && own_fill(e).is_none() && e.style.stroke[3] == 0;
            if options.takes(e, d.visible) && !done.contains(&e.id) && !empty {
                out.push(Item {
                    element: e,
                    visible: d.visible,
                    loops: Vec::new(),
                    line: Some(e),
                    fill: own_fill(e),
                });
            }
            continue;
        };
        let loops = geometry.loops(elements);
        if !loops.is_closed() || !(options.hidden || d.visible) {
            continue;
        }
        let members: Vec<&Element> = elements
            .iter()
            .filter_map(|&m| geometry.element(m))
            .collect();
        let construction = members.iter().any(|m| m.style.construction);
        let fill = e
            .fill
            .filter(|_| options.fills && (options.construction || !construction));
        let first = members.first().copied();
        let one_shape = first.is_some_and(|first| {
            members.iter().all(|m| {
                let visible = states.get(&m.id) == Some(&d.visible);
                visible
                    && own_fill(m).is_none()
                    && options.takes(m, d.visible)
                    && shared.get(&m.id) == Some(&1)
                    && m.style.stroke == first.style.stroke
                    && m.style.construction == first.style.construction
                    && options.width(m) == options.width(first)
            })
        });
        if one_shape {
            done.extend(elements.iter().copied());
        } else if fill.is_none() {
            continue;
        }
        out.push(Item {
            element: e,
            visible: d.visible,
            loops: loops.closed,
            line: first.filter(|_| one_shape),
            fill,
        });
    }
    out
}

fn exported<'a>(page: &'a Page, options: &SvgOptions) -> Vec<(&'a Geometry, Item<'a>)> {
    page.sketches()
        .into_iter()
        .filter(|v| options.hidden || v.visible)
        .flat_map(|v| {
            let geometry = &v.sketch.geometry;
            items(geometry, options)
                .into_iter()
                .map(move |i| (geometry, i))
        })
        .collect()
}

/// True if an export with `options` has one or more shapes (FR-021).
pub fn has_geometry(page: &Page, options: &SvgOptions) -> bool {
    !exported(page, options).is_empty()
}

/// A number with a maximum of 6 decimals.
fn num(v: f64) -> String {
    let text = format!("{v:.6}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0" } else { text }.to_owned()
}

/// `text` for an attribute value. XML 1.0 does not permit all characters.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' | '\n' | '\r' => out.push(' '),
            '\0'..='\x1f' | '\u{fffe}' | '\u{ffff}' => out.push('\u{fffd}'),
            c => out.push(c),
        }
    }
    out
}

/// The name with only safe characters and the id number, so equal names stay unique.
fn xml_id(name: &str, id: Id) -> String {
    let mut out: String = name
        .chars()
        .map(|c| match c {
            c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') => c,
            _ => '_',
        })
        .collect();
    if !out.starts_with(|c: char| c.is_ascii_alphabetic()) {
        out.insert(0, '_');
    }
    format!("{out}-{}", id.0)
}

fn paint(attribute: &str, [r, g, b, a]: Rgba) -> String {
    let mut out = format!(" {attribute}=\"#{r:02x}{g:02x}{b:02x}\"");
    if a < 255 {
        out.push_str(&format!(
            " {attribute}-opacity=\"{}\"",
            num(f64::from(a) / 255.0)
        ));
    }
    out
}

struct Writer<'a, P> {
    options: &'a SvgOptions,
    /// The model position of the top left corner of the file.
    left: f64,
    top: f64,
    out: String,
    done: usize,
    total: usize,
    progress: P,
}

impl<P: FnMut(f32)> Writer<'_, P> {
    /// Model position → file position: y goes down in SVG.
    fn xy(&self, p: Point) -> (String, String) {
        (num(p.x - self.left), num(self.top - p.y))
    }

    fn nodes(&mut self, nodes: &[TreeNode]) {
        for node in nodes {
            let (id, name, visible) = match node {
                TreeNode::Sketch(l) => (l.id, &l.name, l.visible),
                TreeNode::Group(g) => (g.id, &g.name, g.visible),
            };
            if !visible && !self.options.hidden {
                continue;
            }
            self.out.push_str(&format!(
                "<g id=\"{}\" inkscape:groupmode=\"layer\" inkscape:label=\"{}\"{}>\n",
                xml_id(name, id),
                escape(name),
                hide(visible)
            ));
            match node {
                TreeNode::Sketch(l) => self.sketch(l),
                TreeNode::Group(g) => self.nodes(&g.children),
            }
            self.out.push_str("</g>\n");
        }
    }

    fn sketch(&mut self, sketch: &Sketch) {
        for item in items(&sketch.geometry, self.options) {
            self.item(&sketch.geometry, &item);
            self.done += 1;
            (self.progress)(self.done as f32 / self.total as f32);
        }
    }

    fn circle(&self, center: Point, radius: f64) -> String {
        let (x, y) = self.xy(center);
        format!("<circle cx=\"{x}\" cy=\"{y}\" r=\"{}\"", num(radius))
    }

    /// The path commands of an arc after its start. SVG draws no arc that ends at its start, and
    /// two halves keep the direction clear for a sweep near 360 degrees.
    fn arc_to(&self, entity: &Entity, reversed: bool) -> String {
        let (center, radius, start_deg, sweep_deg) = match *entity {
            Entity::Arc {
                center,
                radius,
                start_deg,
                sweep_deg,
            } => (center, radius, start_deg, sweep_deg),
            Entity::Circle { center, radius } => (center, radius, 0.0, 360.0),
            _ => return String::new(),
        };
        let ends: &[f64] = if sweep_deg > 180.0 {
            &[0.5, 1.0]
        } else {
            &[1.0]
        };
        let r = num(radius);
        // The model turns counter-clockwise, and y goes down in the file.
        let flag = u8::from(reversed);
        let arcs = ends.iter().map(|end| {
            let turn = if reversed { 1.0 - end } else { *end };
            let (x, y) = self.xy(on_circle(center, radius, start_deg + sweep_deg * turn));
            format!(" A {r} {r} 0 0 {flag} {x} {y}")
        });
        arcs.collect()
    }

    /// One closed part of a path.
    fn loop_path(&self, geometry: &Geometry, edges: &[Edge]) -> String {
        let mut d = String::new();
        for (i, edge) in edges.iter().enumerate() {
            let entity = geometry
                .element(edge.element)
                .and_then(|e| geometry.resolve(e));
            let Some(entity) = entity else { continue };
            let (start, rest) = match &entity {
                Entity::Line { a, b } => {
                    let (a, b) = if edge.reversed { (b, a) } else { (a, b) };
                    let (x, y) = self.xy(*b);
                    (*a, format!(" L {x} {y}"))
                }
                Entity::Arc {
                    center,
                    radius,
                    start_deg,
                    sweep_deg,
                } => {
                    let turn = if edge.reversed { *sweep_deg } else { 0.0 };
                    let start = on_circle(*center, *radius, start_deg + turn);
                    (start, self.arc_to(&entity, edge.reversed))
                }
                Entity::Circle { center, radius } => {
                    let start = on_circle(*center, *radius, 0.0);
                    (start, self.arc_to(&entity, false))
                }
                Entity::Polygon { .. } => {
                    let corners = entity.polyline(0);
                    let mut rest = String::new();
                    for &p in corners.iter().skip(1).take(corners.len().saturating_sub(2)) {
                        let (x, y) = self.xy(p);
                        rest.push_str(&format!(" L {x} {y}"));
                    }
                    (corners.first().copied().unwrap_or_default(), rest)
                }
                Entity::Point(_) => continue,
            };
            if i == 0 {
                let (x, y) = self.xy(start);
                d = format!("M {x} {y}");
            }
            // The end of the path draws the last line.
            if i + 1 < edges.len() || !matches!(entity, Entity::Line { .. }) {
                d.push_str(&rest);
            }
        }
        d.push_str(" Z");
        d
    }

    fn single(&self, entity: &Entity) -> Option<String> {
        Some(match *entity {
            Entity::Point(_) => return None,
            Entity::Line { a, b } => {
                let ((x1, y1), (x2, y2)) = (self.xy(a), self.xy(b));
                format!("<line x1=\"{x1}\" y1=\"{y1}\" x2=\"{x2}\" y2=\"{y2}\"")
            }
            Entity::Circle { center, radius } => self.circle(center, radius),
            Entity::Arc {
                center,
                radius,
                sweep_deg,
                ..
            } if sweep_deg >= 360.0 => self.circle(center, radius),
            Entity::Arc {
                center,
                radius,
                start_deg,
                ..
            } => {
                let (x, y) = self.xy(on_circle(center, radius, start_deg));
                format!("<path d=\"M {x} {y}{}\"", self.arc_to(entity, false))
            }
            Entity::Polygon { .. } => {
                let corners = entity.polyline(0);
                // The last point repeats the first one.
                let corners: Vec<_> = corners
                    .iter()
                    .skip(1)
                    .map(|&p| {
                        let (x, y) = self.xy(p);
                        format!("{x},{y}")
                    })
                    .collect();
                format!("<polygon points=\"{}\"", corners.join(" "))
            }
        })
    }

    fn item(&mut self, geometry: &Geometry, item: &Item) {
        let shape = match &item.loops[..] {
            [] => geometry.resolve(item.element).and_then(|e| self.single(&e)),
            // A circle or a polygon alone keeps its own shape.
            [one] if one.len() == 1 => one
                .first()
                .and_then(|edge| geometry.resolve(geometry.element(edge.element)?))
                .and_then(|e| self.single(&e)),
            loops => {
                let parts: Vec<_> = loops.iter().map(|l| self.loop_path(geometry, l)).collect();
                Some(format!(
                    "<path d=\"{}\" fill-rule=\"evenodd\"",
                    parts.join(" ")
                ))
            }
        };
        let Some(shape) = shape else { return };
        let fill = item
            .fill
            .map_or(" fill=\"none\"".to_owned(), |color| paint("fill", color));
        let line = match item.line {
            Some(e) => {
                let dash = if e.style.construction {
                    " stroke-dasharray=\"2 1\""
                } else {
                    ""
                };
                let width = num(self.options.width(e));
                format!(
                    "{} stroke-width=\"{width}\"{dash}",
                    paint("stroke", e.style.stroke)
                )
            }
            None => " stroke=\"none\"".to_owned(),
        };
        self.out
            .push_str(&format!("{shape}{fill}{line}{}/>\n", hide(item.visible)));
    }
}

fn on_circle(center: Point, radius: f64, deg: f64) -> Point {
    let t = deg.to_radians();
    Point::new(center.x + radius * t.cos(), center.y + radius * t.sin())
}

const fn hide(visible: bool) -> &'static str {
    if visible { "" } else { " display=\"none\"" }
}

/// The bounds of the exported geometry with its line widths and the margin.
fn drawing_area(page: &Page, options: &SvgOptions) -> Option<Rect> {
    let margin = if options.margin_mm.is_finite() {
        options.margin_mm.max(0.0)
    } else {
        0.0
    };
    exported(page, options)
        .iter()
        .flat_map(|(geometry, item)| {
            let d = item.line.map_or(0.0, |e| options.width(e) / 2.0) + margin;
            let single = item.loops.is_empty().then_some(item.element.id);
            let edges = item.loops.iter().flatten().map(|edge| edge.element);
            edges
                .chain(single)
                .filter_map(|id| geometry.resolve(geometry.element(id)?)?.bounds())
                .map(move |b| Rect {
                    min: Point::new(b.min.x - d, b.min.y - d),
                    max: Point::new(b.max.x + d, b.max.y + d),
                })
        })
        .reduce(Rect::union)
}

/// The SVG text of `page`. `progress` gets the completed part, 0.0 to 1.0.
pub fn to_svg(page: &Page, options: &SvgOptions, progress: impl FnMut(f32)) -> String {
    let area = match options.area {
        Area::Page => None,
        Area::Drawing => drawing_area(page, options),
    }
    .unwrap_or(Rect {
        min: Point::new(0.0, 0.0),
        max: Point::new(page.width_mm, page.height_mm),
    });
    let (w, h) = (num(area.max.x - area.min.x), num(area.max.y - area.min.y));
    let mut writer = Writer {
        options,
        left: area.min.x,
        top: area.max.y,
        out: format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
             <svg xmlns=\"http://www.w3.org/2000/svg\" \
             xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" \
             width=\"{w}mm\" height=\"{h}mm\" viewBox=\"0 0 {w} {h}\" \
             stroke-linejoin=\"round\">\n"
        ),
        done: 0,
        total: exported(page, options).len(),
        progress,
    };
    writer.nodes(&page.layers);
    writer.out.push_str("</svg>\n");
    writer.out
}

/// Writes the SVG file. If a step fails, a file at `path` stays as it was.
pub fn export_svg(
    path: &Path,
    page: &Page,
    options: &SvgOptions,
    progress: impl FnMut(f32),
) -> Result<(), FileError> {
    write_atomic(path, &to_svg(page, options, progress))
}

#[cfg(test)]
mod tests {
    use super::*;
    use resvg::usvg;
    use sketchanova_doc::{Group, Project};
    use sketchanova_sketch::Ref;

    const PX_PER_MM: f32 = 96.0 / 25.4;

    fn svg(page: &Page, options: &SvgOptions) -> String {
        to_svg(page, options, |_| {})
    }

    fn parse(text: &str) -> usvg::Tree {
        usvg::Tree::from_str(text, &usvg::Options::default()).unwrap()
    }

    /// A project with one empty sketch and its id.
    fn empty() -> (Project, Id) {
        let p = Project::new("Test");
        let id = p.pages[0].sketches()[0].sketch.id;
        (p, id)
    }

    fn add(
        p: &mut Project,
        sketch: Id,
        points: &[(f64, f64)],
        shape: impl Fn(&[Id]) -> Shape,
    ) -> Id {
        let Project { ids, pages, .. } = p;
        let s = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let points: Vec<_> = points
            .iter()
            .map(|&(x, y)| s.add_point(ids, Point::new(x, y)).unwrap())
            .collect();
        s.add_element(ids, "E", shape(&points)).unwrap()
    }

    fn line(p: &mut Project, sketch: Id, a: (f64, f64), b: (f64, f64)) -> Id {
        add(p, sketch, &[a, b], |i| Shape::Line { a: i[0], b: i[1] })
    }

    fn element(p: &mut Project, sketch: Id, id: Id) -> &mut Element {
        let s = &mut p.pages[0].sketch_mut(sketch).unwrap().geometry;
        s.element_mut(id).unwrap()
    }

    fn profile(p: &mut Project, sketch: Id, members: &[Id], color: Option<Rgba>) -> Id {
        let one = members[0];
        let id = if members.len() == 1 && element(p, sketch, one).shape.is_closed() {
            one
        } else {
            let Project { ids, pages, .. } = p;
            pages[0].create_profile(ids, sketch, members).unwrap()
        };
        element(p, sketch, id).fill = color;
        id
    }

    fn polygon(p: &mut Project, sketch: Id, q: &[(f64, f64)]) -> Vec<Id> {
        (0..q.len())
            .map(|i| line(p, sketch, q[i], q[(i + 1) % q.len()]))
            .collect()
    }

    fn count(text: &str, part: &str) -> usize {
        text.matches(part).count()
    }

    /// The filled area in mm², from an image with 5 pixels for each mm.
    fn filled_area(text: &str) -> f64 {
        let tree = parse(text);
        let scale = 5.0 / PX_PER_MM;
        let size = tree.size();
        let (w, h) = (size.width() * scale, size.height() * scale);
        let mut image = resvg::tiny_skia::Pixmap::new(w.ceil() as u32, h.ceil() as u32).unwrap();
        let view = resvg::tiny_skia::Transform::from_scale(scale, scale);
        resvg::render(&tree, view, &mut image.as_mut());
        let alpha: f64 = image.pixels().iter().map(|p| f64::from(p.alpha())).sum();
        alpha / 255.0 / 25.0
    }

    #[test]
    fn a_profile_with_a_hole_is_one_shape_with_the_exact_area() {
        let mut p = Project::sample("t");
        let sketch = p.pages[0].sketches()[0].sketch.id;
        let mut all: Vec<_> = p.pages[0].sketch(sketch).unwrap().geometry.rows();
        all.push(add(&mut p, sketch, &[(148.5, 105.0)], |i| Shape::Circle {
            center: i[0],
            radius: 22.0,
        }));
        for &id in &all {
            // A thin line does not change the measured area.
            element(&mut p, sketch, id).style.stroke = [0, 0, 0, 0];
        }
        profile(&mut p, sketch, &all, Some([0, 0, 0, 255]));
        p.pages[0].layers.truncate(1);
        let text = svg(&p.pages[0], &SvgOptions::default());
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (1, 0));
        assert_eq!((count(&text, "<circle"), count(&text, " Z")), (0, 2));
        assert_eq!(count(&text, " A 20 20 "), 1);
        let pi = std::f64::consts::PI;
        let want = 200.0 * 120.0 - (1.0 - pi / 4.0) * 400.0 - pi * 22.0 * 22.0;
        let got = filled_area(&text);
        assert!((got - want).abs() / want < 1e-4, "{got} {want}");
        // Without fills, the outline stays one shape.
        let options = SvgOptions {
            fills: false,
            ..SvgOptions::default()
        };
        let text = svg(&p.pages[0], &options);
        assert_eq!(
            (count(&text, "<path"), count(&text, "fill=\"none\"")),
            (1, 1)
        );
    }

    #[test]
    fn an_arc_in_the_other_direction_keeps_its_shape() {
        // The loop goes through the arc from its end to its start.
        let (mut p, l) = empty();
        let [c, a, b] = [(50.0, 50.0), (90.0, 50.0), (50.0, 90.0)];
        let arc = add(&mut p, l, &[c, a, b], |i| Shape::Arc {
            center: i[0],
            start: i[1],
            end: i[2],
        });
        let edges = [line(&mut p, l, a, c), line(&mut p, l, c, b)];
        for id in edges.iter().chain([&arc]) {
            element(&mut p, l, *id).style.stroke = [0, 0, 0, 0];
        }
        for order in [[edges[0], edges[1], arc], [arc, edges[1], edges[0]]] {
            let mut p = p.clone();
            profile(&mut p, l, &order, Some([0, 0, 0, 255]));
            let got = filled_area(&svg(&p.pages[0], &SvgOptions::default()));
            let want = std::f64::consts::PI * 400.0;
            assert!((got - want).abs() / want < 1e-3, "{got} {want}");
        }
    }

    #[test]
    fn shared_mixed_open_and_hidden_profiles_have_each_line_one_time() {
        let left = [(0.0, 0.0), (50.0, 0.0), (50.0, 50.0), (0.0, 50.0)];
        let red = Some([255, 0, 0, 255]);
        let blue = Some([0, 0, 255, 255]);
        let default = SvgOptions::default();
        let square = || {
            let (mut p, l) = empty();
            let edges = polygon(&mut p, l, &left);
            (p, l, edges)
        };

        // Two profiles with a common edge: two fills without a line, seven lines.
        let (mut p, l, edges) = square();
        let mut second = [(50.0, 50.0), (100.0, 50.0), (100.0, 0.0), (50.0, 0.0)]
            .windows(2)
            .map(|w| line(&mut p, l, w[0], w[1]))
            .collect::<Vec<_>>();
        second.push(edges[1]);
        profile(&mut p, l, &edges, red);
        profile(&mut p, l, &second, blue);
        let text = svg(&p.pages[0], &default);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (2, 7));
        assert_eq!(count(&text, "stroke=\"none\""), 2);
        parse(&text);
        let no_fill = SvgOptions {
            fills: false,
            ..default
        };
        let text = svg(&p.pages[0], &no_fill);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (0, 7));

        // Different lines, an open profile, construction and hidden elements.
        let (mut p, l, edges) = square();
        profile(&mut p, l, &edges, red);
        element(&mut p, l, edges[0]).style.stroke = [9, 9, 9, 255];
        let text = svg(&p.pages[0], &default);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (1, 4));

        let (mut open, l2, e2) = square();
        let id2 = profile(&mut open, l2, &e2, red);
        open.pages[0]
            .remove_from_profile(l2, id2, &e2[..1])
            .unwrap();
        let text = svg(&open.pages[0], &default);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (0, 4));

        element(&mut p, l, edges[0]).style.construction = true;
        let text = svg(&p.pages[0], &default);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (0, 3));

        let hidden = SvgOptions {
            hidden: true,
            ..default
        };
        let (mut p, l, edges) = square();
        let id3 = profile(&mut p, l, &edges, red);
        element(&mut p, l, edges[0]).visible = false;
        let text = svg(&p.pages[0], &hidden);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (1, 4));
        assert_eq!(count(&text, "display=\"none\""), 1);
        element(&mut p, l, edges[0]).visible = true;
        element(&mut p, l, id3).visible = false;
        assert!(!has_geometry(&p.pages[0], &default));
        let text = svg(&p.pages[0], &hidden);
        assert_eq!((count(&text, "<path"), count(&text, "<line")), (1, 0));
        assert_eq!(count(&text, "display=\"none\""), 1);
    }

    /// The bounds of the drawn shapes in the file, in mm: left, top, right, bottom.
    fn bounds(text: &str) -> [f32; 4] {
        let b = parse(text).root().abs_bounding_box().unwrap();
        [b.left(), b.top(), b.right(), b.bottom()].map(|v| v / PX_PER_MM)
    }

    fn close(got: [f32; 4], want: [f32; 4]) {
        for (g, w) in got.iter().zip(want) {
            assert!((g - w).abs() < 0.001, "{got:?} {want:?}");
        }
    }

    #[test]
    fn samples_parse_with_the_page_size_and_all_sketches() {
        let flange = include_str!("../../../assets/samples/Flange 01.sketchanova");
        for p in [
            Project::sample("Mounting plate"),
            Project::showcase("Structure sample"),
            crate::from_json(flange).unwrap().project,
        ] {
            for page in &p.pages {
                let options = SvgOptions {
                    hidden: true,
                    ..SvgOptions::default()
                };
                let text = svg(page, &options);
                let size = parse(&text).size();
                assert!((size.width() / PX_PER_MM - page.width_mm as f32).abs() < 0.001);
                assert!((size.height() / PX_PER_MM - page.height_mm as f32).abs() < 0.001);
                // Each sketch has its label, in the drawing order.
                let mut rest = text.as_str();
                for v in page.sketches() {
                    let label = format!("inkscape:label=\"{}\"", escape(&v.sketch.name));
                    rest = &rest[rest.find(&label).unwrap()..];
                }
            }
        }
    }

    #[test]
    fn y_goes_up_in_the_model_and_down_in_the_file() {
        let (mut p, l) = empty();
        line(&mut p, l, (10.0, 20.0), (50.0, 30.0));
        let text = svg(&p.pages[0], &SvgOptions::default());
        assert!(
            text.contains("<line x1=\"10\" y1=\"190\" x2=\"50\" y2=\"180\" fill=\"none\""),
            "{text}"
        );
        close(bounds(&text), [10.0, 180.0, 50.0, 190.0]);
    }

    #[test]
    fn arcs_keep_their_direction() {
        // Start at 0 degrees, radius 10, centre (100, 100). The file centre is (100, 110).
        for (end, want, commands) in [
            ((100.0, 110.0), [100.0, 100.0, 110.0, 110.0], 1),
            ((90.0, 100.0), [90.0, 100.0, 110.0, 110.0], 1),
            ((100.0, 90.0), [90.0, 100.0, 110.0, 120.0], 2),
            ((110.0, 90.0), [90.0, 100.0, 110.0, 120.0], 2),
        ] {
            let (mut p, l) = empty();
            add(&mut p, l, &[(100.0, 100.0), (110.0, 100.0), end], |i| {
                Shape::Arc {
                    center: i[0],
                    start: i[1],
                    end: i[2],
                }
            });
            let text = svg(&p.pages[0], &SvgOptions::default());
            assert_eq!(text.matches(" A ").count(), commands, "{text}");
            // usvg changes arcs to curves, which are not exact.
            for (g, w) in bounds(&text).iter().zip(want) {
                assert!((g - w).abs() < 0.01, "{end:?} {:?}", bounds(&text));
            }
        }
    }

    #[test]
    fn an_arc_of_360_degrees_is_a_circle() {
        let (mut p, l) = empty();
        add(
            &mut p,
            l,
            &[(50.0, 50.0), (60.0, 50.0), (70.0, 50.0)],
            |i| Shape::Arc {
                center: i[0],
                start: i[1],
                end: i[2],
            },
        );
        let text = svg(&p.pages[0], &SvgOptions::default());
        assert!(text.contains("<circle cx=\"50\" cy=\"160\" r=\"10\""));
    }

    #[test]
    fn names_from_a_file_give_valid_xml_and_unique_ids() {
        let (mut p, l) = empty();
        let name = "<a & \"b\">\u{0}\u{1b}\n\u{ffff}🙂";
        p.pages[0].sketch_mut(l).unwrap().name = name.into();
        line(&mut p, l, (0.0, 0.0), (1.0, 1.0));
        let second = Sketch {
            name: name.into(),
            ..Sketch::new(&mut p.ids, "")
        };
        p.pages[0].layers.push(TreeNode::Sketch(second));
        let text = svg(&p.pages[0], &SvgOptions::default());
        parse(&text);
        assert!(text.contains("&lt;a &amp; &quot;b&quot;&gt;\u{fffd}\u{fffd} \u{fffd}🙂"));
        let ids: Vec<_> = text
            .split(" id=\"")
            .skip(1)
            .filter_map(|s| s.split('"').next())
            .collect();
        assert_eq!(ids.len(), 2);
        assert_ne!(ids[0], ids[1]);
        assert!(ids.iter().all(|i| i.starts_with('_') && i.is_ascii()));
    }

    #[test]
    fn hostile_line_widths_become_hairlines() {
        for width in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
            let (mut p, l) = empty();
            let id = line(&mut p, l, (0.0, 0.0), (10.0, 0.0));
            element(&mut p, l, id).style.stroke_mm = width;
            let options = SvgOptions {
                area: Area::Drawing,
                ..SvgOptions::default()
            };
            let text = svg(&p.pages[0], &options);
            assert!(text.contains("stroke-width=\"0.01\""));
            parse(&text);
        }
    }

    /// A page with one line of each kind: normal (x 10), construction (x 20), hidden element
    /// (x 30), hidden sketch (x 40), a projection of the normal line, a point, a filled circle.
    fn mixed() -> Project {
        let (mut p, l) = empty();
        let normal = line(&mut p, l, (10.0, 0.0), (10.0, 9.0));
        let id = line(&mut p, l, (20.0, 0.0), (20.0, 9.0));
        element(&mut p, l, id).style.construction = true;
        let id = line(&mut p, l, (30.0, 0.0), (30.0, 9.0));
        element(&mut p, l, id).visible = false;
        add(&mut p, l, &[(5.0, 5.0)], |i| Shape::Point { p: i[0] });
        let id = add(&mut p, l, &[(60.0, 50.0)], |i| Shape::Circle {
            center: i[0],
            radius: 5.0,
        });
        profile(&mut p, l, &[id], Some([255, 0, 0, 51]));
        let hidden = Sketch::new(&mut p.ids, "Hidden");
        let hidden_id = hidden.id;
        let copies = Sketch::new(&mut p.ids, "Copies");
        let copies_id = copies.id;
        let group = Group {
            id: p.ids.fresh(),
            name: "Group".into(),
            visible: false,
            locked: false,
            children: vec![TreeNode::Sketch(hidden)],
        };
        p.pages[0]
            .layers
            .extend([TreeNode::Group(group), TreeNode::Sketch(copies)]);
        line(&mut p, hidden_id, (40.0, 0.0), (40.0, 9.0));
        let Project { ids, pages, .. } = &mut p;
        pages[0]
            .project(ids, copies_id, l, Ref::Element(normal))
            .unwrap();
        p
    }

    #[test]
    fn each_option_changes_only_its_elements() {
        let p = mixed();
        let page = &p.pages[0];
        let default = SvgOptions::default();
        // The x positions of the lines, sorted.
        let lines = |options: &SvgOptions| {
            let text = svg(page, options);
            parse(&text);
            let mut x: Vec<i32> = text
                .split("<line x1=\"")
                .skip(1)
                .map(|s| s.split('"').next().unwrap().parse().unwrap())
                .collect();
            x.sort_unstable();
            (x, text)
        };
        let (x, text) = lines(&default);
        assert_eq!(x, [10]);
        assert!(!text.contains("Hidden") && !text.contains("Group"));
        assert!(text.contains("inkscape:label=\"Copies\""), "empty sketch");
        assert!(text.contains("fill=\"#ff0000\" fill-opacity=\"0.2\""));
        assert!(!text.contains("dasharray") && !text.contains("display"));

        let (x, text) = lines(&SvgOptions {
            construction: true,
            ..default
        });
        assert_eq!(x, [10, 20]);
        assert_eq!(text.matches("stroke-dasharray").count(), 1);

        let (x, text) = lines(&SvgOptions {
            hidden: true,
            ..default
        });
        assert_eq!(x, [10, 30, 40]);
        // The hidden element and the hidden group.
        assert_eq!(text.matches("display=\"none\"").count(), 2);

        let (x, _) = lines(&SvgOptions {
            projected: true,
            ..default
        });
        assert_eq!(x, [10, 10]);

        let (_, text) = lines(&SvgOptions {
            fills: false,
            ..default
        });
        assert!(!text.contains("fill=\"#") && text.contains("<circle"));

        let (_, text) = lines(&SvgOptions {
            hairline: true,
            ..default
        });
        assert_eq!(text.matches("stroke-width=\"0.01\"").count(), 2);
        assert!(text.contains("stroke=\"#1e2228\""), "keeps the colour");
    }

    #[test]
    fn the_drawing_area_fits_the_lines_and_the_margin() {
        let (mut p, l) = empty();
        let corners = [(-10.0, 5.0), (30.0, 5.0), (30.0, 25.0), (-10.0, 25.0)];
        for i in 0..4 {
            line(&mut p, l, corners[i], corners[(i + 1) % 4]);
        }
        let options = SvgOptions {
            area: Area::Drawing,
            margin_mm: 5.0,
            ..SvgOptions::default()
        };
        let text = svg(&p.pages[0], &options);
        assert!(
            text.contains("width=\"50.35mm\" height=\"30.35mm\" viewBox=\"0 0 50.35 30.35\""),
            "{text}"
        );
        close(bounds(&text), [5.175, 5.175, 45.175, 25.175]);
        for margin_mm in [-5.0, f64::NAN] {
            let options = SvgOptions {
                margin_mm,
                ..options
            };
            assert!(svg(&p.pages[0], &options).contains("width=\"40.35mm\""));
        }
    }

    #[test]
    fn points_and_unselected_geometry_do_not_count() {
        let (mut p, l) = empty();
        let default = SvgOptions::default();
        add(&mut p, l, &[(5.0, 5.0)], |i| Shape::Point { p: i[0] });
        assert!(!has_geometry(&p.pages[0], &default));
        let id = line(&mut p, l, (0.0, 0.0), (1.0, 1.0));
        element(&mut p, l, id).style.construction = true;
        assert!(!has_geometry(&p.pages[0], &default));
        assert!(has_geometry(
            &p.pages[0],
            &SvgOptions {
                construction: true,
                ..default
            }
        ));
    }

    #[test]
    fn export_reports_progress_and_a_failure_keeps_the_old_file() {
        let d = std::env::temp_dir().join(format!("sketchanova-svg-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let page = &mixed().pages[0];
        let options = SvgOptions::default();
        let path = d.join("a.svg");
        let mut parts = Vec::new();
        export_svg(&path, page, &options, |p| parts.push(p)).unwrap();
        assert_eq!(parts, [0.5, 1.0]);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), svg(page, &options));

        std::fs::write(&path, "old").unwrap();
        // A folder in place of the temporary file makes the write fail.
        std::fs::create_dir(d.join("a.svg.tmp")).unwrap();
        assert!(export_svg(&path, page, &options, |_| {}).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "old");
        std::fs::remove_dir_all(&d).unwrap();
    }

    /// The geometry of the sample "Application mark" (spec 018, contracts/mark.md). All expected
    /// values are in drawing coordinates, where Y goes down.
    #[test]
    fn application_mark_agrees_with_the_drawing() {
        use sketchanova_sketch::{Element, Entity};
        type P = (f64, f64);
        const P5: P = (37.9321, 39.4747);
        const P6: P = (30.2741, 43.2607);
        // Name, project start, project end, centre, radius, sweep, middle point.
        let arcs: [(&str, P, P, P, f64, f64, P); 6] = [
            (
                "round end",
                (69.0, 24.25),
                (69.0, 15.75),
                (69.0, 20.0),
                4.25,
                180.0,
                (73.25, 20.0),
            ),
            (
                "inner edge",
                (46.0, 24.25),
                P5,
                (46.0, 34.0),
                9.75,
                124.16,
                (37.385, 29.436),
            ),
            (
                "edge along the star",
                P6,
                P5,
                (27.0, 27.0),
                16.587,
                29.85,
                (34.354, 41.869),
            ),
            (
                "outer edge",
                (46.0, 15.75),
                P6,
                (46.0, 34.0),
                18.25,
                120.49,
                (30.155, 24.944),
            ),
            (
                "Star: upper right edge",
                (48.0, 32.0),
                (64.0, 48.0),
                (69.0, 27.0),
                21.587,
                63.22,
                (53.736, 42.264),
            ),
            (
                "centre arc",
                (46.0, 20.0),
                (46.0, 48.0),
                (46.0, 34.0),
                14.0,
                180.0,
                (32.0, 34.0),
            ),
        ];
        let project = crate::from_json(include_str!(
            "../../../assets/samples/Application mark.sketchanova"
        ))
        .unwrap()
        .project;
        assert_eq!(project.name, "Application mark");
        let page = &project.pages[0];
        assert_eq!((page.width_mm, page.height_mm), (96.0, 96.0));
        let sketches = page.sketches();
        let names: Vec<_> = sketches.iter().map(|v| v.sketch.name.as_str()).collect();
        assert_eq!(names, ["Star", "Upper hook", "Lower hook", "Centre lines"]);
        assert!(sketches[3].locked);

        let drawing = |p: Point| (p.x, 96.0 - p.y);
        let near = |a: P, b: P, tolerance: f64| (a.0 - b.0).hypot(a.1 - b.1) <= tolerance;
        // The lower hook is the upper hook turned by 180 degrees; so is each second star edge.
        let turn = |p: P, turned: bool| if turned { (96.0 - p.0, 96.0 - p.1) } else { p };
        let at = |center: Point, radius: f64, deg: f64| {
            let t = deg.to_radians();
            drawing(Point::new(
                center.x + radius * t.cos(),
                center.y + radius * t.sin(),
            ))
        };
        let file = include_str!("../../../assets/brand/mark.svg");
        let svg_text = svg(page, &SvgOptions::default());
        let mut exported_ends = Vec::new();
        for line in svg_text.lines() {
            let attr = |name: &str| {
                let rest = line.split_once(&format!(" {name}=\"")).unwrap().1;
                rest.split_once('"').unwrap().0
            };
            let n = |s: &str| s.parse::<f64>().unwrap();
            if line.starts_with("<line") {
                exported_ends.push((n(attr("x1")), n(attr("y1"))));
                exported_ends.push((n(attr("x2")), n(attr("y2"))));
            } else if line.starts_with("<path") {
                let d: Vec<_> = attr("d").split(' ').collect();
                exported_ends.push((n(d[1]), n(d[2])));
                exported_ends.push((n(d[d.len() - 2]), n(d[d.len() - 1])));
            }
        }
        // 4 star arcs and 6 elements of each hook. Construction geometry stays out.
        assert_eq!(exported_ends.len(), 2 * 16);

        for v in &sketches {
            let geometry = &v.sketch.geometry;
            let construction = v.sketch.name == "Centre lines";
            let mut joints = std::collections::BTreeMap::new();
            for e @ Element {
                name, shape, style, ..
            } in &geometry.elements
            {
                assert_eq!(style.construction, construction, "{name}");
                let entity = geometry.resolve(e).unwrap();
                let ids = shape.points();
                let pos = |i: usize| drawing(geometry.point(ids[i]).unwrap().pos);
                let (first, last) = match entity {
                    Entity::Arc {
                        center,
                        radius,
                        start_deg,
                        sweep_deg,
                    } => {
                        let turned = name.starts_with("Lower")
                            || name.ends_with("lower left edge")
                            || name.ends_with("lower right edge");
                        // The star has one row for its four edges: turn it by 90 degrees.
                        let row = arcs.iter().find(|a| name.ends_with(a.0));
                        if let Some(&(_, s, t, c, r, sweep, middle)) = row {
                            let turned = turned && !name.starts_with("Star");
                            assert!(near(pos(1), turn(s, turned), 1e-4), "{name} start");
                            assert!(near(pos(2), turn(t, turned), 1e-4), "{name} end");
                            assert!(near(drawing(center), turn(c, turned), 1e-4), "{name}");
                            assert!((radius - r).abs() <= 1e-4, "{name} radius {radius}");
                            assert!((sweep_deg - sweep).abs() < 0.01, "{name} {sweep_deg}");
                            let mid = at(center, radius, start_deg + sweep_deg / 2.0);
                            assert!(near(mid, turn(middle, turned), 1e-2), "{name} {mid:?}");
                        } else {
                            assert!(name.starts_with("Star"), "{name}");
                            assert!((radius - 21.587).abs() <= 1e-4);
                            assert!((sweep_deg - 63.22).abs() < 0.01, "{name} {sweep_deg}");
                        }
                        // The calculated ends meet the shared points.
                        assert!(near(at(center, radius, start_deg), pos(1), 1e-6), "{name}");
                        let end = at(center, radius, start_deg + sweep_deg);
                        assert!(near(end, pos(2), 1e-6), "{name}");
                        (1, 2)
                    }
                    Entity::Line { .. } => (0, 1),
                    _ => continue,
                };
                for i in [first, last] {
                    *joints.entry(ids[i]).or_insert(0) += 1;
                    if !construction {
                        let p = pos(i);
                        let text = |v: f64| num((v * 1e4).round() / 1e4);
                        let pair = format!("{} {}", text(p.0), text(p.1));
                        assert!(file.contains(&pair), "{name}: {pair} is not in mark.svg");
                        assert!(exported_ends.iter().any(|&q| near(p, q, 1e-5)), "{name}");
                    }
                }
            }
            if !construction {
                // A closed contour: each shared point joins two elements.
                assert!(joints.values().all(|&n| n == 2), "{}", v.sketch.name);
            }
        }
        let count = |i: usize| sketches[i].sketch.geometry.elements.len();
        assert_eq!([count(0), count(1), count(2), count(3)], [4, 6, 6, 7]);
    }

    /// The pixels of a file, with 4 pixels for each mm.
    fn image(text: &str) -> resvg::tiny_skia::Pixmap {
        let tree = parse(text);
        let scale = 4.0 / PX_PER_MM;
        let (w, h) = (tree.size().width() * scale, tree.size().height() * scale);
        let mut image = resvg::tiny_skia::Pixmap::new(w.ceil() as u32, h.ceil() as u32).unwrap();
        let view = resvg::tiny_skia::Transform::from_scale(scale, scale);
        resvg::render(&tree, view, &mut image.as_mut());
        image
    }

    /// Spec 031, SC-002. The SVG file is from the version that wrote the project.
    #[test]
    fn a_file_of_format_3_keeps_its_look() {
        let old = include_str!("../tests/fixtures/format-3-fills.svg");
        let file = crate::from_json(include_str!("../tests/fixtures/format-3-fills.json"));
        let new = svg(&file.unwrap().project.pages[0], &SvgOptions::default());
        let (old, new) = (image(old), image(&new));
        assert!(old.pixels().iter().any(|p| p.alpha() > 0));
        let far = old.pixels().iter().zip(new.pixels()).filter(|(a, b)| {
            let parts = |p: &resvg::tiny_skia::PremultipliedColorU8| {
                [p.red(), p.green(), p.blue(), p.alpha()]
            };
            let pairs = parts(a).into_iter().zip(parts(b));
            pairs.into_iter().any(|(a, b)| a.abs_diff(b) > 2)
        });
        assert_eq!(far.count(), 0);
        // The shape with a hidden line gives no part without the fills.
        let file = crate::from_json(include_str!("../tests/fixtures/format-3-fills.json"));
        let options = SvgOptions {
            fills: false,
            ..SvgOptions::default()
        };
        assert!(!svg(&file.unwrap().project.pages[0], &options).contains("stroke-opacity"));
    }

    /// Spec 031, FR-009 and FR-017: both fills, and each line one time.
    #[test]
    fn a_hole_with_its_own_fill_has_two_fills_and_one_line() {
        let (mut p, l) = empty();
        let mut disc = |radius: f64| {
            add(&mut p, l, &[(50.0, 50.0)], |i| Shape::Circle {
                center: i[0],
                radius,
            })
        };
        let ring = [disc(20.0), disc(8.0)];
        profile(&mut p, l, &ring, Some([255, 0, 0, 255]));
        let text = svg(&p.pages[0], &SvgOptions::default());
        assert_eq!((count(&text, "<path"), count(&text, "<circle")), (1, 0));
        element(&mut p, l, ring[1]).fill = Some([0, 0, 255, 255]);
        let text = svg(&p.pages[0], &SvgOptions::default());
        assert_eq!((count(&text, "<path"), count(&text, "<circle")), (1, 2));
        assert_eq!(count(&text, "stroke-width"), 2);
        let (red, blue) = (text.find("#ff0000").unwrap(), text.find("#0000ff").unwrap());
        assert!(red < blue, "the composed profile is behind the hole");
        // Construction geometry shows no fill, also if the export has it.
        element(&mut p, l, ring[1]).style.construction = true;
        let options = SvgOptions {
            construction: true,
            ..SvgOptions::default()
        };
        assert!(!svg(&p.pages[0], &options).contains("#0000ff"));
    }
}
