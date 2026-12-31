//! Centre: the sketch plane. Model space is millimetres with y up; the camera is `View`.
//! Scroll pans, pinch or Cmd/Ctrl+scroll zooms, middle or right drag pans, click selects.
use crate::catalogue::{Command, Kind, Status, commands_for};
use crate::control;
use crate::dimension_marks;
use crate::draw_tool::{ArcPreview, DrawKind, DrawTool, Spot};
use crate::project_tool::{Hit, Part, ProjectTool, Shown, parents};
use crate::ribbon::RibbonState;
use crate::scene_tree_icons as icons;
use crate::{Tab, View, theme::DARK as T};
use egui::{
    Align2, Color32, FontId, PointerButton, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, pos2,
    vec2,
};
use sketchanova_doc::{ElementRef, Geometry, Id, Page, SAME_MM, Style};
use sketchanova_geom::Point;
use sketchanova_sketch::{Constraint, ConstraintKind as K, ConstraintState, Element, Entity, Ref};
use std::collections::BTreeSet;

/// Model ↔ screen mapping for one frame.
struct Camera {
    screen_center: Pos2,
    center: Pos2,
    zoom: f32,
}

impl Camera {
    fn to_screen(&self, p: Point) -> Pos2 {
        self.screen_center
            + vec2(
                (p.x as f32 - self.center.x) * self.zoom,
                -(p.y as f32 - self.center.y) * self.zoom,
            )
    }

    fn model_point(&self, screen: Pos2) -> Point {
        let zoom = f64::from(self.zoom);
        Point::new(
            f64::from(self.center.x)
                + (f64::from(screen.x) - f64::from(self.screen_center.x)) / zoom,
            f64::from(self.center.y)
                - (f64::from(screen.y) - f64::from(self.screen_center.y)) / zoom,
        )
    }

    fn to_model(&self, s: Pos2) -> Pos2 {
        pos2(
            self.center.x + (s.x - self.screen_center.x) / self.zoom,
            self.center.y - (s.y - self.screen_center.y) / self.zoom,
        )
    }
}

fn cursor_position(camera: &Camera, view: &View, screen: Pos2) -> Point {
    let point = camera.model_point(screen);
    if view.snap_grid && view.grid_mm > 0.0 {
        let step = f64::from(view.grid_mm);
        Point::new(
            (point.x / step).round() * step,
            (point.y / step).round() * step,
        )
    } else {
        point
    }
}

fn fit(view: &mut View, extent: sketchanova_geom::Rect, rect: Rect) {
    let margin = 48.0;
    let zx = (rect.width() - margin).max(10.0) / extent.width().max(1.0) as f32;
    let zy = (rect.height() - margin).max(10.0) / extent.height().max(1.0) as f32;
    view.zoom = zx.min(zy).clamp(0.05, 400.0);
    let c = extent.center();
    view.center = pos2(c.x as f32, c.y as f32);
}

/// True if the canvas size changed after a fit, and the user did not pan or zoom after it.
fn refit_needed(view: &View, size: egui::Vec2) -> bool {
    view.fitted
        .is_some_and(|(s, c, z)| s != size && c == view.center && z == view.zoom)
}

fn handle_input(ui: &egui::Ui, response: &egui::Response, view: &mut View) {
    if response.dragged_by(PointerButton::Middle) || response.dragged_by(PointerButton::Secondary) {
        let d = response.drag_delta() / view.zoom;
        view.center += vec2(-d.x, d.y);
    }
    let Some(cursor) = response.hover_pos() else {
        return;
    };
    let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta, i.zoom_delta()));
    view.center += vec2(-scroll.x, scroll.y) / view.zoom;
    if zoom != 1.0 {
        let cam = Camera {
            screen_center: response.rect.center(),
            center: view.center,
            zoom: view.zoom,
        };
        let anchor = cam.to_model(cursor);
        view.zoom = (view.zoom * zoom).clamp(0.05, 400.0);
        // Keep the model point under the cursor fixed.
        let off = cursor - response.rect.center();
        view.center = pos2(anchor.x - off.x / view.zoom, anchor.y + off.y / view.zoom);
    }
}

fn draw_grid(painter: &egui::Painter, cam: &Camera, view: &View, sheet: Rect, clip: Rect) {
    let step = view.grid_mm;
    if !view.show_grid || step <= 0.0 || step * cam.zoom < 4.0 {
        return;
    }
    let area = sheet.intersect(clip);
    if !area.is_positive() {
        return;
    }
    let (lo, hi) = (
        cam.to_model(area.left_bottom()),
        cam.to_model(area.right_top()),
    );
    let line = |k: i64| {
        if k % 10 == 0 {
            Stroke::new(1.0, T.grid_major)
        } else {
            Stroke::new(1.0, T.grid_minor)
        }
    };
    for k in (lo.x / step).ceil() as i64..=(hi.x / step).floor() as i64 {
        let x = cam.to_screen(Point::new(k as f64 * f64::from(step), 0.0)).x;
        painter.line_segment([pos2(x, area.top()), pos2(x, area.bottom())], line(k));
    }
    for k in (lo.y / step).ceil() as i64..=(hi.y / step).floor() as i64 {
        let y = cam.to_screen(Point::new(0.0, k as f64 * f64::from(step))).y;
        painter.line_segment([pos2(area.left(), y), pos2(area.right(), y)], line(k));
    }
}

/// A closed parent with a highlighted child is not a selected node.
fn selected_sketches(page: &Page, nodes: &BTreeSet<Id>, elements: &[ElementRef]) -> BTreeSet<Id> {
    fn visit(
        tree: &[sketchanova_doc::TreeNode],
        nodes: &BTreeSet<Id>,
        parent: bool,
        out: &mut BTreeSet<Id>,
    ) {
        use sketchanova_doc::TreeNode;
        for node in tree {
            match node {
                TreeNode::Group(g) => {
                    visit(&g.children, nodes, parent || nodes.contains(&g.id), out)
                }
                TreeNode::Sketch(s) if parent || nodes.contains(&s.id) => {
                    out.insert(s.id);
                }
                _ => {}
            }
        }
    }
    let mut out = BTreeSet::new();
    if elements.is_empty() && !nodes.is_empty() {
        visit(&page.layers, nodes, false, &mut out);
    }
    out
}

/// The elements of `refs` in one sketch, with the elements of each profile.
pub(crate) fn with_members(geometry: &Geometry, sketch: Id, refs: &[ElementRef]) -> BTreeSet<Id> {
    let in_sketch = refs.iter().filter(|r| r.sketch == sketch);
    let ids: BTreeSet<Id> = in_sketch.map(|r| r.element).collect();
    let profiles = geometry.elements.iter().filter(|e| ids.contains(&e.id));
    let members: Vec<Id> = profiles.flat_map(|e| e.members()).copied().collect();
    ids.into_iter().chain(members).collect()
}

/// The segments of a full turn. Each one is not more than 0.05 points away from the curve.
// shortcut: 4096 segments at most, draw only the visible part if a larger zoom shows corners.
fn turn_segments(radius: f32) -> u32 {
    ((std::f32::consts::PI * (10.0 * radius).sqrt()).ceil() as u32).clamp(16, 4096)
}

/// The outline of each entity that is not a circle.
fn outline(cam: &Camera, entity: &Entity) -> Vec<Pos2> {
    let segments = match *entity {
        Entity::Arc { radius, .. } => turn_segments(radius as f32 * cam.zoom),
        _ => 0,
    };
    let points = entity.polyline(segments);
    points.into_iter().map(|p| cam.to_screen(p)).collect()
}

/// The outline of a circle. `Painter::circle_stroke` draws the line outside the radius, but the
/// middle of the line must be on it, as for lines and arcs. A file can contain each positive
/// radius: a smaller one than 0.01 points gives equal points, and a very large one overflows.
fn circle_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    if radius > 1e7 {
        return Vec::new();
    }
    let radius = radius.max(0.01);
    let n = turn_segments(radius);
    (0..n)
        .map(|i| {
            let angle = i as f32 / n as f32 * std::f32::consts::TAU;
            center + radius * vec2(angle.cos(), angle.sin())
        })
        .collect()
}

fn draw_item(
    painter: &egui::Painter,
    cam: &Camera,
    entity: &Entity,
    s: &Style,
    highlight: Option<Color32>,
    opacity: f32,
) {
    let to_c = |c: [u8; 4]| {
        Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]).gamma_multiply(opacity)
    };
    let width = (s.stroke_mm * cam.zoom).max(1.0);
    // A large zoom gives many segments, so skip a curve outside the visible area.
    if let Entity::Circle { center, radius } | Entity::Arc { center, radius, .. } = *entity {
        let size = egui::Vec2::splat(2.0 * (radius as f32 * cam.zoom + width + 4.0));
        if !painter
            .clip_rect()
            .intersects(Rect::from_center_size(cam.to_screen(center), size))
        {
            return;
        }
    }
    let strokes = highlight
        .map(|c| Stroke::new(width + 4.0, c.gamma_multiply(0.45)))
        .into_iter()
        .chain([Stroke::new(width, to_c(s.stroke))]);
    for stroke in strokes {
        match *entity {
            Entity::Circle { center, radius } => {
                let mut pts = circle_points(cam.to_screen(center), radius as f32 * cam.zoom);
                if s.construction {
                    pts.extend(pts.first().copied());
                    painter.extend(Shape::dashed_line(&pts, stroke, 6.0, 4.0));
                } else {
                    painter.add(Shape::closed_line(pts, stroke));
                }
            }
            Entity::Point(p) => {
                painter.circle_filled(cam.to_screen(p), 2.5 + stroke.width / 2.0, stroke.color);
            }
            _ => {
                let pts = outline(cam, entity);
                if s.construction {
                    painter.extend(Shape::dashed_line(&pts, stroke, 6.0, 4.0));
                } else {
                    painter.add(Shape::line(pts, stroke));
                }
            }
        }
    }
}

fn length_text(unit: sketchanova_geom::Unit, mm: f64) -> String {
    format!("{:.2} {}", unit.from_mm(mm), unit.suffix())
}

fn dimension_label(
    painter: &egui::Painter,
    cam: &Camera,
    entity: &Entity,
    unit: sketchanova_geom::Unit,
) {
    let f = |mm| length_text(unit, mm);
    let (anchor, text) = match *entity {
        Entity::Line { a, b } => (
            Point::new((a.x + b.x) / 2.0, (a.y + b.y) / 2.0),
            f(a.distance(b)),
        ),
        Entity::Circle { center, radius } => (
            Point::new(center.x, center.y + radius),
            format!("Ø {}", f(radius * 2.0)),
        ),
        Entity::Arc { center, radius, .. } => (center, format!("R {}", f(radius))),
        Entity::Polygon {
            center,
            radius,
            sides,
            ..
        } => (
            Point::new(center.x, center.y + radius),
            format!("{sides} × R {}", f(radius)),
        ),
        Entity::Point(p) => (p, format!("{}, {}", f(p.x), f(p.y))),
    };
    let pos = cam.to_screen(anchor) + vec2(0.0, -14.0);
    paint_dimension(painter, pos, Align2::CENTER_CENTER, text);
}

/// True if the dimension gives the size that the automatic label of `e` gives.
fn same_size(c: &Constraint, e: &Element) -> bool {
    use sketchanova_sketch::Shape as S;
    match (&c.kind, c.refs.as_slice(), &e.shape) {
        (K::Polygon { .. }, [Ref::Element(id), ..], S::Circle { .. }) => *id == e.id,
        (K::Radius(_), [Ref::Element(id)], S::Circle { .. } | S::Arc { .. }) => *id == e.id,
        (K::Distance(_), [Ref::Point(p), Ref::Point(q)], S::Line { a, b }) => {
            (p, q) == (a, b) || (p, q) == (b, a)
        }
        _ => false,
    }
}

fn paint_dimension(painter: &egui::Painter, pos: Pos2, align: Align2, text: String) {
    let galley = painter.layout_no_wrap(text, FontId::proportional(12.0), Color32::WHITE);
    let bg = align.anchor_size(pos, galley.size() + vec2(10.0, 4.0));
    painter.rect_filled(bg, 4, T.constraint);
    painter.galley(bg.min + vec2(5.0, 2.0), galley, Color32::WHITE);
}

fn paint_arc_label(
    painter: &egui::Painter,
    clear: Rect,
    pointer: Pos2,
    anchor: Pos2,
    curve: &[Pos2],
    text: String,
) {
    let size = painter
        .layout_no_wrap(text.clone(), FontId::proportional(12.0), T.text)
        .size()
        + vec2(10.0, 4.0);
    let pos = arc_label_position(clear, pointer, anchor, size, curve);
    paint_dimension(painter, pos, Align2::CENTER_CENTER, text);
}

fn arc_label_position(
    clear: Rect,
    pointer: Pos2,
    anchor: Pos2,
    size: egui::Vec2,
    curve: &[Pos2],
) -> Pos2 {
    // Keep the first 24 points clear for the tool prompt.
    let clear = Rect::from_min_max(clear.min + vec2(0., 24.), clear.max);
    let pointer_zone = Rect::from_center_size(pointer, vec2(68.0, 64.0));
    let half = size / 2.0;
    let low = clear.min + half;
    let high = (clear.max - half).max(low);
    let at = anchor.clamp(low, high);
    let above = pos2(at.x, pointer_zone.top() - half.y - 6.0);
    let below = pos2(at.x, pointer_zone.bottom() + half.y + 6.0);
    let top = pos2(at.x, low.y);
    let bottom = pos2(at.x, high.y);
    let candidates = [
        at,
        at - vec2(0., 2. * size.y),
        at + vec2(0., 2. * size.y),
        at + vec2(0., 4. * size.y),
        at + vec2(0., 6. * size.y),
        above,
        below,
        top,
        bottom,
    ];
    let mut available = candidates.into_iter().filter(|&p| {
        clear.contains_rect(Rect::from_center_size(p, size))
            && !Rect::from_center_size(p, size).intersects(pointer_zone)
    });
    let fallback = available.clone().next().unwrap_or(above);
    available
        .find(|&p| {
            let label = Rect::from_center_size(p, size).expand(3.);
            !curve
                .windows(2)
                .any(|line| label.intersects(Rect::from_two_pos(line[0], line[1])))
        })
        .unwrap_or(fallback)
}

/// The candidates of the Project tool in place of their sketches (spec 024, FR-014). `hover` is
/// the candidate under the pointer.
fn draw_candidates(
    painter: &egui::Painter,
    cam: &Camera,
    page: &Page,
    tool: &ProjectTool,
    shown: &[Shown],
    hover: Option<Part>,
) {
    for s in shown {
        let Some(entity) = s.sketch.geometry.resolve(s.element) else {
            continue;
        };
        let hovered = s.pointed || hover == Some((s.sketch.id, Ref::Element(s.element.id)));
        let (color, opacity) = match (s.done, s.chosen || hovered) {
            (true, _) => (T.projected, 1.0),
            (false, true) => (T.candidate, 1.0),
            (false, false) => (T.candidate, 0.6),
        };
        let style = Style {
            // 0 mm gives the minimum width of 1 point; chosen is 2.5 points.
            stroke_mm: if s.chosen { 2.5 / cam.zoom } else { 0.0 },
            stroke: color.to_array(),
            construction: false,
        };
        // Blue as the row in the tree. The grey of the normal hover is weaker than the choice.
        let glow = if hovered {
            Some(T.selection)
        } else {
            s.chosen.then_some(color)
        };
        draw_item(painter, cam, &entity, &style, glow, opacity);
    }
    for part in tool.picked.iter().chain(&hover) {
        if let (sketch, Ref::Point(id)) = *part
            && let Some(p) = page.sketch(sketch).and_then(|s| s.geometry.point(id))
        {
            let (r, opacity) = if tool.picked.contains(part) {
                (4.0, 1.0)
            } else {
                (3.0, 0.8)
            };
            if hover == Some(*part) {
                painter.circle_filled(
                    cam.to_screen(p.pos),
                    r + 3.0,
                    T.selection.gamma_multiply(0.45),
                );
            }
            let color = T.candidate.gamma_multiply(opacity);
            painter.circle_filled(cam.to_screen(p.pos), r, color);
        }
    }
}

/// A command of the context menu for the application: the clipboard (FR-026, FR-027) and the
/// deletion of the selection (spec 021, FR-016).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clip {
    Copy,
    Paste,
    Delete,
}

/// What the canvas asks the application to do.
#[derive(Default)]
pub struct Out {
    pub constraint_hit: Option<(Id, Vec<ElementRef>)>,
    /// Enter finishes the Project tool.
    pub finish: bool,
    pub clip: Option<Clip>,
    pub draw_point: Option<Spot>,
    pub constraint_part: Option<Ref>,
    pub cancel_draw: bool,
    /// A click of a dimension tool: the chosen part, and the position.
    pub dimension_click: Option<(Option<Ref>, Point)>,
    /// A double-click on a dimension text.
    pub edit_dimension: Option<Id>,
    pub delete_dimension: Option<(Id, Id, Pos2)>,
}

pub struct CursorDisplay {
    painter: egui::Painter,
    bounds: Rect,
    hover: Pos2,
    line: Option<Pos2>,
    /// The pointer is over a non-editable control point (FR-014).
    locked: bool,
    /// The value of a new dimension is at the pointer.
    placing: bool,
}

const CROSS_ARM: f32 = 6.0;

impl CursorDisplay {
    /// The lock badge beside the standard pointer (FR-014).
    /// It uses the placement of the tool badge. If no position fits, only the badge is omitted.
    pub fn paint_lock(&self, cards: &[Rect]) {
        if !self.locked
            || !self.bounds.contains(self.hover)
            || cards.iter().any(|card| card.contains(self.hover))
        {
            return;
        }
        let Some(handle) = crate::scene_tree_icons::Role::Lock.texture(self.painter.ctx()) else {
            return;
        };
        let size = vec2(16.0, 16.0);
        let padding = vec2(3.0, 2.0);
        if let Some(badge) = icon_rect(self.bounds, self.hover, size + 2.0 * padding, cards) {
            self.painter.rect_filled(badge, 3, T.panel);
            crate::scene_tree_icons::paint(&self.painter, badge.shrink2(padding), &handle, T.text);
        }
    }

    pub fn paint(&self, command: &Command, ribbon: &RibbonState, cards: &[Rect]) {
        let centre = if ribbon.draw_kind().is_some() {
            self.line
        } else {
            Some(self.hover)
        };
        let Some(centre) = centre.filter(|p| self.bounds.contains(*p)) else {
            return;
        };
        if cards
            .iter()
            .any(|card| card.contains(self.hover) || card.contains(centre))
        {
            return;
        }
        if self.placing {
            // The value takes the place of the pointer, so that the badge does not cover it.
            self.painter.ctx().set_cursor_icon(egui::CursorIcon::None);
            return;
        }
        let stroke = Stroke::new(1.0, T.accent);
        for arm in [vec2(CROSS_ARM, 0.0), vec2(0.0, CROSS_ARM)] {
            self.painter
                .line_segment([centre - arm, centre + arm], stroke);
        }
        let size = egui::Vec2::splat(icons::SIZE);
        let padding = vec2(3.0, 2.0);
        if let Some(texture) = icons::texture(self.painter.ctx(), ribbon.icon(command), icons::SIZE)
            && let Some(badge) = icon_rect(self.bounds, centre, size + 2.0 * padding, cards)
        {
            self.painter.rect_filled(badge, 3, T.panel);
            let image = Rect::from_min_size(badge.min + padding, size);
            let tint = if command.modes.is_empty() {
                T.text
            } else {
                ribbon.tints(command).0.unwrap_or(T.text)
            };
            icons::paint(&self.painter, image, &texture, tint);
        }
        self.painter.ctx().set_cursor_icon(egui::CursorIcon::None);
    }
}

fn icon_rect(bounds: Rect, centre: Pos2, size: egui::Vec2, cards: &[Rect]) -> Option<Rect> {
    let high = bounds.max - size;
    if high.x < bounds.min.x || high.y < bounds.min.y {
        return None;
    }
    let x = (centre.x - size.x / 2.0).clamp(bounds.min.x, high.x);
    let y = (centre.y - size.y / 2.0).clamp(bounds.min.y, high.y);
    let gap = 9.0;
    let positions = [
        pos2(centre.x + gap, y),
        pos2(centre.x - gap - size.x, y),
        pos2(x, centre.y + gap),
        pos2(x, centre.y - gap - size.y),
        centre + vec2(gap, gap),
        centre + vec2(-gap - size.x, gap),
        centre + vec2(gap, -gap - size.y),
        centre - size - vec2(gap, gap),
    ];
    let cross = Rect::from_center_size(centre, egui::Vec2::splat(2.0 * (CROSS_ARM + 1.0)));
    let fits = |icon: Rect| {
        bounds.contains_rect(icon)
            && !cross.intersects(icon)
            && cards.iter().all(|card| !card.intersects(icon))
    };
    let candidates = positions.map(|min| Rect::from_min_size(min, size));
    if let Some(icon) = candidates.into_iter().find(|&icon| fits(icon)) {
        return Some(icon);
    }

    // Try a small shift past a card edge.
    for icon in candidates {
        for card in cards.iter().filter(|card| card.intersects(icon)) {
            for shift in [
                vec2(card.right() - icon.left() + 1.0, 0.0),
                vec2(card.left() - icon.right() - 1.0, 0.0),
                vec2(0.0, card.bottom() - icon.top() + 1.0),
                vec2(0.0, card.top() - icon.bottom() - 1.0),
            ] {
                let shifted = icon.translate(shift);
                if shift.length_sq() <= gap * gap && fits(shifted) {
                    return Some(shifted);
                }
            }
        }
    }
    None
}

/// The movement in screen points from which a press on a control point becomes a drag.
const DRAG_START: f32 = 3.0;

/// One frame of a control point drag. It writes the geometry at the pointer position into the
/// page, from a copy of the page at the press. An invalid position keeps the last valid state.
/// It reads the pointer outside the canvas too. Returns the drag position once the drag started.
fn drag_step(ui: &egui::Ui, tab: &mut Tab, clear: Rect) -> Option<Point> {
    let drag = tab.control_drag.as_mut()?;
    let was_started = drag.started;
    let pointer = ui.input(|i| i.pointer.latest_pos())?;
    drag.started |= pointer.distance(drag.press) > DRAG_START;
    if !drag.started {
        return None;
    }
    let cam = Camera {
        screen_center: clear.center(),
        center: tab.view.center,
        zoom: tab.view.zoom,
    };
    let to = cursor_position(&cam, &tab.view, pointer);
    let mut next = drag.before.clone();
    let moved = match drag.grab {
        control::Grab::Point(target, key) => next.drag_control(target, key, to).is_ok(),
        control::Grab::Dimension { id, offset } => {
            let at = cam.model_point(pointer);
            let at = Point::new(at.x + offset.0, at.y + offset.1);
            let sketch = drag.sketch;
            if !was_started && dimension_locked(&next, sketch, id) {
                // The lock reaction (FR-018). The press stays, so that it does not select.
                tab.control_drag = None;
                lock_dimension(ui, tab, sketch, id);
                return None;
            }
            let place = next.sketch(sketch).and_then(|s| {
                let c = s.geometry.constraint(id)?;
                s.geometry.dimension_place(c, at)
            });
            place.is_some_and(|place| next.move_dimension(sketch, id, place).is_ok())
        }
    };
    if moved && let Some(page) = tab.project.pages.get_mut(drag.page) {
        *page = next;
    }
    Some(to)
}

pub(super) fn dimension_locked(page: &Page, sketch: Id, id: Id) -> bool {
    page.sketches()
        .into_iter()
        .find(|v| v.sketch.id == sketch)
        .is_some_and(|v| {
            let g = &v.sketch.geometry;
            v.locked || g.constraint(id).is_some_and(|c| g.constraint_locked(c))
        })
}

/// Shows the locks that keep the dimension `id` (specification 028).
pub(super) fn lock_dimension(ui: &egui::Ui, tab: &mut Tab, sketch: Id, id: Id) {
    let Some(page) = tab.project.pages.get(tab.page) else {
        return;
    };
    let Some(g) = page.sketch(sketch).map(|s| &s.geometry) else {
        return;
    };
    let Some(c) = g.constraint(id) else {
        return;
    };
    let rows: Vec<_> = g
        .elements_of_constraint(c)
        .into_iter()
        .flat_map(|e| {
            let r = ElementRef {
                sketch,
                element: e.id,
            };
            crate::layers::lock_rows(page, r, &tab.closed_groups, &tab.expanded_sketches)
        })
        .collect();
    tab.scroll_row = rows.last().copied();
    tab.lock_flash = Some((rows, ui.input(|i| i.time)));
    ui.ctx().request_repaint();
}

pub(crate) fn screen_pos(view: &View, clear: Rect, at: Point) -> Pos2 {
    let cam = Camera {
        screen_center: clear.center(),
        center: view.center,
        zoom: view.zoom,
    };
    cam.to_screen(at)
}

/// `clear` is the canvas space that no card covers. Fit and the hint line use it. If `menu_open`,
/// a menu or the About window was open at the frame start: the click was for it, not for the canvas.
#[allow(clippy::too_many_arguments)]
pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    ribbon: &mut RibbonState,
    clear: Rect,
    menu_open: bool,
    mut project: Option<&mut ProjectTool>,
    mut line: Option<&mut DrawTool>,
    connect_points: bool,
    field: Option<(Id, &Constraint)>,
) -> (Out, Option<CursorDisplay>) {
    tab.check_dimension_selection();
    let tool = ribbon.tool;
    let active = tab.active_sketch();
    let (response, painter) = ui.allocate_painter(ui.available_size(), Sense::click_and_drag());
    let rect = response.rect;
    if matches!(line.as_deref().map(|t| t.kind), Some(DrawKind::Polygon(_)))
        && !menu_open
        && !ui.ctx().text_edit_focused()
        && tab.name_edit.is_none()
        && response.hovered()
    {
        let delta = ui.input_mut(|i| {
            use egui::{Key, Modifiers};
            i32::from(i.consume_key(Modifiers::NONE, Key::ArrowUp))
                - i32::from(i.consume_key(Modifiers::NONE, Key::ArrowDown))
        });
        if delta != 0 {
            // egui sets the focus direction before the controls read the key.
            ui.memory_mut(|m| m.move_focus(egui::FocusDirection::None));
            let sides = &mut ribbon.prefs.polygon_sides;
            *sides = (*sides + delta).clamp(3, 64);
        }
    }
    painter.rect_filled(rect, 0, T.canvas);
    // shortcut: the drag uses the camera of the last frame, call it after `handle_input` when a pan or zoom during a drag matters.
    let drag_pos = drag_step(ui, tab, clear);
    let Some(page) = tab.project.pages.get(tab.page) else {
        return (Out::default(), None);
    };
    let view = &mut tab.view;

    if view.fit_pending || refit_needed(view, clear.size()) {
        fit(view, page.extent(), clear);
        view.fit_pending = false;
        view.fitted = Some((clear.size(), view.center, view.zoom));
    }
    handle_input(ui, &response, view);
    let cam = Camera {
        screen_center: clear.center(),
        center: view.center,
        zoom: view.zoom,
    };

    // The sheet, with a soft shadow, and its grid.
    let sheet = Rect::from_two_pos(
        cam.to_screen(Point::new(0.0, 0.0)),
        cam.to_screen(Point::new(page.width_mm, page.height_mm)),
    );
    painter.rect_filled(sheet.translate(vec2(3.0, 4.0)), 2, T.sheet_shadow);
    painter.rect_filled(sheet, 2, T.sheet);
    draw_grid(&painter, &cam, view, sheet, rect);
    painter.rect_stroke(
        sheet,
        2,
        Stroke::new(1.0, T.grid_major),
        StrokeKind::Outside,
    );
    let origin = cam.to_screen(Point::default());
    painter.arrow(
        origin,
        vec2(28.0, 0.0),
        Stroke::new(1.5, Color32::from_rgb(202, 71, 61)),
    );
    painter.arrow(
        origin,
        vec2(0.0, -28.0),
        Stroke::new(1.5, Color32::from_rgb(18, 141, 69)),
    );

    let hover = response.hover_pos();
    // A press on an editable control point starts a control point drag (FR-013).
    let tool_input = line.is_some() || project.is_some();
    let was_press = tab.control_press;
    let mut hot = None;
    let mut hover_editable = false;
    let mut hover_locked = false;
    let index = active
        .filter(|_| !tool_input && !tab.selection.is_empty())
        .and_then(|a| page.sketch(a))
        .map(|s| s.geometry.index());
    let controls = |selection: &[ElementRef]| {
        active
            .zip(index.as_ref())
            .map(|(a, i)| control::collect_with_index(page, selection, a, i))
            .unwrap_or_default()
    };
    let before = tab.selection.clone();
    let shown = controls(&before);
    if !tool_input && !menu_open {
        let under = hover
            .and_then(|h| control::hit(&shown, |p| cam.to_screen(p), h))
            .map(|i| shown[i]);
        hover_locked = under.is_some_and(|s| !s.editable);
        if let Some(s) = under.filter(|s| s.editable) {
            hover_editable = true;
            hot = Some((s.target, s.cp.key));
            if !was_press && ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
                tab.control_press = true;
                tab.control_drag = Some(control::ControlDrag {
                    page: tab.page,
                    sketch: s.target.sketch,
                    grab: control::Grab::Point(s.target, s.cp.key),
                    press: hover.unwrap_or_default(),
                    started: false,
                    before: page.clone(),
                    tool,
                });
            }
        }
        if let Some(d) = &tab.control_drag
            && let control::Grab::Point(target, key) = d.grab
        {
            hot = Some((target, key));
        }
    }
    let cancel = ui.scope_id().with("cancel diameter tooltip");
    if ui.input(|i| i.pointer.primary_pressed() || !i.pointer.primary_down()) {
        ui.data_mut(|d| d.remove::<bool>(cancel));
    }
    if ui.input(|i| i.pointer.primary_down() && i.key_down(egui::Key::Escape)) {
        ui.data_mut(|d| d.insert_temp(cancel, true));
    }
    if !menu_open
        && !tool_input
        && ui.input(|i| i.pointer.primary_down())
        && let Some(pointer) = ui.input(|i| i.pointer.latest_pos())
        && let Some((target, key)) = tab
            .control_drag
            .as_ref()
            .and_then(|d| match d.grab {
                control::Grab::Point(r, k) if d.started => Some((r, k)),
                _ => None,
            })
            .or_else(|| {
                let origin = ui.input(|i| i.pointer.press_origin())?;
                let cp = shown[control::hit(&shown, |p| cam.to_screen(p), origin)?];
                (!cp.editable
                    && cp.cp.key == sketchanova_sketch::ControlKey::Circumference
                    && !ui.data(|d| d.get_temp::<bool>(cancel).unwrap_or_default()))
                .then_some((cp.target, cp.cp.key))
            })
        && let Some(view) = page
            .sketches()
            .into_iter()
            .find(|v| v.sketch.id == target.sketch && !v.locked)
        && let Some(diameter) = crate::polygon::drag_circle(
            &view.sketch.geometry,
            target.element,
            key,
            |center, distance| {
                (cam.to_screen(center).distance(pointer) - distance as f32 * cam.zoom).abs()
                    > control::PICK
            },
        )
    {
        let unit = tab.project.unit;
        egui::Area::new(egui::Id::unique("diameter lock"))
            .order(egui::Order::Tooltip)
            .interactable(false)
            .fixed_pos(pointer + vec2(12., 16.))
            .show(ui.ctx(), |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.label(format!(
                        "The diameter is locked at {:.2} {}. Unlock it in the properties panel.",
                        unit.from_mm(diameter),
                        unit.suffix()
                    ));
                });
            });
    }
    // The dimension text under the pointer. A control point has priority, and the text has
    // priority over an element (specification 039, FR-018).
    let text_hit = active
        .zip(hover)
        .filter(|_| tool.is_none() && !tool_input && !menu_open && hot.is_none() && !hover_locked)
        .and_then(|(a, h)| {
            let v = page.sketches().into_iter().find(|v| v.sketch.id == a)?;
            let g = &v.sketch.geometry;
            if !v.visible || !g.constraints.iter().any(|c| c.kind.accepts_place()) {
                return None;
            }
            let all = selected_sketches(page, &tab.selected_nodes, &tab.selection).contains(&a);
            let selected = with_members(g, a, &tab.selection);
            let causes = ribbon
                .warning
                .as_ref()
                .filter(|w| w.target.sketch_id == a && !w.constraints.is_empty())
                .map(|w| &w.constraints);
            if !all
                && selected.is_empty()
                && causes.is_none()
                && !crate::dimension_in(tab.dimension.as_ref(), g)
            {
                return None;
            }
            let mut marks = crate::constraint_marks::Marks::default();
            marks.selected = tab.dimension.as_ref();
            // A dimension in the dark phase of its blink takes no pointer input.
            let start = ribbon.warning.as_ref().and_then(|w| w.start);
            marks.hide_causes =
                start.is_some_and(|s| crate::layers::flash(ui.ctx(), s) == Some(false));
            marks.add(
                a,
                g,
                index.as_ref(),
                (!all).then_some(&selected),
                causes,
                |p| cam.to_screen(p),
            );
            marks
                .dimensions
                .iter()
                .rev()
                .filter(|d| !d.hidden && !ribbon.dark_causes.contains(&d.constraint.id))
                .find_map(|d| {
                    let layout = &d.layout;
                    let text =
                        dimension_marks::text(d.sign, d.constraint, layout.value, tab.project.unit);
                    let rect = dimension_marks::text_rect(
                        &painter,
                        cam.to_screen(layout.text),
                        text,
                        dimension_marks::locked(d.constraint),
                    );
                    let lock = dimension_marks::locked(d.constraint)
                        && dimension_marks::lock_rect(rect).contains(h);
                    let grab = cam.model_point(h);
                    let offset = (layout.text.x - grab.x, layout.text.y - grab.y);
                    rect.contains(h)
                        .then_some((a, d.constraint.id, offset, h, lock))
                })
        });
    let mut edit_dimension = None;
    let mut select_dimension = None;
    if let Some((sketch, id, offset, press, lock)) = text_hit {
        if !was_press && ui.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
            tab.control_press = true;
            tab.control_drag = Some(control::ControlDrag {
                page: tab.page,
                sketch,
                grab: control::Grab::Dimension { id, offset },
                press,
                started: false,
                before: page.clone(),
                tool,
            });
        }
        if response.secondary_clicked()
            || (response.clicked()
                && tab.control_drag.as_ref().is_some_and(|d| {
                    !d.started
                        && matches!(d.grab,control::Grab::Dimension{id:pressed,..} if pressed==id)
                }))
        {
            select_dimension = Some((sketch, id));
        }
        if !lock
            && response.double_clicked()
            && page
                .sketch(sketch)
                .and_then(|s| s.geometry.constraint(id))
                .is_some_and(|c| !c.derived)
        {
            if dimension_locked(page, sketch, id) {
                edit_dimension = Some(Err((sketch, id)));
            } else {
                edit_dimension = Some(Ok(id));
            }
        }
    }
    // Hover, pick and draw. Picking tolerance is 6 screen points.
    // Other sketches are visual reference (FR-064, FR-065) and react only to the command key
    // (spec 026).
    let cursor = hover.map(|s| cam.to_model(s));
    let at = cursor.zip(active).map(|(c, a)| {
        (
            Point::new(f64::from(c.x), f64::from(c.y)),
            f64::from(6.0 / cam.zoom),
            a,
        )
    });
    let own = at.and_then(|(p, tol, a)| page.pick(p, tol, a));
    let constraint = line.as_deref().filter(|t| t.command().is_some());
    let dimension = line.as_deref().filter(|t| t.dimension_command().is_some());
    // A tool that chooses geometry, not a position on the grid.
    let picking = constraint.or(dimension);
    let pick = picking.filter(|_| !menu_open).and_then(|t| {
        let g = &t.target.sketch_view(page)?.sketch.geometry;
        t.pick(g, cam.model_point(hover?), f64::from(6. / cam.zoom))
    });
    // An editable control point has priority (spec 026, FR-005).
    let inactive = at
        .filter(|_| own.is_none() && hot.is_none() && tool.is_none() && !tool_input)
        .and_then(|(p, tol, a)| page.pick_inactive(p, tol, a));
    let command = ui.input(|i| i.modifiers.command);
    // No unlocked line is below the pointer, so a lock applies to this one (spec 028, FR-008).
    let blocked = at
        .filter(|_| command && own.is_none() && inactive.is_none())
        .filter(|_| hot.is_none() && tool.is_none() && !tool_input)
        .and_then(|(p, tol, _)| page.pick_any(p, tol));
    // An element has priority over a fill (spec 019, FR-042).
    let hovered = own.or(inactive.filter(|_| command)).or_else(|| {
        at.filter(|_| blocked.is_none())
            .and_then(|(p, _, a)| page.pick_fill(p, a))
    });
    let reference = inactive
        .and_then(|r| {
            let key = if ui.ctx().os().is_mac() {
                "Command"
            } else {
                "Control"
            };
            let name = &page.sketch(r.sketch)?.name;
            let tip = format!("{name}\n{key}+Click to select element and sketch");
            Some((r.sketch, tip))
        })
        .or_else(|| {
            at.filter(|_| hovered.is_none())
                .and_then(|(p, tol, a)| page.hit(p, tol, a))
        });
    let mut candidate = None;
    if let Some(tool) = project.as_deref_mut() {
        if hover.is_some() {
            tool.in_tree = None;
        }
        candidate = cursor.filter(|_| !menu_open).and_then(|c| {
            let at = Point::new(f64::from(c.x), f64::from(c.y));
            ProjectTool::candidate_at(&tool.shown(page), at, f64::from(6.0 / cam.zoom))
        });
        // Below the layers card, the open tree would grow under the pointer and close again.
        let reveal = candidate.filter(|_| hover.is_some_and(|h| h.x >= clear.left()));
        if tool.reveal != reveal {
            tool.reveal = reveal;
            tool.kept = false;
        }
    }
    // The candidate gives the names, not a different element in front of it (spec 024, FR-020).
    let reference = candidate
        .and_then(|Hit { part, element }| {
            let point = if matches!(part.1, Ref::Point(_)) {
                "point of "
            } else {
                ""
            };
            let source = page.sketch(part.0)?;
            let (sketch, e) = (&source.name, source.geometry.element(element)?);
            Some((part.0, format!("{sketch}: {point}{}", e.name)))
        })
        .or(reference);
    let reference = reference.filter(|_| text_hit.is_none());
    let hovered = hovered.filter(|_| text_hit.is_none());
    tab.hover_sketch = reference.as_ref().map(|(id, _)| *id);
    // The Project tool shows its candidate in the tree.
    tab.hover_element = at.filter(|_| project.is_none()).and_then(|(p, tol, _)| {
        own.or(inactive)
            .or(hovered)
            .or_else(|| page.pick_any(p, tol))
    });
    if text_hit.is_some() {
        tab.hover_element = None;
    }
    if let Some((_, name)) = &reference {
        response.clone().on_hover_text_at_pointer(name);
    }
    // The Project tool: a click picks or clears a candidate (FR-064); Enter finishes (FR-068).
    let mut finish = false;
    if let Some(tool) = project.as_deref_mut() {
        if response.clicked()
            && let Some(hit) = candidate
        {
            tool.toggle(page, hit.part);
            // The tree is open to the candidate only for the pointer. A selection keeps it open.
            if tool.picked.contains(&hit.part) && tool.reveal.is_some() {
                parents(page, hit.part.0, hit.element)
                    .open(&mut tab.closed_groups, &mut tab.expanded_sketches);
                tool.kept = true;
            }
            ui.ctx().request_repaint();
        }
        finish = !menu_open
            && !tool.picked.is_empty()
            && !ui.ctx().egui_wants_keyboard_input()
            && ui.input(|i| i.key_pressed(egui::Key::Enter));
    }
    // With no active tool, a click or a right-click selects (FR-013, FR-014).
    // shortcut: the guard blocks only selection clicks, extend it to tool clicks with the first drawing tool spec.
    // A right-click on a selected element keeps the selection for its context menu.
    // A control point press and its release do not select, also after a cancel (FR-015, FR-022).
    // A press on a dimension selects only after a release without a drag.
    if tool.is_none() && !menu_open && !was_press && !tab.control_press && text_hit.is_none() {
        // The canvas has no sequence for a range, so both keys add (spec 021, FR-007).
        // An element of an inactive sketch starts a new selection (spec 026, FR-002).
        let other = hovered.filter(|r| Some(r.sketch) != active);
        let add = other.is_none() && ui.input(|i| i.modifiers.shift || i.modifiers.command);
        if let Some(r) = other.filter(|_| response.clicked() || response.secondary_clicked()) {
            tab.active_sketches.insert(page.id, r.sketch);
            ui.ctx().request_repaint();
        }
        let mut picked = false;
        if response.clicked() {
            if let Some(r) = blocked {
                let rows =
                    crate::layers::lock_rows(page, r, &tab.closed_groups, &tab.expanded_sketches);
                tab.scroll_row = rows.last().copied();
                tab.lock_flash = Some((rows, ui.input(|i| i.time)));
                ui.ctx().request_repaint();
            }
            // A click on an element of an inactive sketch changes nothing (spec 028, FR-007).
            if hovered.is_some() || (reference.is_none() && !add) {
                tab.dimension = None;
                crate::select(&mut tab.selection, hovered, add);
                tab.selected_nodes.clear();
                picked = true;
            }
        } else if response.secondary_clicked()
            && !hovered.is_some_and(|h| {
                page.sketch(h.sketch).is_some_and(|l| {
                    with_members(&l.geometry, h.sketch, &tab.selection).contains(&h.element)
                })
            })
        {
            tab.dimension = None;
            crate::select(&mut tab.selection, hovered, false);
            tab.selected_nodes.clear();
            picked = true;
        }
        // The tree opens down to the row of the element (spec 028, FR-005).
        if let Some(r) = hovered.filter(|r| picked && tab.selection.contains(r)) {
            parents(page, r.sketch, r.element)
                .open(&mut tab.closed_groups, &mut tab.expanded_sketches);
            tab.scroll_row = Some(r.element);
            ui.ctx().request_repaint();
        }
    }
    let selected_kind = tab
        .selection
        .first()
        .and_then(|&r| page.element(r))
        .map(|(_, e)| e.shape.kind());
    let mut clip = None;
    let mut delete_dimension = None;
    if tool.is_none() {
        // The selection can be new in this frame.
        let crate::Actions { menu, refused } = crate::actions(page, &tab.selection);
        ribbon.refused = refused;
        response.context_menu(|ui| {
            if let Some((sketch, id)) =
                select_dimension.or_else(|| tab.dimension.as_ref().map(|d| (d.sketch, d.id)))
            {
                crate::controls::menu_buttons(ui);
                let why = if page
                    .sketch(sketch)
                    .and_then(|s| s.geometry.constraint(id))
                    .is_some_and(|c| matches!(c.kind, K::Polygon { .. }))
                {
                    Some(dimension_marks::KEEP)
                } else if page
                    .sketches()
                    .iter()
                    .any(|v| v.sketch.id == sketch && v.locked)
                {
                    Some("The sketch is locked.")
                } else if dimension_locked(page, sketch, id) {
                    Some("A locked element uses this constraint.")
                } else {
                    None
                };
                if crate::delete_entry(ui, "Delete", Some("Del"), why) {
                    delete_dimension = Some((
                        sketch,
                        id,
                        ui.input(|i| i.pointer.latest_pos())
                            .unwrap_or(ui.min_rect().center()),
                    ));
                    ui.close();
                }
                return;
            }
            // A long menu scrolls, so that its last commands stay in the window.
            let height = ui.ctx().content_rect().height() - 40.0;
            egui::ScrollArea::vertical()
                .max_height(height)
                .min_scrolled_height(height)
                .show(ui, |ui| {
                    crate::controls::menu_buttons(ui);
                    if let Some(kind) = selected_kind {
                        context_menu(ui, ribbon, kind, &menu);
                    }
                    clip = crate::clipboard_buttons(
                        ui,
                        page,
                        &tab.selection,
                        selected_kind.is_some(),
                        ribbon.tool.is_some(),
                    );
                    if clip.is_some() {
                        ui.close();
                    }
                    if !tab.selection.is_empty()
                        && crate::delete_button(ui, page, &tab.selected_nodes, &tab.selection, None)
                    {
                        ui.close();
                        clip = Some(Clip::Delete);
                    }
                });
        });
    }
    let controls_before = shown;
    let shown = project.as_deref().map(|t| t.shown(page));
    let whole = selected_sketches(page, &tab.selected_nodes, &tab.selection);
    let mut marks = crate::constraint_marks::Marks::default();
    marks.selected = tab.dimension.as_ref();
    if let Some(w) = &mut ribbon.warning {
        let start = *w.start.get_or_insert_with(|| {
            let now = ui.input(|i| i.time);
            if !w.locked.is_empty() {
                let rows: Vec<_> = w
                    .locked
                    .iter()
                    .flat_map(|&element| {
                        crate::layers::lock_rows(
                            page,
                            ElementRef {
                                sketch: w.target.sketch_id,
                                element,
                            },
                            &tab.closed_groups,
                            &tab.expanded_sketches,
                        )
                    })
                    .collect();
                tab.scroll_row = rows.last().copied();
                tab.lock_flash = Some((rows, now));
            }
            now
        });
        if !w.constraints.is_empty() {
            marks.hide_causes = crate::layers::flash(ui.ctx(), start) == Some(false);
        }
    }
    let preview = |id: Id| project.as_deref().is_some_and(|t| t.is_source(page, id));
    for v in page
        .sketches()
        .into_iter()
        .filter(|v| v.visible && !preview(v.sketch.id))
    {
        let geometry = &v.sketch.geometry;
        let opacity = if Some(v.sketch.id) == active {
            1.0
        } else {
            0.5
        };
        // An element has the highlight of its profile.
        let selected = with_members(geometry, v.sketch.id, &tab.selection);
        let under_pointer = with_members(geometry, v.sketch.id, hovered.as_slice());
        let choices = picking
            .filter(|t| t.target.sketch_id == v.sketch.id)
            .map(|t| [t.first, t.second, pick])
            .unwrap_or_default();
        let causes = ribbon
            .warning
            .as_ref()
            .filter(|w| w.target.sketch_id == v.sketch.id && !w.constraints.is_empty())
            .map(|w| &w.constraints);
        let all = whole.contains(&v.sketch.id);
        if !geometry.constraints.is_empty()
            && (all
                || !selected.is_empty()
                || causes.is_some()
                || crate::dimension_in(tab.dimension.as_ref(), geometry))
        {
            marks.add(
                v.sketch.id,
                geometry,
                index.as_ref().filter(|_| active == Some(v.sketch.id)),
                (!all).then_some(&selected),
                causes,
                |p| cam.to_screen(p),
            );
        }
        let related = tab
            .dimension
            .as_ref()
            .filter(|d| d.sketch == v.sketch.id)
            .and_then(|d| geometry.constraint(d.id))
            .map(|c| geometry.elements_of_constraint(c))
            .unwrap_or_default();
        for item in geometry.drawing().into_iter().filter(|item| item.visible) {
            let e = item.element;
            if let Some([r, g, b, a]) = e.fill
                && let Some(rings) = geometry.rings(e, 96)
            {
                let rings: Vec<Vec<Pos2>> = rings
                    .iter()
                    .map(|ring| ring.iter().map(|&p| cam.to_screen(p)).collect())
                    .collect();
                let color = Color32::from_rgba_unmultiplied(r, g, b, a).gamma_multiply(opacity);
                painter.extend(crate::fill::mesh(&rings, color).map(Shape::mesh));
            }
            let Some(entity) = geometry.resolve(e) else {
                continue;
            };
            let chosen = Some(Ref::Element(e.id));
            let highlight = if choices[0] == chosen || choices[1] == chosen {
                Some(T.selection)
            } else if choices[2] == chosen
                || related.iter().any(|other| other.id == e.id)
                || tab.constraint_hover.contains(&ElementRef {
                    sketch: v.sketch.id,
                    element: e.id,
                })
            {
                Some(T.axis)
            } else if selected.contains(&e.id) {
                Some(T.selection)
            } else if picking.is_none() && under_pointer.contains(&e.id) {
                Some(T.axis)
            } else {
                None
            };
            // Projected geometry has its own colour; lost geometry is dashed (FR-023).
            let projected = e.link.map(|id| {
                let lost = geometry.projections.iter().any(|p| p.id == id && p.lost);
                Style {
                    stroke: if lost { T.lost } else { T.projected }.to_array(),
                    construction: lost,
                    ..e.style.clone()
                }
            });
            draw_item(
                &painter,
                &cam,
                &entity,
                projected.as_ref().unwrap_or(&e.style),
                highlight,
                opacity,
            );
        }
    }
    if let Some(t) = picking
        && let Some(view) = t.target.sketch_view(page)
    {
        let choices = [
            (t.first, T.selection),
            (t.second, T.selection),
            (pick, T.axis),
        ];
        for (choice, color) in choices {
            if let Some(Ref::Point(p)) = choice
                && let Some(point) = view.sketch.geometry.point(p)
            {
                painter.circle_stroke(cam.to_screen(point.pos), 7., Stroke::new(2., color));
            }
        }
    }
    if let (Some(tool), Some(shown)) = (project.as_deref(), &shown) {
        let candidate = candidate.map(|h| h.part);
        draw_candidates(&painter, &cam, page, tool, shown, candidate);
    }
    if let [r] = tab.selection[..]
        && let Some((sketch, e)) = page.element(r)
        && let Some(entity) = sketch.geometry.resolve(e)
        // A dimension with the same size replaces the automatic label (FR-017).
        && !marks
            .dimensions
            .iter()
            .any(|d| (d.constraint.derived || d.state == ConstraintState::Satisfied) && same_size(d.constraint, e))
        && !field.is_some_and(|(_, c)| c.id == Id(0) && same_size(c, e))
    {
        dimension_label(&painter, &cam, &entity, tab.project.unit);
    }
    // The open ends of a selected profile: a ring with a gap (spec 019, contract commands.md).
    let chosen: BTreeSet<ElementRef> = tab.selection.iter().copied().collect();
    let sketches = page.sketches().into_iter().filter(|v| v.visible);
    let marked = sketches.flat_map(|v| {
        let sketch = v.sketch;
        let profiles = sketch.geometry.elements.iter();
        profiles
            .filter(|e| e.visible && e.is_composed())
            .map(move |e| (sketch, e))
    });
    for (sketch, e) in marked {
        let r = ElementRef {
            sketch: sketch.id,
            element: e.id,
        };
        if !chosen.contains(&r) {
            continue;
        }
        for p in sketch.geometry.open_ends(e) {
            let at = cam.to_screen(p);
            let stroke = Stroke::new(2.0, T.contextual);
            let arc = (0..=20).map(|i| {
                let t = (30.0 + 300.0 * i as f32 / 20.0).to_radians();
                at + 9.0 * vec2(t.cos(), t.sin())
            });
            painter.add(Shape::line(arc.collect(), stroke));
        }
    }
    // Control points of the selection, only when no tool accepts canvas input (FR-004, FR-006).
    let warning = ribbon.warning.as_ref().map(|w| w.layout(&painter, clear));
    marks.warning_box = warning.as_ref().map(|(rect, _)| rect.expand(4.));
    let displayed = if let Some(a) = active.filter(|_| !tool_input) {
        if before == tab.selection {
            controls_before
        } else if index.is_some() {
            controls(&tab.selection)
        } else {
            page.sketch(a)
                .map(|s| control::collect_with_index(page, &tab.selection, a, &s.geometry.index()))
                .unwrap_or_default()
        }
    } else {
        Vec::new()
    };
    marks.unit = tab.project.unit;
    let mut constraint_hit = None;
    if !marks.is_empty() {
        let allowed = !menu_open
            && !ui.input(|i| i.pointer.any_down())
            && ui.ctx().dragged_id().is_none()
            && !hover_editable
            && !hover_locked;
        if allowed
            && hover.is_none()
            && let Some((id, crate::Place::List)) = tab.constraint_glow
        {
            marks.glow = Some(id);
        }
        let text =
            marks.paint_dimensions(&painter, &response, tab.project.unit, |p| cam.to_screen(p));
        let symbol = marks.paint(
            &painter,
            &response,
            displayed.iter().map(|s| cam.to_screen(s.cp.pos)),
        );
        if allowed
            && tool.is_none()
            && !tool_input
            && let Some((rect, sketch, g, c)) = text.or(symbol)
        {
            painter.extend(crate::theme::glow(rect.expand(2.), false));
            let related = g
                .elements_of_constraint(c)
                .iter()
                .map(|e| ElementRef {
                    sketch,
                    element: e.id,
                })
                .collect();
            constraint_hit = Some((c.id, related));
        }
    }
    let is_constraint = constraint.is_some();
    let is_dimension = dimension.is_some();
    let is_picking = picking.is_some();
    // The preview of a new dimension, or the new dimension below its field (FR-006).
    let preview = field
        .map(|(sketch, c)| (sketch, c.clone()))
        .filter(|(_, c)| c.id == Id(0))
        .or_else(|| {
            let t = dimension.filter(|_| !menu_open && pick.is_none())?;
            let g = &t.target.sketch_view(page)?.sketch.geometry;
            let c = t.dimension_preview(g, cam.model_point(hover?))?;
            Some((t.target.sketch_id, c))
        });
    let placing = preview.is_some();
    if let Some((sketch, c)) = preview
        && let Some(s) = page.sketch(sketch)
        && let Some(layout) = s.geometry.dimension_layout(&c)
    {
        let sign = dimension_marks::sign(&s.geometry, &c);
        let text = dimension_marks::text(sign, &c, layout.value, tab.project.unit);
        let screen = |p| cam.to_screen(p);
        dimension_marks::paint(&painter, screen, &layout, text, T.constraint, false);
    }
    control::draw(&painter, |p| cam.to_screen(p), &displayed, hot);
    // The hand cursor: open over an editable control point, closed during a press (FR-012, FR-013).
    let primary_down = ui.input(|i| i.pointer.primary_down());
    if tab.control_drag.is_some() && primary_down {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    } else if hover_editable || text_hit.is_some() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }

    // Use the tool position for the view bar coordinates.
    let cancel_draw = line.is_some()
        && !menu_open
        && (response.secondary_clicked()
            || (!ui.ctx().egui_wants_keyboard_input()
                && ui.input(|i| i.key_pressed(egui::Key::Escape))));
    let moving_view = response.dragged()
        || ui.input(|i| i.smooth_scroll_delta != egui::Vec2::ZERO || i.zoom_delta() != 1.0);
    let place_line = line.is_some()
        && !menu_open
        && !cancel_draw
        && !moving_view
        && response.clicked_by(PointerButton::Primary);
    let screen = if place_line {
        response.interact_pointer_pos()
    } else {
        response.hover_pos()
    };
    // An end point has priority over the grid (spec 019, FR-002).
    let raw_snap = line
        .as_deref()
        .filter(|_| !is_picking && view.snap_points)
        .zip(screen)
        .and_then(|(line, screen)| {
            let sketch = line.target.sketch_id;
            // Each tool specifies when a centre can be a snap point.
            let all = line.snaps_to_centres();
            let tolerance = f64::from(6.0 / cam.zoom);
            page.snap_end(cam.model_point(screen), tolerance, sketch, all)
                // The grid can put the marker on an end that is farther from the pointer.
                .or_else(|| {
                    page.snap_end(cursor_position(&cam, view, screen), SAME_MM, sketch, all)
                })
        });
    let snapped_pos = raw_snap.map(|(at, _)| at);
    let snap = raw_snap.filter(|(at, _)| line.as_deref().is_none_or(|l| l.keeps_snap(*at)));
    let spot = if is_picking {
        screen.map(|s| Spot::from(cam.model_point(s)))
    } else {
        snapped_pos
            .or_else(|| screen.map(|screen| cursor_position(&cam, view, screen)))
            .map(|at| Spot {
                at,
                end: snap.and_then(|(_, end)| end),
            })
    };
    view.cursor_mm = drag_pos.or(spot.map(|s| s.at));
    if !menu_open && let (Some(tool), Some(s)) = (line.as_deref_mut(), spot) {
        tool.steer(s.at);
    }
    if let Some((at, _)) = snap {
        painter.circle_stroke(cam.to_screen(at), 7.0, Stroke::new(2.0, T.accent));
    }
    if let (Some(tool), Some(s)) = (line.as_deref(), spot) {
        let stroke = Stroke::new(1.5, T.accent);
        match tool.kind {
            DrawKind::Arc(_) => {
                let preview_spot = Spot {
                    at: s.at,
                    end: s.end.filter(|_| connect_points),
                };
                match tool.arc_preview(preview_spot) {
                    Some(ArcPreview::Line { a, b, radius }) => {
                        let ends = [a, b].map(|p| cam.to_screen(p));
                        painter.line_segment(ends, stroke);
                        if let Some(r) = radius {
                            let anchor = ends[0].lerp(ends[1], 0.5) + vec2(0.0, -14.0);
                            let text = format!("R {}", length_text(tab.project.unit, r));
                            paint_arc_label(&painter, clear, ends[1], anchor, &[], text);
                        }
                    }
                    Some(ArcPreview::Arc(planned)) => {
                        let pts = outline(&cam, &planned.entity);
                        let path = painter.add(Shape::Noop);
                        if let Entity::Arc {
                            center,
                            radius,
                            start_deg,
                            sweep_deg,
                        } = planned.entity
                        {
                            let mid = (start_deg + sweep_deg / 2.0).to_radians();
                            let mid_pos = Point::new(
                                center.x + radius * mid.cos(),
                                center.y + radius * mid.sin(),
                            );
                            let outward = vec2(mid.cos() as f32, -mid.sin() as f32);
                            let anchor = cam.to_screen(mid_pos) + outward * 18.0;
                            let text = format!(
                                "R {} · {sweep_deg:.1}°",
                                length_text(tab.project.unit, radius)
                            );
                            paint_arc_label(
                                &painter,
                                clear,
                                cam.to_screen(s.at),
                                anchor,
                                &pts,
                                text,
                            );
                        }
                        painter.set(path, Shape::line(pts, stroke));
                    }
                    None => {}
                }
            }
            kind => {
                if let Some([a, b]) = tool.preview(s.at) {
                    let ends = [a, b].map(|p| cam.to_screen(p));
                    match kind {
                        DrawKind::Line => {
                            painter.line_segment(ends, stroke);
                        }
                        DrawKind::Rectangle => {
                            let rect = Rect::from_two_pos(ends[0], ends[1]);
                            painter.rect_stroke(rect, 0, stroke, StrokeKind::Middle);
                            // Keep both labels clear of the tool badge at the second corner.
                            let gap = icons::SIZE / 2.0 + 5.0;
                            let unit = tab.project.unit;
                            paint_dimension(
                                &painter,
                                rect.center_top() - vec2(0., gap),
                                Align2::CENTER_BOTTOM,
                                length_text(unit, (a.x - b.x).abs()),
                            );
                            let (at, align) = if rect.height() < 4.0 * gap {
                                (rect.right_bottom() + vec2(5.0, gap), Align2::LEFT_TOP)
                            } else {
                                (rect.right_center() + vec2(5.0, 0.0), Align2::LEFT_CENTER)
                            };
                            paint_dimension(
                                &painter,
                                at,
                                align,
                                length_text(unit, (a.y - b.y).abs()),
                            );
                        }
                        DrawKind::Polygon(circle) => {
                            let n = ribbon.prefs.polygon_sides as usize;
                            if let Ok(corners) = circle.corners(a, b, n) {
                                let radius = ends[0].distance(ends[1]);
                                let mut pts = circle_points(ends[0], radius);
                                if let Some(first) = pts.first().copied() {
                                    pts.push(first);
                                }
                                painter.extend(Shape::dashed_line(&pts, stroke, 6., 4.));
                                let outline: Vec<_> =
                                    corners.into_iter().map(|p| cam.to_screen(p)).collect();
                                let top =
                                    outline.iter().fold(ends[0].y - radius, |y, p| y.min(p.y));
                                let diameter = length_text(tab.project.unit, 2. * a.distance(b));
                                paint_arc_label(
                                    &painter,
                                    clear,
                                    ends[1],
                                    pos2(ends[0].x, top - 22.),
                                    &outline,
                                    format!("Ø {diameter} · {n} sides"),
                                );
                                painter.add(Shape::closed_line(outline, stroke));
                            }
                        }
                        DrawKind::Circle if a != b => {
                            let points = circle_points(ends[0], ends[0].distance(ends[1]));
                            painter.add(Shape::closed_line(points, stroke));
                            let (center, radius) = (a, a.distance(b));
                            let circle = Entity::Circle { center, radius };
                            dimension_label(&painter, &cam, &circle, tab.project.unit);
                        }
                        DrawKind::Circle
                        | DrawKind::Arc(_)
                        | DrawKind::Constrain(_)
                        | DrawKind::Dimension(_) => {}
                    }
                }
            }
        }
    }

    let hint = match (tool, project.as_deref(), line.as_deref()) {
        (_, _, Some(line)) => page
            .sketch(line.target.sketch_id)
            .and_then(|s| line.second_prompt(&s.geometry))
            .unwrap_or_else(|| line.prompt())
            .to_owned(),
        (_, Some(_), None) => {
            "Project: click geometry in the layer tree or on the canvas, then press Enter. Esc \
             cancels."
                .to_owned()
        }
        (Some(crate::INSERT), None, None) => {
            "Insert from Sketch: click Choose Page and Sketch, go to a page, then click a sketch. \
             Esc cancels."
                .to_owned()
        }
        (Some(crate::export::SVG), None, None) => {
            "Set the export options in the properties panel.".to_owned()
        }
        (None, None, None) => "Click an element to select it.".to_owned(),
        (Some(t), None, None) => format!("{t}: placeholder tool"),
    };
    painter.text(
        clear.left_top() + vec2(12.0, 10.0),
        Align2::LEFT_TOP,
        hint,
        FontId::proportional(12.0),
        T.text_dim,
    );
    if let Some(layout) = warning {
        // The card takes its own input, so that the press that closes it does not reach the canvas.
        ui.interact(
            layout.0,
            ui.scope_id().with("warning card"),
            Sense::click_and_drag(),
        );
        crate::constraint_marks::Warning::paint(&painter, layout);
    }
    let draw_point = spot.filter(|_| place_line && !is_picking);
    let dimension_click = is_dimension
        .then_some(())
        .filter(|()| place_line)
        .and(spot)
        .map(|s| (pick, s.at));
    let display = hover.map(|hover| CursorDisplay {
        painter: painter.with_clip_rect(rect),
        bounds: rect.intersect(painter.clip_rect()),
        hover,
        line: view.cursor_mm.map(|p| cam.to_screen(p)),
        locked: hover_locked,
        placing,
    });
    // shortcut: a drag back to the start can differ in the last bit for a polygon or an arc, compare with a tolerance when this shows as a false change.
    // A release commits the drag. The page keeps its last state: one project change, or no
    // change if the geometry is back at its start (FR-021).
    if let Some((sketch, id, _, _, true)) = text_hit
        && response.clicked()
        && let Some(g) = page.sketch(sketch).map(|s| &s.geometry)
        && let Some(c) = g.constraint(id)
        && let Some(row) = crate::polygon::profile(g, c).or_else(|| match c.refs.first()? {
            Ref::Element(id) => Some(*id),
            _ => None,
        })
    {
        tab.dimension = None;
        tab.selected_nodes.clear();
        tab.selected_page = None;
        tab.anchor = None;
        tab.selection = vec![ElementRef {
            sketch,
            element: row,
        }];
        crate::project_tool::parents(page, sketch, row)
            .open(&mut tab.closed_groups, &mut tab.expanded_sketches);
        tab.scroll_row = Some(row);
        tab.value_flash = Some((page.id, row, ui.input(|i| i.time), true));
        ui.ctx().request_repaint();
    } else if let Some((sketch, id)) = select_dimension {
        let visible = marks
            .dimensions
            .iter()
            .filter(|d| !d.hidden)
            .map(|d| d.constraint.id)
            .collect();
        let fixing = tab
            .dimension
            .take()
            .filter(|d| d.sketch == sketch && d.id == id)
            .and_then(|d| d.fixing);
        tab.dimension = Some(crate::SelectedDimension {
            fixing,
            sketch,
            id,
            visible,
        });
        tab.selection.clear();
        tab.selected_nodes.clear();
        tab.selected_page = None;
        tab.anchor = None;
        ui.ctx().request_repaint();
    }
    let edit_dimension = match edit_dimension {
        Some(Ok(id)) => Some(id),
        Some(Err((sketch, id))) => {
            lock_dimension(ui, tab, sketch, id);
            None
        }
        None => None,
    };
    if !primary_down {
        if let Some(d) = tab.control_drag.take().filter(|d| d.started) {
            tab.step_name = Some(match d.grab {
                control::Grab::Point(..) => "Move Point",
                control::Grab::Dimension { .. } => "Move Dimension",
            });
        }
        tab.control_press = false;
    }
    (
        Out {
            constraint_hit,
            finish,
            clip,
            draw_point,
            constraint_part: pick.filter(|_| place_line && is_constraint),
            dimension_click,
            edit_dimension,
            delete_dimension,
            cancel_draw,
        },
        display,
    )
}

pub(crate) fn command_key(ui: &egui::Ui, key: egui::Key) -> String {
    let shortcut = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, key);
    crate::theme::shortcut_label(ui.ctx(), &shortcut)
}

/// The commands for the selected element kind (FR-014).
fn context_menu(ui: &mut egui::Ui, ribbon: &mut RibbonState, kind: &str, actions: &[&str]) {
    ui.label(egui::RichText::new(kind).small().color(T.text_dim));
    // The full selection gives the real actions (spec 019, contract commands.md).
    let real = |c: &&Command| (c.kind, c.status) == (Kind::Action, Status::Implemented);
    let placeholders = commands_for(ribbon.ws(), kind);
    let commands: Vec<_> = ribbon
        .ws()
        .commands()
        .map(|(_, _, c)| c)
        .filter(|c| real(c) && actions.contains(&c.label))
        .chain(
            placeholders
                .into_iter()
                .filter(|c| !real(c) && c.label != "Copy"),
        )
        .collect();
    for cmd in commands {
        let locked = ribbon.locked(cmd).filter(|_| real(&cmd));
        let row = ui
            .add_enabled(locked.is_none(), ribbon.command_row(ui, cmd))
            .on_disabled_hover_text(locked.unwrap_or_default());
        if row.on_hover_text(cmd.description).clicked() {
            ribbon.start_command(cmd.label);
            ui.close();
        }
    }
    ui.separator();
}

#[cfg(test)]
pub(crate) mod tests {
    use sketchanova_doc::Project;

    use crate::draw_tool::{DrawTarget, LINE};
    use egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn constraint_click_preserves_selection_and_both_cancel_inputs_work() {
        let mut f = CanvasTest::new(false);
        let sketch = f.tab.active_sketch().unwrap();
        let project = &mut f.tab.project;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let id = g
            .add_line(&mut project.ids, Point::new(-5., 0.), Point::new(5., 0.))
            .unwrap();
        let selected = ElementRef {
            sketch,
            element: id,
        };
        f.tab.selection.push(selected);
        f.tab.view.center = Pos2::ZERO;
        f.tab.view.zoom = 10.;
        f.tab.view.fitted = None;
        f.ribbon.start_command(crate::constrain_tool::RIGHT);
        f.line.kind = f.ribbon.draw_kind().unwrap();
        let p = pos2(300., 200.);
        f.press(p, PointerButton::Primary, false);
        let out = f.frame(vec![button(p, PointerButton::Primary, false)], false);
        assert_eq!(out.constraint_part, Some(Ref::Element(id)));
        assert_eq!(f.tab.selection, [selected]);
        f.line.choose(out.constraint_part.unwrap());
        f.press(p, PointerButton::Secondary, false);
        assert!(
            f.frame(vec![button(p, PointerButton::Secondary, false)], false)
                .cancel_draw
        );
        assert!(f.line.end_series());
        let esc = Event::Key {
            key: Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        assert!(f.frame(vec![esc], false).cancel_draw);
    }

    #[test]
    fn line_cancels_at_both_prompts_and_leaves_the_context_menu_closed() {
        let canvas = pos2(300.0, 200.0);
        for with_first in [false, true] {
            for escape in [false, true] {
                let mut fixture = CanvasTest::new(with_first);
                let events = if escape {
                    vec![Event::Key {
                        key: Key::Escape,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::NONE,
                    }]
                } else {
                    fixture.press(canvas, PointerButton::Secondary, false);
                    vec![button(canvas, PointerButton::Secondary, false)]
                };
                let out = fixture.frame(events, false);
                assert!(out.cancel_draw);
                assert!(out.draw_point.is_none());
                assert!(!egui::Popup::is_any_open(&fixture.ctx));
                assert!(!fixture.tab.changed());
            }
        }
    }

    #[test]
    fn card_and_dismissal_clicks_do_not_place_points_and_right_drag_pans() {
        let mut fixture = CanvasTest::new(true);
        let canvas = pos2(300.0, 200.0);
        let card = pos2(40.0, 40.0);
        for position in [card, canvas] {
            let blocked = position == canvas;
            for pointer in [PointerButton::Primary, PointerButton::Secondary] {
                fixture.press(position, pointer, blocked);
                let out = fixture.frame(vec![button(position, pointer, false)], blocked);
                assert!(out.draw_point.is_none());
                assert!(!out.cancel_draw);
            }
        }
        let center = fixture.tab.view.center;
        fixture.press(canvas, PointerButton::Secondary, false);
        let end = canvas + vec2(30.0, 20.0);
        let out = fixture.frame(vec![Event::PointerMoved(end)], false);
        assert_ne!(fixture.tab.view.center, center);
        assert!(out.draw_point.is_none());
        assert!(!out.cancel_draw);
        assert!(
            !fixture
                .frame(vec![button(end, PointerButton::Secondary, false)], false)
                .cancel_draw
        );

        fixture.press(canvas, PointerButton::Primary, false);
        let out = fixture.frame(vec![button(canvas, PointerButton::Primary, false)], false);
        assert_eq!(out.draw_point.map(|s| s.at), fixture.tab.view.cursor_mm);
        assert!(out.draw_point.is_some());
        assert_eq!(
            fixture.line.preview(Point::default()),
            Some([Point::new(-1.0, 3.0), Point::default()])
        );
    }

    pub(crate) fn cross_centres(output: &egui::FullOutput) -> impl Iterator<Item = Pos2> + use<'_> {
        output.shapes.iter().filter_map(|shape| match &shape.shape {
            egui::Shape::LineSegment { points, stroke }
                if *stroke == Stroke::new(1.0, T.accent)
                    && (points[1] - points[0] - vec2(12.0, 0.0)).length() < 0.001 =>
            {
                Some(points[0].lerp(points[1], 0.5))
            }
            _ => None,
        })
    }

    pub(crate) fn cross_count(output: &egui::FullOutput) -> usize {
        cross_centres(output).count()
    }

    #[test]
    fn idle_canvas_keeps_the_pointer_and_coordinates_with_either_snap_state() {
        let mut fixture = CanvasTest::new(false);
        fixture.ribbon.stop_tool();
        for snap in [false, true] {
            fixture.tab.view.snap_grid = snap;
            fixture.frame(vec![Event::PointerMoved(pos2(312.0, 210.0))], false);
            assert_eq!(fixture.cursor, egui::CursorIcon::Default);
            assert_eq!(fixture.crosses, 0);
            assert!(fixture.tab.view.cursor_mm.is_some());
        }
    }

    #[test]
    fn an_end_point_has_priority_over_the_grid() {
        let mut fixture = CanvasTest::new(true);
        let sketch = fixture.line.target.sketch_id;
        let Project { pages, ids, .. } = &mut fixture.tab.project;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let end = Point::new(41.3, 57.2);
        let line = geometry.add_line(ids, Point::new(20.0, 20.0), end).unwrap();
        let id = geometry.element(line).unwrap().shape.ends().unwrap()[1];
        fixture.tab.view.snap_grid = true;
        fixture.frame(Vec::new(), false);
        let near = fixture.screen(41.3, 57.2) + vec2(4.0, -3.0);
        for snap_points in [true, false] {
            fixture.tab.view.snap_points = snap_points;
            fixture.press(near, PointerButton::Primary, false);
            let out = fixture.frame(vec![button(near, PointerButton::Primary, false)], false);
            let spot = out.draw_point.unwrap();
            assert_eq!(spot.end, snap_points.then_some(id));
            assert_eq!(spot.at == end, snap_points);
            assert_eq!(fixture.tab.view.cursor_mm, Some(spot.at));
        }
    }

    /// The grid can move the cursor marker farther than the 6 points of the end point snap.
    #[test]
    fn a_grid_position_on_an_end_point_uses_the_end_point() {
        let mut fixture = CanvasTest::new(true);
        let sketch = fixture.line.target.sketch_id;
        let Project { pages, ids, .. } = &mut fixture.tab.project;
        let geometry = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let end = Point::new(40.0, 60.0);
        let line = geometry.add_line(ids, Point::new(20.0, 20.0), end).unwrap();
        let id = geometry.element(line).unwrap().shape.ends().unwrap()[1];
        fixture.tab.view.snap_grid = true;
        fixture.tab.view.grid_mm = 5.0;
        fixture.frame(Vec::new(), false);
        fixture.tab.view.zoom = 4.0;
        fixture.tab.view.center = pos2(40.0, 60.0);
        // 8 points from the end, and the grid interval is 20 points.
        let near = fixture.screen(40.0, 60.0) + vec2(8.0, 0.0);
        for snap_points in [true, false] {
            fixture.tab.view.snap_points = snap_points;
            fixture.press(near, PointerButton::Primary, false);
            let out = fixture.frame(vec![button(near, PointerButton::Primary, false)], false);
            let spot = out.draw_point.unwrap();
            assert_eq!(spot.at, end);
            assert_eq!(spot.end, snap_points.then_some(id));
        }
    }

    #[test]
    fn line_anchor_stays_at_the_preview_end_and_placement_point() {
        for snap in [false, true] {
            let mut fixture = CanvasTest::new(true);
            fixture.tab.view.snap_grid = snap;
            let pos = pos2(312.0, 210.0);
            fixture.press(pos, PointerButton::Primary, false);
            let point = fixture.tab.view.cursor_mm;
            let anchor = fixture.line_anchor;
            assert_eq!(
                fixture
                    .frame(vec![button(pos, PointerButton::Primary, false)], false)
                    .draw_point
                    .map(|s| s.at),
                point
            );
            assert_eq!(fixture.line_anchor, anchor);
            let first = Point::new(-1.0, 3.0);
            let mut fixed = None;
            for events in [
                vec![Event::PointerMoved(pos)],
                vec![Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(15.0, 10.0),
                    phase: egui::TouchPhase::Move,
                    source: egui::MouseWheelSource::Trackpad,
                    modifiers: Modifiers::NONE,
                }],
                vec![Event::Zoom(1.25)],
            ] {
                fixture.frame(events, false);
                let end = fixture.tab.view.cursor_mm.unwrap();
                assert_eq!(fixture.line.preview(end), Some([first, end]));
                let preview = fixture.preview.unwrap();
                let anchor = fixture.line_anchor.unwrap();
                assert_eq!(preview[1], anchor);
                if let Some(previous) = fixed {
                    assert_ne!(preview[0], previous);
                }
                fixed = Some(preview[0]);
            }
        }
    }

    #[test]
    fn icon_fits_at_canvas_edges_and_avoids_cards() {
        let bounds = Rect::from_min_max(pos2(0.0, 0.0), pos2(160.0, 120.0));
        let size = vec2(22.0, 20.0);
        let card = Rect::from_min_max(pos2(64.0, 35.0), pos2(110.0, 85.0));
        for centre in [
            bounds.left_top(),
            bounds.right_top(),
            bounds.left_bottom(),
            bounds.right_bottom(),
            pos2(60.0, 60.0),
        ] {
            let icon = icon_rect(bounds, centre, size, &[card]).unwrap();
            assert!(bounds.contains_rect(icon));
            assert!(!card.intersects(icon));
            assert!(!icon.contains(centre));
        }
        assert!(
            icon_rect(
                Rect::from_center_size(bounds.center(), vec2(4.0, 4.0)),
                bounds.center(),
                size,
                &[]
            )
            .is_none()
        );
    }

    #[test]
    fn icon_fits_beside_the_layers_corner() {
        let bounds = Rect::from_min_max(pos2(0.0, 89.0), pos2(2006.0, 1254.0));
        let cards = [
            Rect::from_min_max(pos2(126.0, 97.0), pos2(1998.0, 209.0)),
            Rect::from_min_max(pos2(8.0, 217.0), pos2(268.0, 610.0)),
        ];
        let size = vec2(22.0, 20.0);
        for x in [258.0, 260.0] {
            let centre = pos2(x, 214.0);
            let icon = icon_rect(bounds, centre, size, &cards).unwrap();
            assert!(bounds.contains_rect(icon));
            assert!(cards.iter().all(|card| !card.intersects(icon)));
            assert!(icon.left() > cards[1].right());
            assert!((icon.left() - centre.x) <= 12.0);
        }
        assert!(icon_rect(bounds, pos2(200.0, 214.0), size, &cards).is_none());
    }

    #[test]
    fn line_badge_uses_the_tree_texture_when_space_permits() {
        let ctx = Context::default();
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(160.0, 120.0));
        let cards = [
            Rect::from_min_max(bounds.min, pos2(160.0, 56.0)),
            Rect::from_min_max(pos2(0.0, 64.0), bounds.max),
        ];
        let command = crate::catalogue::CATALOGUE[0].find(LINE).unwrap();
        for density in [1.0, 2.0] {
            for (centre, cards) in [
                (bounds.right_top(), &[][..]),
                (pos2(80.0, 60.0), &cards[..]),
            ] {
                let mut input = RawInput {
                    screen_rect: Some(bounds),
                    ..RawInput::default()
                };
                input
                    .viewports
                    .get_mut(&egui::ViewportId::ROOT)
                    .unwrap()
                    .native_pixels_per_point = Some(density);
                let mut texture_id = None;
                let mut output = ctx.run_ui(input, |ui| {
                    let display = CursorDisplay {
                        painter: ui.painter().with_clip_rect(bounds),
                        bounds,
                        hover: centre,
                        line: Some(centre),
                        locked: false,
                        placing: false,
                    };
                    let mut ribbon = RibbonState::default();
                    ribbon.start_command(LINE);
                    display.paint(command, &ribbon, cards);
                    let texture = icons::Role::Line.texture(&ctx).unwrap();
                    assert_eq!(texture.size(), [(icons::SIZE * density) as usize; 2]);
                    texture_id = Some(texture.id());
                });
                output.textures_delta.clear();
                assert_eq!(cross_centres(&output).collect::<Vec<_>>(), [centre]);
                assert_eq!(output.platform_output.cursor_icon, egui::CursorIcon::None);
                let image = output.shapes.iter().find_map(|shape| match &shape.shape {
                    Shape::Mesh(mesh) if Some(mesh.texture_id) == texture_id => {
                        Some(mesh.calc_bounds())
                    }
                    _ => None,
                });
                if cards.is_empty() {
                    let image = image.unwrap();
                    assert!(bounds.contains_rect(image));
                    assert_eq!(image.size(), vec2(icons::SIZE, icons::SIZE));
                    assert!(image.distance_to_pos(centre) > CROSS_ARM);
                } else {
                    assert!(image.is_none());
                    assert!(
                        !output
                            .shapes
                            .iter()
                            .any(|shape| matches!(shape.shape, Shape::Rect(_)))
                    );
                }
            }
        }
    }

    #[test]
    fn project_anchor_matches_the_off_grid_pick() {
        let mut fixture = CanvasTest::new(false);
        fixture.tab = Tab::new(sketchanova_doc::Project::sample("Test"));
        fixture.tab.view.grid_mm = 20.0;
        fixture.tab.view.snap_grid = true;
        fixture.ribbon.start_command("Project");
        let page = &fixture.tab.project.pages[0];
        let holes = page
            .sketches()
            .into_iter()
            .find(|view| view.sketch.name == "Holes")
            .unwrap()
            .sketch
            .id;
        let project = ProjectTool::start(page, holes).unwrap();
        fixture.project = Some(project);
        fixture.frame(vec![], false);
        let cam = Camera {
            screen_center: pos2(300.0, 200.0),
            center: fixture.tab.view.center,
            zoom: fixture.tab.view.zoom,
        };
        let pos = cam.to_screen(Point::new(100.0, 45.5));
        fixture.press(pos, PointerButton::Primary, false);
        fixture.frame(vec![button(pos, PointerButton::Primary, false)], false);
        assert_eq!(fixture.hover, Some(pos));
        assert_ne!(fixture.line_anchor, Some(pos));
        let project = fixture.project.unwrap();
        assert_eq!(project.picked.len(), 1);
        let shown = project.shown(&fixture.tab.project.pages[0]);
        let at = Point::new(100.0, 45.5);
        assert_eq!(
            ProjectTool::candidate_at(&shown, at, 6.0 / f64::from(cam.zoom)).map(|h| h.part),
            project.picked.first().copied()
        );
    }

    /// A tab with one point, line, circle, arc and 6-side polygon on the active sketch.
    fn shapes_tab() -> (Tab, [sketchanova_doc::ElementRef; 5]) {
        use sketchanova_sketch::Shape as S;
        let mut project = sketchanova_doc::Project::new("Test");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let ids = &mut project.ids;
        let s = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        let mut pt =
            |s: &mut sketchanova_doc::Geometry, x, y| s.add_point(ids, Point::new(x, y)).unwrap();
        let [q, c, ac, st, en, pc] = [
            pt(s, 20.0, 150.0),
            pt(s, 80.0, 150.0),
            pt(s, 140.0, 150.0),
            pt(s, 150.0, 150.0),
            pt(s, 140.0, 160.0),
            pt(s, 220.0, 150.0),
        ];
        let line = s
            .add_line(ids, Point::new(20.0, 100.0), Point::new(60.0, 100.0))
            .unwrap();
        let mut add =
            |s: &mut sketchanova_doc::Geometry, shape| s.add_element(ids, "E", shape).unwrap();
        let elements = [
            add(s, S::Point { p: q }),
            line,
            add(
                s,
                S::Circle {
                    center: c,
                    radius: 10.0,
                },
            ),
            add(
                s,
                S::Arc {
                    center: ac,
                    start: st,
                    end: en,
                },
            ),
            add(
                s,
                S::Polygon {
                    center: pc,
                    radius: 10.0,
                    sides: 6,
                    rotation_deg: 0.0,
                },
            ),
        ];
        let refs = elements.map(|element| sketchanova_doc::ElementRef { sketch, element });
        (Tab::new(project), refs)
    }

    #[test]
    fn the_middle_of_a_circle_outline_is_on_the_radius() {
        let ctx = egui::Context::default();
        let cam = Camera {
            screen_center: pos2(400.0, 300.0),
            center: Pos2::ZERO,
            zoom: 8.0,
        };
        let style = Style {
            stroke_mm: 0.5,
            ..Style::default()
        };
        for radius in [1.0, 30.0] {
            let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                let circle = Entity::Circle {
                    center: Point::default(),
                    radius,
                };
                draw_item(ui.painter(), &cam, &circle, &style, None, 1.0);
            });
            output.textures_delta.clear();
            let path = output.shapes.iter().find_map(|s| match &s.shape {
                Shape::Path(path) if path.closed => Some(path),
                _ => None,
            });
            let path = path.unwrap();
            assert_eq!(path.stroke.kind, StrokeKind::Middle);
            let r = radius as f32 * cam.zoom;
            let count = path.points.len();
            for (i, &p) in path.points.iter().enumerate() {
                let next = path.points[(i + 1) % count];
                let middle = p.lerp(next, 0.5).distance(cam.screen_center);
                assert!((p.distance(cam.screen_center) - r).abs() < 0.01);
                assert!((r - middle).abs() < 0.06, "{middle}");
            }
        }
    }

    #[test]
    fn an_extreme_circle_gives_only_finite_vertices() {
        for radius in [1e-12, 1e-6, 1e5, 1e30, 1e38, f64::MAX] {
            for construction in [false, true] {
                let ctx = egui::Context::default();
                let cam = Camera {
                    screen_center: pos2(400.0, 300.0),
                    center: Pos2::ZERO,
                    zoom: 4.0,
                };
                let style = Style {
                    construction,
                    ..Style::default()
                };
                let circle = Entity::Circle {
                    center: Point::default(),
                    radius,
                };
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    draw_item(ui.painter(), &cam, &circle, &style, None, 1.0);
                });
                output.textures_delta.clear();
                for shape in ctx.tessellate(output.shapes, 1.0) {
                    if let egui::epaint::Primitive::Mesh(mesh) = shape.primitive {
                        assert!(mesh.vertices.iter().all(|v| v.pos.is_finite()), "{radius}");
                    }
                }
            }
        }
    }

    #[test]
    fn control_points_show_for_the_selection_and_hide_during_a_tool() {
        let (tab, refs) = shapes_tab();
        let mut fixture = CanvasTest::new(false);
        fixture.tab = tab;
        fixture.ribbon.stop_tool();
        for (r, count) in refs.iter().zip([1, 2, 2, 3, 7]) {
            fixture.tab.selection = vec![*r];
            fixture.frame(Vec::new(), false);
            assert_eq!(fixture.dots.len(), count, "{r:?}");
        }
        fixture.tab.selection.clear();
        fixture.frame(Vec::new(), false);
        assert!(fixture.dots.is_empty());
        // The Line tool accepts canvas input: no control points.
        fixture.tab.selection = vec![refs[1]];
        fixture.ribbon.start_command(LINE);
        fixture.frame(Vec::new(), false);
        assert!(fixture.dots.is_empty());
    }

    #[test]
    fn control_dot_size_stays_fixed_at_two_zooms() {
        let (tab, refs) = shapes_tab();
        let mut fixture = CanvasTest::new(false);
        fixture.tab = tab;
        fixture.ribbon.stop_tool();
        fixture.tab.selection = vec![refs[1]];
        for zoom in [1.0, 6.0] {
            fixture.tab.view.zoom = zoom;
            fixture.frame(Vec::new(), false);
            assert_eq!(fixture.dots, [4.0, 4.0], "zoom {zoom}");
        }
    }

    #[test]
    fn editable_control_point_shows_the_grab_cursor() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        fixture.frame(vec![Event::PointerMoved(vertex + vec2(2.0, 1.0))], false);
        assert_eq!(fixture.cursor, egui::CursorIcon::Grab);
        assert_eq!(fixture.hot_dots, 1);
        fixture.frame(vec![Event::PointerMoved(vertex + vec2(30.0, 30.0))], false);
        assert_eq!(fixture.cursor, egui::CursorIcon::Default);
        assert_eq!(fixture.hot_dots, 0);
    }

    #[test]
    fn open_menu_blocks_the_control_point_hover() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        fixture.frame(vec![Event::PointerMoved(vertex)], true);
        assert_eq!(fixture.cursor, egui::CursorIcon::Default);
        assert_eq!(fixture.hot_dots, 0);
        // The pointer is outside the window: no hover position.
        fixture.frame(vec![Event::PointerGone], false);
        assert_eq!(fixture.cursor, egui::CursorIcon::Default);
        assert_eq!(fixture.hot_dots, 0);
    }

    #[test]
    fn press_and_release_without_movement_changes_nothing() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let before = fixture.tab.project.clone();
        fixture.press(vertex, PointerButton::Primary, false);
        assert!(fixture.tab.control_drag.is_some());
        assert_eq!(fixture.cursor, egui::CursorIcon::Grabbing);
        assert_eq!(fixture.tab.project, before);
        assert!(!fixture.tab.changed());
        fixture.frame(vec![button(vertex, PointerButton::Primary, false)], false);
        assert!(fixture.tab.control_drag.is_none());
        assert_eq!(fixture.tab.project, before);
        assert!(!fixture.tab.changed());
    }

    #[test]
    fn press_on_a_control_point_keeps_the_selection() {
        for shift in [false, true] {
            // The circle centre is not on the outline: an unguarded click there clears.
            let (mut fixture, line_vertex) = CanvasTest::with_selected_line();
            let circle = fixture.tab.project.pages[0].sketches()[0]
                .sketch
                .geometry
                .elements[2]
                .id;
            fixture.tab.selection = vec![sketchanova_doc::ElementRef {
                sketch: fixture.tab.selection[0].sketch,
                element: circle,
            }];
            let vertex = line_vertex + vec2(60.0, -50.0) * fixture.tab.view.zoom;
            let modifiers = if shift {
                Modifiers::SHIFT
            } else {
                Modifiers::NONE
            };
            let event = |pos, pressed| Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            };
            let selection = fixture.tab.selection.clone();
            fixture.frame(
                vec![Event::PointerMoved(vertex), event(vertex, true)],
                false,
            );
            assert_eq!(fixture.tab.selection, selection);
            fixture.frame(vec![event(vertex, false)], false);
            assert_eq!(fixture.tab.selection, selection, "shift {shift}");
            // A click on empty canvas clears the selection as before.
            if shift {
                continue;
            }
            let away = vertex + vec2(60.0, 80.0);
            fixture.press(away, PointerButton::Primary, false);
            fixture.frame(vec![button(away, PointerButton::Primary, false)], false);
            assert!(fixture.tab.selection.is_empty());
        }
    }

    /// The canvas menu has Delete for a selection only (spec 021, FR-016).
    #[test]
    fn the_context_menu_asks_for_the_deletion_of_the_selection() {
        for on_line in [false, true] {
            let (mut fixture, vertex) = CanvasTest::with_selected_line();
            let [a, b] = fixture.line_points()[..] else {
                panic!("The line has two points")
            };
            let part = |a: f64, b: f64| a + (b - a) * 0.3;
            let pos = if on_line {
                fixture.screen(part(a.x, b.x), part(a.y, b.y))
            } else {
                vertex + vec2(120.0, 130.0)
            };
            fixture.press(pos, PointerButton::Secondary, false);
            fixture.frame(vec![button(pos, PointerButton::Secondary, false)], false);
            fixture.frame(Vec::new(), false);
            // The menu is longer than the test window: scroll to its last rows.
            let over = pos + vec2(20.0, 0.0);
            let wheel = Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: vec2(0.0, -2000.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Trackpad,
                modifiers: Modifiers::NONE,
            };
            fixture.frame(vec![Event::PointerMoved(over), wheel], true);
            for _ in 0..30 {
                fixture.frame(Vec::new(), true);
            }
            assert_eq!(fixture.tab.selection.is_empty(), !on_line);
            assert_eq!(fixture.delete.is_some(), on_line);
            let Some(row) = fixture.delete else {
                continue;
            };
            let before = fixture.tab.project.clone();
            fixture.press(row, PointerButton::Primary, true);
            let out = fixture.frame(vec![button(row, PointerButton::Primary, false)], true);
            assert_eq!(out.clip, Some(Clip::Delete));
            assert_eq!(fixture.tab.project, before);
        }
    }

    /// The shapes of `shapes_tab` in the inactive sketch "Back". The active sketch has a filled
    /// circle that covers the start of the line. Gives the line, the active sketch, its profile
    /// and the screen positions on the line inside and outside the fill.
    fn inactive_case() -> (CanvasTest, ElementRef, Id, ElementRef, [Pos2; 2]) {
        let (mut fixture, _) = CanvasTest::with_selected_line();
        let line = fixture.tab.selection[0];
        let project = &mut fixture.tab.project;
        let mut front = sketchanova_doc::Sketch::new(&mut project.ids, "Front");
        let front_id = front.id;
        let g = &mut front.geometry;
        let center = g
            .add_point(&mut project.ids, Point::new(20.0, 100.0))
            .unwrap();
        let circle = sketchanova_sketch::Shape::Circle {
            center,
            radius: 20.0,
        };
        let profile = g.add_element(&mut project.ids, "C", circle).unwrap();
        g.element_mut(profile).unwrap().fill = Some([9, 9, 9, 255]);
        let page = &mut project.pages[0];
        page.sketch_mut(line.sketch).unwrap().name = "Back".into();
        page.layers.push(sketchanova_doc::TreeNode::Sketch(front));
        fixture.tab.active_sketches.insert(page.id, front_id);
        fixture.tab.selection.clear();
        fixture.tab.saved = fixture.tab.project.clone();
        fixture.ctx.all_styles_mut(|style| {
            style.interaction.tooltip_delay = 0.0;
            style.interaction.show_tooltips_only_when_still = false;
        });
        let spots = [30.0, 50.0].map(|x| fixture.screen(x, 100.0));
        let profile = ElementRef {
            sketch: front_id,
            element: profile,
        };
        (fixture, line, front_id, profile, spots)
    }

    /// A click with `modifiers` held.
    fn click_with(fixture: &mut CanvasTest, pos: Pos2, modifiers: Modifiers) {
        fixture.frame(vec![Event::ModifiersChanged(modifiers)], false);
        for pressed in [true, false] {
            let click = Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers,
            };
            fixture.frame(vec![Event::PointerMoved(pos), click], false);
        }
        fixture.frame(vec![Event::ModifiersChanged(Modifiers::NONE)], false);
    }

    /// Spec 026, FR-001 to FR-003, FR-005 and FR-008.
    #[test]
    fn the_command_key_selects_an_element_of_an_inactive_sketch() {
        for spot in 0..2 {
            for modifiers in [
                Modifiers::NONE,
                Modifiers::SHIFT,
                Modifiers::COMMAND,
                Modifiers::COMMAND | Modifiers::SHIFT,
            ] {
                let (mut fixture, line, front, profile, spots) = inactive_case();
                fixture.tab.selection = vec![profile];
                fixture.tab.selected_nodes.insert(front);
                click_with(&mut fixture, spots[spot], modifiers);
                let tab = &fixture.tab;
                if modifiers.command {
                    assert_eq!(tab.active_sketch(), Some(line.sketch));
                    assert_eq!(tab.selection, [line]);
                    assert!(tab.selected_nodes.is_empty());
                } else {
                    assert_eq!(tab.active_sketch(), Some(front));
                    assert!(!tab.selection.contains(&line));
                }
                assert!(!tab.changed());
            }
        }
        // Without a key, the fill of the active sketch gets the click.
        let (mut fixture, _, _, profile, spots) = inactive_case();
        click_with(&mut fixture, spots[0], Modifiers::NONE);
        assert_eq!(fixture.tab.selection, [profile]);
        // The line of the active sketch wins at the same position.
        let edge = fixture.screen(40.0, 100.0);
        click_with(&mut fixture, edge, Modifiers::COMMAND);
        assert_eq!(fixture.tab.active_sketch(), Some(profile.sketch));
    }

    /// Spec 026, FR-004, FR-006 and FR-007.
    #[test]
    fn the_tooltip_shows_the_click_only_if_it_can_select() {
        use egui::os::OperatingSystem as Os;
        let tip = |fixture: &mut CanvasTest, pos| {
            for _ in 0..4 {
                fixture.frame(vec![Event::PointerMoved(pos)], false);
            }
            let tip = fixture.texts.iter().find(|t| t.starts_with("Back"));
            tip.cloned()
        };
        for (os, key) in [
            (Os::Mac, "Command"),
            (Os::Windows, "Control"),
            (Os::Nix, "Control"),
        ] {
            let (mut fixture, .., spots) = inactive_case();
            fixture.ctx.set_os(os);
            let text = format!("Back\n{key}+Click to select element and sketch");
            for pos in spots {
                assert_eq!(tip(&mut fixture, pos), Some(text.clone()));
            }
            fixture.ribbon.start_command(LINE);
            assert_eq!(tip(&mut fixture, spots[1]).as_deref(), Some("Back"));
        }
        for (case, name) in [
            ("locked sketch", Some("Back")),
            ("locked element", Some("Back")),
            ("hidden element", None),
        ] {
            let (mut fixture, line, front, _, spots) = inactive_case();
            let sketch = fixture.tab.project.pages[0]
                .sketch_mut(line.sketch)
                .unwrap();
            let element = sketch.geometry.element_mut(line.element).unwrap();
            match case {
                "locked element" => element.locked = true,
                "hidden element" => element.visible = false,
                _ => sketch.locked = true,
            }
            assert_eq!(tip(&mut fixture, spots[1]).as_deref(), name, "{case}");
            click_with(&mut fixture, spots[1], Modifiers::COMMAND);
            assert_eq!(fixture.tab.active_sketch(), Some(front), "{case}");
            assert!(fixture.tab.selection.is_empty(), "{case}");
        }
    }

    /// Spec 028, FR-005 and FR-007.
    #[test]
    fn a_click_opens_the_tree_to_its_element_and_a_click_beside_changes_nothing() {
        for locked in [false, true] {
            for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
                for nodes in [false, true] {
                    let (mut fixture, line, front, profile, spots) = inactive_case();
                    let page = &mut fixture.tab.project.pages[0];
                    page.sketch_mut(line.sketch).unwrap().locked = locked;
                    if nodes {
                        fixture.tab.selected_nodes.insert(front);
                    } else {
                        fixture.tab.selection = vec![profile];
                    }
                    let state = |tab: &Tab| (tab.selection.clone(), tab.selected_nodes.clone());
                    let before = state(&fixture.tab);
                    click_with(&mut fixture, spots[1], modifiers);
                    assert_eq!(state(&fixture.tab), before);
                    assert_eq!(fixture.tab.active_sketch(), Some(front));
                    assert!(fixture.tab.expanded_sketches.is_empty());
                    assert!(fixture.tab.lock_flash.is_none());
                    // An empty position clears the selection.
                    let empty = fixture.screen(50.0, 120.0);
                    click_with(&mut fixture, empty, Modifiers::NONE);
                    assert_eq!(state(&fixture.tab), Default::default());
                }
            }
        }
        let (mut fixture, line, _, _, spots) = inactive_case();
        let project = &mut fixture.tab.project;
        let children = std::mem::take(&mut project.pages[0].layers);
        let group = project.ids.fresh();
        let node = sketchanova_doc::TreeNode::Group(sketchanova_doc::Group {
            id: group,
            name: "Holder".into(),
            visible: true,
            locked: false,
            children,
        });
        project.pages[0].layers.push(node);
        fixture.tab.closed_groups.insert(group);
        click_with(&mut fixture, spots[1], Modifiers::COMMAND);
        assert_eq!(fixture.tab.selection, [line]);
        assert!(fixture.tab.closed_groups.is_empty());
        assert_eq!(fixture.tab.expanded_sketches, [line.sketch].into());
        assert_eq!(fixture.tab.scroll_row, Some(line.element));
        // The member of a profile opens also the profile.
        let (mut fixture, _, front, circle, _) = inactive_case();
        let Project { pages, ids, .. } = &mut fixture.tab.project;
        let g = &mut pages[0].sketch_mut(front).unwrap().geometry;
        let hole = g.add_circle(ids, Point::new(20.0, 100.0), 2.0).unwrap();
        let (ring, _) = g.create_profile(ids, &[circle.element, hole]).unwrap();
        let edge = fixture.screen(20.0, 120.0);
        click_with(&mut fixture, edge, Modifiers::NONE);
        assert_eq!(fixture.tab.selection, [circle]);
        assert_eq!(fixture.tab.expanded_sketches, [front, ring].into());
    }

    /// Spec 028, FR-012.
    #[test]
    fn the_canvas_gives_the_element_under_the_pointer_in_each_sketch() {
        for locked in [false, true] {
            let (mut fixture, line, front, profile, spots) = inactive_case();
            let page = &mut fixture.tab.project.pages[0];
            for id in [line.sketch, front] {
                page.sketch_mut(id).unwrap().locked = locked;
            }
            let edge = fixture.screen(20.0, 120.0);
            let fill = fixture.screen(20.0, 110.0);
            let empty = fixture.screen(50.0, 120.0);
            let mut at = |pos| {
                fixture.frame(vec![Event::PointerMoved(pos)], false);
                fixture.frame(Vec::new(), false);
                fixture.tab.hover_element
            };
            assert_eq!(at(spots[1]), Some(line));
            assert_eq!(at(edge), Some(profile));
            // A locked fill does not react, as before.
            assert_eq!(at(fill), (!locked).then_some(profile));
            assert_eq!(at(empty), None);
        }
    }

    /// Spec 028, FR-008, FR-009 and FR-011.
    #[test]
    fn a_blocked_click_flashes_the_lock_and_keeps_the_tree() {
        for spot in 0..2 {
            for element_lock in [false, true] {
                let (mut fixture, line, front, profile, spots) = inactive_case();
                let page = &mut fixture.tab.project.pages[0];
                let sketch = page.sketch_mut(line.sketch).unwrap();
                if element_lock {
                    sketch.geometry.element_mut(line.element).unwrap().locked = true;
                } else {
                    sketch.locked = true;
                }
                fixture.tab.saved = fixture.tab.project.clone();
                let selection = vec![profile];
                fixture.tab.selection = selection.clone();
                click_with(&mut fixture, spots[spot], Modifiers::COMMAND);
                let tab = &fixture.tab;
                // The closed sketch row shows also the lock of its element.
                assert_eq!(tab.lock_flash.as_ref().unwrap().0, [line.sketch]);
                assert_eq!(tab.scroll_row, Some(line.sketch));
                assert_eq!(tab.selection, selection);
                assert_eq!(tab.active_sketch(), Some(front));
                assert!(tab.expanded_sketches.is_empty());
                assert!(!tab.changed());
            }
        }
        // A locked profile of the active sketch.
        let (mut fixture, _, front, profile, _) = inactive_case();
        let sketch = fixture.tab.project.pages[0].sketch_mut(front).unwrap();
        sketch.geometry.element_mut(profile.element).unwrap().locked = true;
        fixture.tab.expanded_sketches.insert(front);
        let edge = fixture.screen(20.0, 120.0);
        click_with(&mut fixture, edge, Modifiers::COMMAND);
        let rows = &fixture.tab.lock_flash.as_ref().unwrap().0;
        assert_eq!(rows, &[profile.element]);
        assert!(fixture.tab.selection.is_empty());
    }

    /// Spec 026, FR-005: a control point keeps the press and shows no click.
    #[test]
    fn a_control_point_wins_against_an_inactive_sketch() {
        let (mut fixture, line, front, profile, _) = inactive_case();
        fixture.tab.selection = vec![profile];
        // The centre of the circle is on the end of the line.
        let centre = fixture.screen(20.0, 100.0);
        for _ in 0..4 {
            fixture.frame(vec![Event::PointerMoved(centre)], false);
        }
        assert!(!fixture.texts.iter().any(|t| t.contains("+Click")));
        click_with(&mut fixture, centre, Modifiers::COMMAND);
        assert_eq!(fixture.tab.active_sketch(), Some(front));
        assert_ne!(fixture.tab.selection, [line]);
    }

    /// Both keys keep the elements at an empty place and add an element (spec 021, FR-007). A
    /// click with no key clears the full selection, also the groups and sketches.
    #[test]
    fn both_keys_add_on_the_canvas_and_an_empty_click_clears_all() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let sketch = fixture.tab.selection[0].sketch;
        let line = fixture.tab.selection.clone();
        let away = vertex + vec2(120.0, 130.0);
        let [a, b] = fixture.line_points()[..] else {
            panic!("The line has two points")
        };
        let part = |a: f64, b: f64| a + (b - a) * 0.3;
        let middle = fixture.screen(part(a.x, b.x), part(a.y, b.y));
        for modifiers in [Modifiers::SHIFT, Modifiers::COMMAND] {
            fixture.tab.selection.clear();
            fixture.tab.selected_nodes.insert(sketch);
            for pos in [middle, away] {
                for pressed in [true, false] {
                    let click = Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers,
                    };
                    let keys = Event::ModifiersChanged(modifiers);
                    fixture.frame(vec![keys, Event::PointerMoved(pos), click], false);
                }
                assert_eq!(fixture.tab.selection, line, "{modifiers:?}");
                assert!(fixture.tab.selected_nodes.is_empty());
            }
            fixture.frame(vec![Event::ModifiersChanged(Modifiers::NONE)], false);
        }
        fixture.tab.selection.clear();
        fixture.tab.selected_nodes.insert(sketch);
        fixture.press(away, PointerButton::Primary, false);
        fixture.frame(vec![button(away, PointerButton::Primary, false)], false);
        assert!(fixture.tab.selected_nodes.is_empty());
    }

    fn near(a: Point, b: Point) -> bool {
        a.distance(b) < 1e-3
    }

    #[test]
    fn drag_moves_a_line_vertex_with_snap_on_and_off() {
        for snap in [true, false] {
            let (mut fixture, vertex) = CanvasTest::with_selected_line();
            fixture.tab.view.snap_grid = snap;
            fixture.press(vertex, PointerButton::Primary, false);
            let target = fixture.screen(12.0, 8.0);
            fixture.frame(vec![Event::PointerMoved(target)], false);
            let want = if snap {
                Point::new(10.0, 10.0)
            } else {
                Point::new(12.0, 8.0)
            };
            let points = fixture.line_points();
            assert!(near(points[0], want), "{points:?}");
            assert!(near(points[1], Point::new(60.0, 100.0)));
            // The view bar shows the drag position.
            assert!(near(fixture.tab.view.cursor_mm.unwrap(), want));
            assert_eq!(fixture.cursor, egui::CursorIcon::Grabbing);
        }
    }

    #[test]
    fn drag_below_the_threshold_changes_nothing() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let before = fixture.tab.project.clone();
        fixture.press(vertex, PointerButton::Primary, false);
        fixture.tab.view.snap_grid = false;
        fixture.frame(vec![Event::PointerMoved(vertex + vec2(2.0, 1.5))], false);
        assert_eq!(fixture.tab.project, before);
        assert!(!fixture.tab.control_drag.as_ref().unwrap().started);
        fixture.frame(vec![Event::PointerMoved(vertex + vec2(4.0, 0.0))], false);
        assert_ne!(fixture.tab.project, before);
    }

    #[test]
    fn drag_continues_outside_the_canvas() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        fixture.tab.view.snap_grid = false;
        fixture.press(vertex, PointerButton::Primary, false);
        let outside = pos2(700.0, 450.0);
        fixture.frame(vec![Event::PointerMoved(outside)], false);
        let cam = Camera {
            screen_center: pos2(300.0, 200.0),
            center: fixture.tab.view.center,
            zoom: fixture.tab.view.zoom,
        };
        assert!(near(fixture.line_points()[0], cam.model_point(outside)));
        assert_eq!(fixture.cursor, egui::CursorIcon::Grabbing);
        fixture.frame(vec![button(outside, PointerButton::Primary, false)], false);
        assert!(fixture.tab.control_drag.is_none());
        assert!(near(fixture.line_points()[0], cam.model_point(outside)));
    }

    #[test]
    fn drag_keeps_the_last_valid_state() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        fixture.press(vertex, PointerButton::Primary, false);
        let valid = fixture.screen(30.0, 90.0);
        fixture.frame(vec![Event::PointerMoved(valid)], false);
        assert!(near(fixture.line_points()[0], Point::new(30.0, 90.0)));
        // The opposite vertex: a line of zero length is invalid.
        let opposite = fixture.screen(60.0, 100.0);
        fixture.frame(vec![Event::PointerMoved(opposite)], false);
        assert!(near(fixture.line_points()[0], Point::new(30.0, 90.0)));
        assert!(near(fixture.line_points()[1], Point::new(60.0, 100.0)));
    }

    #[test]
    fn drag_updates_the_projection_in_the_same_frame() {
        use sketchanova_doc::{Sketch, TreeNode};
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let project = &mut fixture.tab.project;
        let source = project.pages[0].sketches()[0].sketch.id;
        let line = fixture.tab.selection[0].element;
        let other = Sketch::new(&mut project.ids, "B");
        let target = other.id;
        project.pages[0].layers.push(TreeNode::Sketch(other));
        project.pages[0]
            .project(&mut project.ids, target, source, Ref::Element(line))
            .unwrap();
        fixture.tab.saved = fixture.tab.project.clone();
        fixture.press(vertex, PointerButton::Primary, false);
        let to = fixture.screen(35.0, 70.0);
        fixture.frame(vec![Event::PointerMoved(to)], false);
        let page = &fixture.tab.project.pages[0];
        let geometry = &page.sketch(target).unwrap().geometry;
        let projected = geometry.elements.iter().find(|e| e.link.is_some()).unwrap();
        assert!(near(
            geometry.control_points(projected.id)[0].pos,
            Point::new(35.0, 70.0)
        ));
    }

    #[test]
    fn release_at_the_start_position_leaves_the_project_unchanged() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let before = fixture.tab.project.clone();
        fixture.press(vertex, PointerButton::Primary, false);
        let away = fixture.screen(35.0, 70.0);
        fixture.frame(vec![Event::PointerMoved(away)], false);
        assert_ne!(fixture.tab.project, before);
        fixture.frame(vec![Event::PointerMoved(vertex)], false);
        fixture.frame(vec![button(vertex, PointerButton::Primary, false)], false);
        assert!(fixture.tab.control_drag.is_none());
        assert_eq!(fixture.tab.project, before);
        assert!(!fixture.tab.changed());
    }

    #[test]
    fn release_commits_one_change() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        fixture.press(vertex, PointerButton::Primary, false);
        let to = fixture.screen(35.0, 70.0);
        fixture.frame(vec![Event::PointerMoved(to)], false);
        fixture.frame(vec![button(to, PointerButton::Primary, false)], false);
        assert!(fixture.tab.control_drag.is_none());
        assert!(fixture.tab.changed());
        let committed = fixture.tab.project.clone();
        assert!(near(fixture.line_points()[0], Point::new(35.0, 70.0)));
        // Later frames change nothing.
        fixture.frame(vec![Event::PointerMoved(vertex)], false);
        assert_eq!(fixture.tab.project, committed);
    }

    const NON_EDITABLE: [&str; 4] = [
        "locked element",
        "locked sketch",
        "locked group",
        "projected line",
    ];

    /// A fixture with the selected line of `shapes_tab` made non-editable in one of the 4 cases of
    /// FR-024, and the screen position of its first vertex.
    fn non_editable_case(case: &str) -> (CanvasTest, Pos2) {
        use sketchanova_doc::{Group, Sketch, TreeNode};
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let r = fixture.tab.selection[0];
        let project = &mut fixture.tab.project;
        let page = &mut project.pages[0];
        match case {
            "locked element" => {
                let sketch = page.sketch_mut(r.sketch).unwrap();
                sketch.geometry.element_mut(r.element).unwrap().locked = true;
            }
            "locked sketch" => page.sketch_mut(r.sketch).unwrap().locked = true,
            "locked group" => {
                let children = std::mem::take(&mut page.layers);
                page.layers = vec![TreeNode::Group(Group {
                    id: project.ids.fresh(),
                    name: "Group".into(),
                    visible: true,
                    locked: true,
                    children,
                })];
            }
            _ => {
                let other = Sketch::new(&mut project.ids, "B");
                let target = other.id;
                page.layers.push(TreeNode::Sketch(other));
                page.project(&mut project.ids, target, r.sketch, Ref::Element(r.element))
                    .unwrap();
                let projected = page.sketch(target).unwrap().geometry.elements[0].id;
                let id = page.id;
                fixture.tab.active_sketches.insert(id, target);
                fixture.tab.selection = vec![sketchanova_doc::ElementRef {
                    sketch: target,
                    element: projected,
                }];
            }
        }
        fixture.tab.saved = fixture.tab.project.clone();
        (fixture, vertex)
    }

    #[test]
    fn non_editable_control_points_refuse_the_drag() {
        for case in NON_EDITABLE {
            let (mut fixture, vertex) = non_editable_case(case);
            let before = fixture.tab.project.clone();
            fixture.frame(vec![Event::PointerMoved(vertex)], false);
            assert_eq!(fixture.cursor, egui::CursorIcon::Default, "{case}");
            assert_eq!(fixture.hot_dots, 0, "{case}");
            fixture.press(vertex, PointerButton::Primary, false);
            assert!(fixture.tab.control_drag.is_none(), "{case}");
            assert_eq!(fixture.cursor, egui::CursorIcon::Default, "{case}");
            fixture.frame(vec![Event::PointerMoved(vertex + vec2(40.0, 30.0))], false);
            fixture.frame(vec![button(vertex, PointerButton::Primary, false)], false);
            assert_eq!(fixture.tab.project, before, "{case}");
            assert!(!fixture.tab.changed(), "{case}");
        }
    }

    /// The rectangle of the card of the fixture.
    const CARD: Rect = Rect {
        min: pos2(20.0, 20.0),
        max: pos2(110.0, 100.0),
    };

    #[test]
    fn lock_symbol_shows_beside_the_pointer_over_non_editable_control_points() {
        let canvas = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0));
        for case in NON_EDITABLE {
            let (mut fixture, vertex) = non_editable_case(case);
            fixture.frame(vec![Event::PointerMoved(vertex)], false);
            assert_eq!(fixture.cursor, egui::CursorIcon::Default, "{case}");
            assert_eq!(fixture.badges.len(), 1, "{case}");
            // The badge stays clear of the pointer, inside the canvas and clear of the card.
            assert!(canvas.contains_rect(fixture.badges[0]), "{case}");
            assert!(!fixture.badges[0].intersects(CARD), "{case}");
            // The symbol goes away with the pointer.
            fixture.frame(vec![Event::PointerMoved(vertex + vec2(60.0, 60.0))], false);
            assert!(fixture.badges.is_empty(), "{case}");

            // At the right edge of the canvas and beside the card.
            for at in [pos2(596.0, 200.0), pos2(122.0, 60.0)] {
                let z = fixture.tab.view.zoom;
                let (x, y) = (20.0, 100.0);
                fixture.tab.view.center = pos2(x - (at.x - 300.0) / z, y - (200.0 - at.y) / z);
                fixture.frame(vec![Event::PointerMoved(at)], false);
                assert_eq!(fixture.badges.len(), 1, "{case} at {at:?}");
                assert!(canvas.contains_rect(fixture.badges[0]), "{case} at {at:?}");
                assert!(!fixture.badges[0].intersects(CARD), "{case} at {at:?}");
            }
        }
        // No symbol over an editable control point or over empty canvas.
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        for at in [vertex, vertex + vec2(60.0, 60.0)] {
            fixture.frame(vec![Event::PointerMoved(at)], false);
            assert!(fixture.badges.is_empty(), "{at:?}");
        }
    }

    #[test]
    fn construction_line_on_an_unlocked_sketch_drags() {
        let (mut fixture, vertex) = CanvasTest::with_selected_line();
        let r = fixture.tab.selection[0];
        let sketch = fixture.tab.project.pages[0].sketch_mut(r.sketch).unwrap();
        sketch
            .geometry
            .element_mut(r.element)
            .unwrap()
            .style
            .construction = true;
        fixture.tab.saved = fixture.tab.project.clone();
        fixture.frame(vec![Event::PointerMoved(vertex)], false);
        assert_eq!(fixture.cursor, egui::CursorIcon::Grab);
        assert!(fixture.badges.is_empty());
        fixture.press(vertex, PointerButton::Primary, false);
        let to = fixture.screen(35.0, 70.0);
        fixture.frame(vec![Event::PointerMoved(to)], false);
        assert!(near(fixture.line_points()[0], Point::new(35.0, 70.0)));
    }

    #[test]
    fn release_after_a_cancelled_press_does_not_select() {
        let (mut fixture, line_vertex) = CanvasTest::with_selected_line();
        // The circle centre is not on the outline: an unguarded click there clears.
        let circle = fixture.tab.project.pages[0].sketches()[0]
            .sketch
            .geometry
            .elements[2]
            .id;
        let sketch = fixture.tab.selection[0].sketch;
        let selection = vec![sketchanova_doc::ElementRef {
            sketch,
            element: circle,
        }];
        fixture.tab.selection = selection.clone();
        let centre = line_vertex + vec2(60.0, -50.0) * fixture.tab.view.zoom;
        fixture.press(centre, PointerButton::Primary, false);
        assert!(fixture.tab.control_drag.is_some());
        // Esc cancels the press. The button is still down.
        fixture.tab.cancel_control_drag();
        fixture.frame(vec![button(centre, PointerButton::Primary, false)], false);
        assert_eq!(fixture.tab.selection, selection);
        // The next click on empty canvas selects as before.
        let away = centre + vec2(120.0, 120.0);
        fixture.press(away, PointerButton::Primary, false);
        fixture.frame(vec![button(away, PointerButton::Primary, false)], false);
        assert!(fixture.tab.selection.is_empty());
    }

    #[test]
    fn only_the_selection_supplies_rectangle_symbols() {
        let mut f = CanvasTest::new(false);
        f.ribbon.tool = None;
        f.tab.view.center = pos2(50., 50.);
        f.tab.view.fit_pending = false;
        f.tab.view.zoom = 4.;
        let first = f.tab.active_sketch().unwrap();
        let project = &mut f.tab.project;
        let page = &mut project.pages[0];
        let mut other = sketchanova_doc::Sketch::new(&mut project.ids, "Other");
        let second = other.id;
        other.locked = true;
        other
            .geometry
            .add_rectangle(&mut project.ids, Point::new(60., 40.), Point::new(90., 60.))
            .unwrap();
        page.layers.push(sketchanova_doc::TreeNode::Sketch(other));
        let group = page
            .group_sketches(&[first, second], &mut project.ids)
            .unwrap();
        let g = &mut page.sketch_mut(first).unwrap().geometry;
        let profile = g
            .add_rectangle(&mut project.ids, Point::new(10., 40.), Point::new(40., 60.))
            .unwrap();
        let side = g.element(profile).unwrap().members()[0];
        let before = project.clone();
        let check = |f: &mut CanvasTest, n| {
            f.frame(vec![], false);
            assert_eq!(f.symbols, n);
        };
        f.tab.selected_nodes.insert(second);
        check(&mut f, 4);
        f.tab.selected_nodes.insert(group);
        f.tab.closed_groups.insert(group);
        check(&mut f, 8);
        assert!(f.dots.is_empty());
        f.tab.project.pages[0].sketch_mut(second).unwrap().visible = false;
        check(&mut f, 4);
        f.tab.project.pages[0].sketch_mut(second).unwrap().visible = true;
        f.tab.selection = vec![ElementRef {
            sketch: first,
            element: profile,
        }];
        check(&mut f, 4);
        f.tab.selected_nodes.clear();
        f.tab.selection[0].element = side;
        check(&mut f, 1);
        let at = f.screen(75., 40.);
        f.frame(vec![Event::PointerMoved(at)], false);
        assert_eq!(f.symbols, 1);
        f.tab.selection.clear();
        check(&mut f, 0);
        f.frame(vec![Event::PointerMoved(f.screen(25., 40.))], false);
        assert_eq!(f.symbols, 0);
        assert_eq!(f.tab.project, before);
    }

    struct CanvasTest {
        symbols: usize,
        ctx: Context,
        tab: Tab,
        ribbon: RibbonState,
        line: DrawTool,
        cursor: egui::CursorIcon,
        rings: usize,
        crosses: usize,
        line_anchor: Option<Pos2>,
        hover: Option<Pos2>,
        preview: Option<[Pos2; 2]>,
        project: Option<ProjectTool>,
        /// The radii of the control point dots of the last frame (editable look).
        dots: Vec<f32>,
        /// The number of hover look dots of the last frame.
        hot_dots: usize,
        /// The lock badge rectangles of the last frame.
        badges: Vec<Rect>,
        /// The Delete row of the context menu in the last frame.
        delete: Option<Pos2>,
        /// The texts of the last frame.
        texts: Vec<String>,
    }

    impl CanvasTest {
        fn new(with_first: bool) -> Self {
            let tab = Tab::new(sketchanova_doc::Project::new("Test"));
            let mut line = DrawTool::new(DrawKind::Line, DrawTarget::active(0, &tab).unwrap());
            if with_first {
                line.place(Point::new(-1.0, 3.0));
            }
            let mut ribbon = RibbonState::default();
            ribbon.start_command(LINE);
            let mut fixture = Self {
                symbols: 0,
                ctx: Context::default(),
                tab,
                ribbon,
                line,
                cursor: egui::CursorIcon::Default,
                rings: 0,
                crosses: 0,
                line_anchor: None,
                hover: None,
                preview: None,
                project: None,
                dots: Vec::new(),
                hot_dots: 0,
                badges: Vec::new(),
                delete: None,
                texts: Vec::new(),
            };
            fixture.frame(Vec::new(), false);
            fixture.frame(Vec::new(), false);
            fixture
        }

        fn press(&mut self, pos: Pos2, pointer: PointerButton, menu_open: bool) {
            self.frame(
                vec![Event::PointerMoved(pos), button(pos, pointer, true)],
                menu_open,
            );
        }

        fn frame(&mut self, events: Vec<Event>, menu_open: bool) -> Out {
            let rect = Rect::from_min_size(Pos2::ZERO, vec2(600.0, 400.0));
            let mut out = Out::default();
            let input = RawInput {
                screen_rect: Some(rect),
                events,
                ..RawInput::default()
            };
            let mut line =
                (self.ribbon.tool == Some(self.line.kind.label())).then_some(&mut self.line);
            let mut output = self.ctx.run_ui(input, |ui| {
                egui::CentralPanel::no_frame().show(ui, |ui| {
                    let (actions, display) = show(
                        ui,
                        &mut self.tab,
                        &mut self.ribbon,
                        rect,
                        menu_open,
                        self.project.as_mut(),
                        line.as_deref_mut(),
                        true,
                        None,
                    );
                    out = actions;
                    self.line_anchor = display.as_ref().and_then(|d| d.line);
                    // The application paints the lock badge with the card rectangles.
                    if let Some(d) = display.as_ref().filter(|d| d.locked) {
                        d.paint_lock(&[CARD]);
                    }
                    self.hover = display.map(|d| d.hover);
                });
                egui::Area::new(egui::Id::unique("line_canvas_test_card"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(pos2(20.0, 20.0))
                    .show(ui.ctx(), |ui| {
                        ui.allocate_exact_size(vec2(90.0, 80.0), Sense::click());
                    });
            });
            self.cursor = output.platform_output.cursor_icon;
            self.symbols = output
                .shapes
                .iter()
                .filter(|s| {
                    let egui::Shape::Rect(r) = &s.shape else {
                        return false;
                    };
                    r.rect.size() == egui::vec2(20., 20.) && r.fill == T.panel
                })
                .count();
            self.rings = output
                .shapes
                .iter()
                .filter(|s| {
                    matches!(&s.shape, Shape::Circle(c)
                    if c.stroke == Stroke::new(2.0, T.accent) && (c.radius - 7.0).abs() < 0.01)
                })
                .count();
            self.crosses = cross_count(&output);
            self.preview = output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::LineSegment { points, stroke } if *stroke == Stroke::new(1.5, T.accent) => {
                    Some(*points)
                }
                _ => None,
            });
            self.delete = output.shapes.iter().find_map(|shape| match &shape.shape {
                Shape::Text(t) if t.galley.text() == "Delete" => {
                    Some(t.pos + t.galley.size() / 2.0)
                }
                _ => None,
            });
            self.texts = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            self.dots = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    Shape::Circle(c) if c.fill == T.sheet && c.stroke.color == T.chrome => {
                        Some(c.radius)
                    }
                    _ => None,
                })
                .collect();
            self.hot_dots = output
                .shapes
                .iter()
                .filter(|shape| {
                    matches!(&shape.shape, Shape::Circle(c) if c.fill == T.accent && c.radius == 5.0)
                })
                .count();
            self.badges = output
                .shapes
                .iter()
                .filter_map(|shape| match &shape.shape {
                    Shape::Rect(r) if r.fill == T.panel => Some(r.rect),
                    _ => None,
                })
                .collect();
            output.textures_delta.clear();
            out
        }

        /// The screen position of a model point.
        fn screen(&self, x: f64, y: f64) -> Pos2 {
            Camera {
                screen_center: pos2(300.0, 200.0),
                center: self.tab.view.center,
                zoom: self.tab.view.zoom,
            }
            .to_screen(Point::new(x, y))
        }

        /// The model positions of the line of `shapes_tab`.
        fn line_points(&self) -> Vec<Point> {
            let page = &self.tab.project.pages[0];
            let sketch = page.sketches()[0].sketch;
            sketch
                .geometry
                .control_points(self.tab.selection[0].element)
                .iter()
                .map(|c| c.pos)
                .collect()
        }

        /// A fixture with the line of `shapes_tab` selected, no tool, and the screen position
        /// of its first vertex.
        fn with_selected_line() -> (Self, Pos2) {
            let (tab, refs) = shapes_tab();
            let mut fixture = Self::new(false);
            fixture.tab = tab;
            fixture.ribbon.stop_tool();
            fixture.tab.selection = vec![refs[1]];
            fixture.frame(Vec::new(), false);
            let cam = Camera {
                screen_center: pos2(300.0, 200.0),
                center: fixture.tab.view.center,
                zoom: fixture.tab.view.zoom,
            };
            let vertex = cam.to_screen(Point::new(20.0, 100.0));
            (fixture, vertex)
        }
    }

    fn button(pos: Pos2, button: PointerButton, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    use super::*;

    #[test]
    fn cursor_positions_match_both_snap_states_at_two_zooms() {
        for zoom in [2.0, 7.0] {
            let camera = Camera {
                screen_center: pos2(200.0, 150.0),
                center: pos2(-3.0, 5.0),
                zoom,
            };
            for snap_points in [false, true] {
                let mut view = View {
                    show_grid: false,
                    snap_points,
                    ..View::default()
                };
                for (raw, snapped) in [
                    (Point::new(-6.0, 4.0), Point::new(-5.0, 5.0)),
                    (Point::new(9.0, 11.0), Point::new(10.0, 10.0)),
                    (Point::new(-2.5, 2.5), Point::new(-5.0, 5.0)),
                ] {
                    let screen = camera.to_screen(raw);
                    view.snap_grid = true;
                    assert_eq!(cursor_position(&camera, &view, screen), snapped);
                    view.snap_grid = false;
                    assert_eq!(cursor_position(&camera, &view, screen), raw);
                }
            }
        }
    }

    #[test]
    fn inverse_camera_map_uses_both_axes_and_pan() {
        for zoom in [2.0, 4.0] {
            let cam = Camera {
                screen_center: pos2(200.0, 150.0),
                center: pos2(-3.0, 5.0),
                zoom,
            };
            let point = Point::new(-8.5, -2.0);
            let screen = pos2(200.0 - 5.5 * zoom, 150.0 + 7.0 * zoom);
            assert_eq!(cam.model_point(screen), point);
        }
    }

    #[test]
    fn resize_fits_again_only_after_no_pan_or_zoom() {
        let mut view = View {
            fitted: Some((vec2(800.0, 500.0), pos2(1.0, 2.0), 2.0)),
            center: pos2(1.0, 2.0),
            zoom: 2.0,
            ..View::default()
        };
        assert!(!refit_needed(&view, vec2(800.0, 500.0)));
        assert!(refit_needed(&view, vec2(600.0, 400.0)));
        view.zoom = 3.0;
        assert!(!refit_needed(&view, vec2(600.0, 400.0)));
        view.fitted = None;
        assert!(!refit_needed(&view, vec2(600.0, 400.0)));
    }

    #[test]
    fn arc_snaps_to_centres_only_for_its_centre_and_hides_off_circle_end_marks() {
        use crate::draw_tool::{ARC, ArcMode};
        let mut f = CanvasTest::new(false);
        let sketch = f.line.target.sketch_id;
        let (c1, on_id) = {
            let Project { pages, ids, .. } = &mut f.tab.project;
            let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
            g.add_projection(
                ids,
                sketch,
                sketchanova_sketch::Ref::Element(sketch),
                &[Point::new(30.0, 40.0)],
                Some(&sketchanova_sketch::Shape::Circle {
                    center: sketch,
                    radius: 3.0,
                }),
                "Projection",
            )
            .unwrap();
            let circle_a = g.add_circle(ids, Point::new(40.0, 40.0), 5.0).unwrap();
            let _circle_b = g.add_circle(ids, Point::new(60.0, 40.0), 5.0).unwrap();
            let l_on = g
                .add_line(ids, Point::new(40.0, 50.0), Point::new(40.0, 55.0))
                .unwrap();
            let _l_off = g
                .add_line(ids, Point::new(40.0, 65.0), Point::new(45.0, 65.0))
                .unwrap();
            (
                g.element(circle_a).unwrap().shape.points()[0],
                g.element(l_on).unwrap().shape.ends().unwrap()[0],
            )
        };
        f.tab.view.snap_grid = false;
        f.tab.view.snap_points = true;
        f.tab.view.fit_pending = false;
        f.tab.view.zoom = 4.0;
        f.tab.view.center = pos2(50.0, 50.0);
        f.ribbon.start_command(ARC);

        // Three Points never snaps to centres.
        f.line = DrawTool::new(DrawKind::Arc(ArcMode::ThreePoints), f.line.target);
        let near_c1 = f.screen(40.0, 40.0) + vec2(3.0, 0.0);
        f.press(near_c1, PointerButton::Primary, false);
        let out = f.frame(vec![button(near_c1, PointerButton::Primary, false)], false);
        assert_eq!(out.draw_point.unwrap().end, None);

        // From Centre snaps to centres only on the first click.
        f.line = DrawTool::new(DrawKind::Arc(ArcMode::FromCentre), f.line.target);
        let projected = f.screen(30.0, 40.0) + vec2(3.0, 0.0);
        f.press(projected, PointerButton::Primary, false);
        let out = f.frame(
            vec![button(projected, PointerButton::Primary, false)],
            false,
        );
        let snapped = out.draw_point.unwrap();
        assert_eq!(snapped.at, Point::new(30., 40.));
        assert!(
            f.tab.project.pages[0]
                .sketch(sketch)
                .unwrap()
                .geometry
                .point(snapped.end.unwrap())
                .unwrap()
                .link
                .is_some()
        );
        f.press(near_c1, PointerButton::Primary, false);
        let out = f.frame(vec![button(near_c1, PointerButton::Primary, false)], false);
        let first = out.draw_point.unwrap();
        assert_eq!(
            first,
            Spot {
                at: Point::new(40.0, 40.0),
                end: Some(c1)
            }
        );
        f.line.place_arc(first);

        let near_c2 = f.screen(60.0, 40.0) + vec2(3.0, 0.0);
        f.press(near_c2, PointerButton::Primary, false);
        let out = f.frame(vec![button(near_c2, PointerButton::Primary, false)], false);
        assert_eq!(out.draw_point.unwrap().end, None);
        f.line.place_arc(Point::new(50.0, 40.0));

        // Third click: off-circle end gives only the ray without a connection mark.
        let near_off = f.screen(40.0, 65.0) + vec2(2.0, 0.0);
        f.frame(vec![Event::PointerMoved(near_off)], false);
        assert_eq!(f.rings, 0);
        f.press(near_off, PointerButton::Primary, false);
        let out = f.frame(vec![button(near_off, PointerButton::Primary, false)], false);
        assert_eq!(
            out.draw_point.unwrap(),
            Spot {
                at: Point::new(40.0, 65.0),
                end: None
            }
        );

        let near_on = f.screen(40.0, 50.0) + vec2(2.0, 0.0);
        f.frame(vec![Event::PointerMoved(near_on)], false);
        assert_eq!(f.rings, 1);
        f.press(near_on, PointerButton::Primary, false);
        let out = f.frame(vec![button(near_on, PointerButton::Primary, false)], false);
        assert_eq!(
            out.draw_point.unwrap(),
            Spot {
                at: Point::new(40.0, 50.0),
                end: Some(on_id)
            }
        );
    }

    #[test]
    fn arc_preview_shows_radius_and_angle_and_clears_the_pointer_zone() {
        use crate::draw_tool::{ARC, ArcMode};
        let mut f = CanvasTest::new(false);
        f.tab.view.snap_grid = false;
        f.tab.view.fit_pending = false;
        f.tab.view.zoom = 5.0;
        f.tab.view.center = pos2(10.0, 10.0);
        f.ribbon.start_command(ARC);

        // Three Points: straight line after click 1, arc with radius and angle after click 2.
        f.line = DrawTool::new(DrawKind::Arc(ArcMode::ThreePoints), f.line.target);
        f.line.place_arc(Point::new(0.0, 0.0));
        f.frame(vec![Event::PointerMoved(f.screen(20.0, 0.0))], false);
        assert!(f.preview.is_some());
        assert!(!f.texts.iter().any(|t| t.starts_with("R ")));

        f.line.place_arc(Point::new(20.0, 0.0));
        f.frame(vec![Event::PointerMoved(f.screen(10.0, 10.0))], false);
        assert!(f.texts.iter().any(|t| t == "R 10.00 mm · 180.0°"));

        // From Centre: radius line and value after click 1, steered major arc after click 2.
        f.line = DrawTool::new(DrawKind::Arc(ArcMode::FromCentre), f.line.target);
        f.line.place_arc(Point::new(0.0, 0.0));
        f.frame(vec![Event::PointerMoved(f.screen(10.0, 0.0))], false);
        assert!(f.preview.is_some());
        assert!(f.texts.iter().any(|t| t == "R 10.00 mm"));

        f.line.place_arc(Point::new(10.0, 0.0));
        for (x, y) in [(0.0, 10.0), (-10.0, 0.0), (0.0, -10.0)] {
            f.frame(vec![Event::PointerMoved(f.screen(x, y))], false);
        }
        assert!(f.texts.iter().any(|t| t == "R 10.00 mm · 270.0°"));
        assert!(!f.tab.changed());
    }

    #[test]
    fn the_arc_label_clears_the_curve_and_the_badge() {
        let clear = Rect::from_min_size(Pos2::ZERO, vec2(320., 260.));
        let size = vec2(120., 20.);
        let pointer = pos2(160., 200.);
        let curve = [pos2(90., 100.), pos2(110., 80.), pos2(130., 70.)];
        let at = arc_label_position(clear, pointer, pos2(96., 74.), size, &curve);
        let label = Rect::from_center_size(at, size);
        assert!(clear.contains_rect(label));
        let near_top = arc_label_position(clear, pointer, clear.min, size, &curve);
        assert!(near_top.y - size.y / 2. >= 24.);
        assert!(!label.intersects(Rect::from_center_size(pointer, vec2(68., 64.))));
        assert!(curve.iter().all(|&p| !label.contains(p)));
    }
}
