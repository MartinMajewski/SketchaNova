//! The dimension commands (specification 039, FR-004 to FR-012) and the value field. The commands
//! use the target and the cancellation rules of the draw tools.
use crate::draw_tool::{DrawKind, DrawTarget, DrawTool};
use crate::theme::DARK as T;
use egui::{Context, Id as UiId, Key, PointerButton, Pos2};
use sketchanova_geom::{Point, Unit};
use sketchanova_sketch::{Constraint, ConstraintKind as K, Dimension, Geometry, Id, Ref, Shape};

pub const DIMENSION: &str = "Dimension";
pub const DISTANCE: &str = "Distance";
pub const RADIUS: &str = "Radius / Diameter";
pub const ANGLE: &str = "Angle";
/// The name of the Undo step for a new value.
pub const CHANGE_STEP: &str = "Change Dimension";

/// The ribbon command of a dimension tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DimensionCommand {
    Any,
    Distance,
    Radius,
    Angle,
}

impl DimensionCommand {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Any => DIMENSION,
            Self::Distance => DISTANCE,
            Self::Radius => RADIUS,
            Self::Angle => ANGLE,
        }
    }

    fn permits(self, kind: &K) -> bool {
        match self {
            Self::Any => true,
            Self::Distance => matches!(kind, K::Distance(_)),
            Self::Radius => matches!(kind, K::Radius(_)),
            Self::Angle => matches!(kind, K::Angle(_)),
        }
    }

    /// The dimension of `parts`, if the command permits its type. The value can be 0.
    fn dimension(self, g: &Geometry, parts: &[Ref]) -> Option<Dimension> {
        g.dimension_of(parts).filter(|d| self.permits(&d.kind))
    }

    /// True if `part` can be the first of the chosen parts.
    fn starts(self, g: &Geometry, part: Ref) -> bool {
        let shape = match part {
            Ref::Point(_) => return matches!(self, Self::Any | Self::Distance),
            Ref::Element(id) => match g.element(id) {
                Some(e) => &e.shape,
                None => return false,
            },
        };
        let line = matches!(shape, Shape::Line { .. });
        let round = matches!(shape, Shape::Circle { .. } | Shape::Arc { .. });
        match self {
            Self::Any | Self::Distance => line || round || matches!(shape, Shape::Point { .. }),
            Self::Radius => round,
            Self::Angle => line,
        }
    }
}

/// The reason why the app refuses a value (FR-005).
fn reason(g: &Geometry, c: &Constraint) -> &'static str {
    match c.kind {
        K::Angle(_) => "An angle must be more than 0 and less than 180 degrees.",
        K::Radius(_) | K::Polygon { .. } if crate::dimension_marks::sign(g, c) == "Ø " => {
            "A diameter must be more than 0 mm."
        }
        K::Radius(_) => "A radius must be more than 0 mm.",
        _ => "A distance must be more than 0 mm.",
    }
}

/// The value of a dimension in the unit of a value field.
pub(crate) fn field_number(g: &Geometry, c: &Constraint, unit: Unit) -> Option<f64> {
    let value = g.shown_value(c)?;
    Some(match c.kind {
        K::Angle(_) => value,
        _ => unit.from_mm(value),
    })
}

/// The stored value for a number in the unit of a value field, or the reason why the number is
/// not a value.
pub(crate) fn stored_number(
    g: &Geometry,
    c: &Constraint,
    mut shown: f64,
    unit: Unit,
) -> Result<f64, &'static str> {
    if !matches!(c.kind, K::Angle(_)) {
        shown = unit.to_mm(shown);
    }
    // The range applies to the shown angle and thus also to its supplement.
    let value = g.stored_value(c, shown);
    if matches!(c.kind, K::Polygon { .. }) {
        return if value > 0. {
            Ok(value)
        } else {
            Err(reason(g, c))
        };
    }
    if c.kind.with_value(value).has_effect() {
        Ok(value)
    } else {
        Err(reason(g, c))
    }
}

/// The stored value for the typed `text` of a value field. The text `start`, which the field
/// showed, keeps the exact value.
pub(crate) fn field_value(
    g: &Geometry,
    c: &Constraint,
    text: &str,
    start: &str,
    unit: Unit,
) -> Result<f64, &'static str> {
    if text == start {
        if matches!(c.kind, K::Polygon { .. }) {
            return g.shown_value(c).ok_or("The polygon does not exist.");
        }
        return c.kind.value().ok_or("The dimension does not exist.");
    }
    let shown = text.trim().replace(',', ".").parse::<f64>();
    let Some(shown) = shown.ok().filter(|v| v.is_finite()) else {
        return Err("Type a number.");
    };
    stored_number(g, c, shown, unit)
}

/// A dimension that is not in the sketch, for the preview and the value field.
pub(crate) fn probe(d: Dimension, place: Option<[f64; 2]>) -> Constraint {
    Constraint {
        derived: false,
        id: Id(0),
        kind: d.kind,
        refs: d.refs,
        place,
    }
}

impl DrawTool {
    pub fn dimension_command(&self) -> Option<DimensionCommand> {
        match self.kind {
            DrawKind::Dimension(c) => Some(c),
            _ => None,
        }
    }

    pub fn parts(&self) -> Vec<Ref> {
        self.first.into_iter().chain(self.second).collect()
    }

    /// The dimension that a click at a position adds.
    pub fn dimension(&self, g: &Geometry) -> Option<Dimension> {
        self.dimension_command()?.dimension(g, &self.parts())
    }

    pub(crate) fn check_dimension(&mut self, g: &Geometry) {
        let Some(d) = self.dimension(g) else {
            self.size_check = None;
            return;
        };
        if self
            .size_check
            .as_ref()
            .is_some_and(|(before, choice, _)| before == g && choice == &d)
        {
            return;
        }
        let derived = g.is_fixed(&d.kind, &d.refs).unwrap_or(false);
        self.size_check = Some((g.clone(), d, derived));
    }

    /// The preview at the pointer (FR-006).
    pub fn dimension_preview(&self, g: &Geometry, at: Point) -> Option<Constraint> {
        let (_, d, derived) = self.size_check.as_ref()?;
        let mut c = probe(d.clone(), None);
        c.derived = *derived;
        c.place = g.dimension_place(&c, at);
        Some(c)
    }

    /// The part that a click at `at` chooses. `None`: the click sets the position.
    pub fn dimension_pick(&self, g: &Geometry, at: Point, tolerance: f64) -> Option<Ref> {
        let command = self.dimension_command()?;
        if self.second.is_some() {
            return None;
        }
        // A click on the own point of the first element sets the position.
        let own = match self.first {
            Some(Ref::Element(id)) => g.element(id).map(|e| e.shape.points()),
            _ => None,
        }
        .unwrap_or_default();
        let fits = |part: Ref| match self.first {
            None => command.starts(g, part),
            Some(first) => first != part && command.dimension(g, &[first, part]).is_some(),
        };
        let (mut point, mut curve) = (None, None);
        let (mut dp, mut dc) = (tolerance, tolerance);
        for item in g.drawing().into_iter().filter(|item| item.visible) {
            let e = item.element;
            for id in e.shape.points() {
                // The distance comes first: the other tests search all elements.
                if let Some(p) = g.point(id)
                    && p.pos.distance(at) <= dp
                    && !own.contains(&id)
                    && fits(Ref::Point(id))
                {
                    point = Some(Ref::Point(id));
                    dp = p.pos.distance(at);
                }
            }
            if matches!(
                e.shape,
                Shape::Line { .. } | Shape::Circle { .. } | Shape::Arc { .. }
            ) && let Some(entity) = g.resolve(e)
                && entity.distance(at) <= dc
                && fits(Ref::Element(e.id))
            {
                curve = Some(Ref::Element(e.id));
                dc = entity.distance(at);
            }
        }
        point.or(curve)
    }

    /// Adds a part to the choice. A choice with the value 0 is refused with the reason.
    pub fn choose_dimension(&mut self, g: &Geometry, part: Ref) -> Result<(), &'static str> {
        let Some(command) = self.dimension_command() else {
            return Ok(());
        };
        let Some(first) = self.first else {
            self.first = Some(part);
            return Ok(());
        };
        if let Some(d) = command.dimension(g, &[first, part]) {
            if !d.kind.has_effect() {
                return Err(reason(g, &probe(d, None)));
            }
            self.second = Some(part);
        }
        Ok(())
    }

    pub fn dimension_prompt(&self) -> Option<&'static str> {
        use DimensionCommand as C;
        Some(match (self.dimension_command()?, self.first, self.second) {
            (C::Any, None, _) => "Click geometry. Press Escape to stop.",
            (C::Distance, None, _) => "Click a line or the first part. Press Escape to stop.",
            (C::Radius, None, _) => "Click a circle or an arc. Press Escape to stop.",
            (C::Angle, None, _) => "Click the first line. Press Escape to stop.",
            (C::Angle, Some(_), None) => {
                "Click the second line. Press Escape to remove the first line."
            }
            (C::Radius, Some(_), _) | (_, Some(_), Some(_)) => {
                "Click the position of the value. Press Escape to remove the choice."
            }
            (_, Some(Ref::Point(_)), None) => {
                "Click the second part. Press Escape to remove the choice."
            }
            (_, Some(Ref::Element(_)), None) => {
                "Click the second part or the position. Press Escape to remove the choice."
            }
        })
    }
}

/// The parts of the selection that the command starts with (FR-007): a complete choice, or one
/// element as the first choice.
pub(crate) fn selected_parts(
    command: DimensionCommand,
    tab: &crate::Tab,
    sketch: Id,
) -> Result<Vec<Ref>, &'static str> {
    let Some(g) = tab
        .project
        .pages
        .get(tab.page)
        .and_then(|p| p.sketch(sketch))
        .map(|s| &s.geometry)
    else {
        return Ok(Vec::new());
    };
    let drawing = g.drawing();
    let mut parts = Vec::new();
    for r in &tab.selection {
        // A hidden element would stop the tool.
        if r.sketch != sketch
            || !drawing
                .iter()
                .any(|i| i.visible && i.element.id == r.element)
        {
            return Ok(Vec::new());
        }
        parts.push(match g.element(r.element).map(|e| &e.shape) {
            Some(Shape::Point { p }) => Ref::Point(*p),
            _ => Ref::Element(r.element),
        });
    }
    match parts.as_slice() {
        &[part] if command.starts(g, part) => Ok(parts),
        [_, _] => match command.dimension(g, &parts) {
            Some(d) if !d.kind.has_effect() => Err(reason(g, &probe(d, None))),
            Some(_) => Ok(parts),
            None => Ok(Vec::new()),
        },
        _ => Ok(Vec::new()),
    }
}

/// What the value field changes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Edit {
    /// A new dimension with the present value of the geometry.
    New(Constraint),
    Change(Id),
}

/// The one text field for the value of a dimension.
pub(crate) struct Field {
    pub target: DrawTarget,
    /// The identity of the project tab.
    pub uid: u64,
    pub edit: Edit,
    text: String,
    /// The text at the start. An unchanged text keeps the exact value.
    start: String,
    pub error: Option<String>,
    /// The sketch at the start. A change of it closes the field.
    pub before: Geometry,
    /// The field selects all its text in its first frame.
    select: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FieldAction {
    None,
    Confirm,
    /// A click outside the field.
    Outside,
    Cancel,
}

fn field_id() -> UiId {
    UiId::unique("dimension_field")
}

fn value_id() -> UiId {
    UiId::unique("dimension_value")
}

/// Removes the focus of the field, so that the change becomes a step in the same frame.
pub(crate) fn release_focus(ctx: &Context) {
    ctx.memory_mut(|m| m.surrender_focus(value_id()));
}

impl Field {
    pub fn new(target: DrawTarget, uid: u64, g: &Geometry, edit: Edit, unit: Unit) -> Option<Self> {
        let c = match &edit {
            Edit::New(c) => c,
            Edit::Change(id) => g.constraint(*id)?,
        };
        if c.derived {
            return None;
        }
        let text = format!("{:.3}", field_number(g, c, unit)?);
        let text = text.trim_end_matches('0').trim_end_matches('.').to_owned();
        Some(Self {
            target,
            uid,
            edit,
            start: text.clone(),
            text,
            error: None,
            before: g.clone(),
            select: true,
        })
    }

    pub fn constraint<'a>(&'a self, g: &'a Geometry) -> Option<&'a Constraint> {
        match &self.edit {
            Edit::New(c) => Some(c),
            Edit::Change(id) => g.constraint(*id),
        }
    }

    /// The stored value for the text, or the reason why the text is not a value.
    pub fn value(&self, unit: Unit) -> Result<f64, &'static str> {
        let g = &self.before;
        let c = self.constraint(g).ok_or("The dimension does not exist.")?;
        field_value(g, c, &self.text, &self.start, unit)
    }

    /// Shows the card with the field at `at`.
    pub fn show(&mut self, ctx: &Context, at: Pos2, unit: Unit) -> FieldAction {
        let g = &self.before;
        let Some(c) = self.constraint(g) else {
            return FieldAction::Cancel;
        };
        let angle = matches!(c.kind, K::Angle(_));
        let sign = crate::dimension_marks::sign(g, c).trim();
        let suffix = if angle { "°" } else { unit.suffix() };
        let select = std::mem::take(&mut self.select);
        let (text, error) = (&mut self.text, &self.error);
        // The modal takes each click outside, so that the click does not reach the canvas.
        let response = egui::Modal::new(field_id())
            .backdrop_color(egui::Color32::TRANSPARENT)
            .frame(crate::cards::card_frame())
            .area(
                egui::Area::new(field_id())
                    .kind(egui::UiKind::Modal)
                    .order(egui::Order::Foreground)
                    .pivot(egui::Align2::CENTER_CENTER)
                    .fixed_pos(at),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if !sign.is_empty() {
                        ui.label(sign);
                    }
                    let mut output = egui::TextEdit::singleline(text)
                        .id(value_id())
                        .margin(crate::theme::TEXT_SPACE)
                        .desired_width(96.0)
                        .show(ui);
                    let field = output.response.response.clone();
                    crate::theme::decorate(ui, &field, false);
                    field.request_focus();
                    if select {
                        let all = egui::text::CCursorRange::select_all(&output.galley);
                        output.state.cursor.set_char_range(Some(all));
                        output.state.store(ui.ctx(), value_id());
                    }
                    ui.label(suffix);
                });
                if let Some(error) = error {
                    ui.colored_label(T.danger, error);
                }
            });
        let (enter, escape, right) = ctx.input(|i| {
            (
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Escape),
                i.pointer.button_clicked(PointerButton::Secondary),
            )
        });
        if escape || right {
            FieldAction::Cancel
        } else if enter {
            FieldAction::Confirm
        } else if response.backdrop_response.clicked() {
            FieldAction::Outside
        } else {
            FieldAction::None
        }
    }

    #[cfg(test)]
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl crate::SketchApp {
    pub(crate) fn dimension_sketch(&self, target: DrawTarget) -> Option<&Geometry> {
        let page = self.draw_page(target)?;
        Some(&page.sketch(target.sketch_id)?.geometry)
    }

    pub(crate) fn open_dimension_field(&mut self, target: DrawTarget, edit: Edit) {
        let Some(tab) = self.tabs.get(target.tab) else {
            return;
        };
        let (uid, unit) = (tab.uid, tab.project.unit);
        self.dimension_field = self
            .dimension_sketch(target)
            .and_then(|g| Field::new(target, uid, g, edit, unit));
    }

    /// A click of a dimension tool: it chooses `pick`, or it sets the position at `at`.
    pub(crate) fn dimension_click(&mut self, pick: Option<Ref>, at: Point) {
        let Some(target) = self.draw_tool.as_ref().map(|t| t.target) else {
            return;
        };
        let Some(g) = self.dimension_sketch(target).cloned() else {
            return;
        };
        let Some(tool) = self.draw_tool.as_mut() else {
            return;
        };
        if let Some(part) = pick {
            let chosen = tool.choose_dimension(&g, part);
            tool.check_dimension(&g);
            self.ribbon.notice = chosen.err().map(str::to_owned);
        } else {
            tool.check_dimension(&g);
            let Some(c) = tool.dimension_preview(&g, at) else {
                return;
            };
            if c.derived
                && let Some(value) = c.kind.value()
            {
                tool.end_series();
                self.apply_dimension(target, &Edit::New(c), value);
            } else {
                self.open_dimension_field(target, Edit::New(c));
            }
        }
    }

    /// The field, and its end: confirm, cancel, or a change below it (specification 039).
    pub(crate) fn show_dimension_field(&mut self, ctx: &Context, clear: egui::Rect) {
        let Some(mut field) = self.dimension_field.take() else {
            return;
        };
        ctx.request_repaint();
        let tab = self.tabs.get(field.target.tab);
        let stale = self.draw_target() != Some(field.target)
            || self.draw_access(field.target) != crate::draw_tool::Access::Editable
            || tab.is_none_or(|t| t.uid != field.uid)
            || self.dimension_sketch(field.target) != Some(&field.before);
        let Some(tab) = tab.filter(|_| !stale) else {
            self.end_dimension_choice(ctx);
            return;
        };
        let unit = tab.project.unit;
        let at = field
            .constraint(&field.before)
            .and_then(|c| field.before.dimension_layout(c))
            .map_or(clear.center(), |l| {
                crate::canvas::screen_pos(&tab.view, clear, l.text)
            });
        let action = field.show(ctx, at, unit);
        let outside = action == FieldAction::Outside;
        match action {
            FieldAction::None => self.dimension_field = Some(field),
            FieldAction::Cancel => self.end_dimension_choice(ctx),
            FieldAction::Confirm | FieldAction::Outside => match field.value(unit) {
                Ok(value) => {
                    self.apply_dimension(field.target, &field.edit, value);
                    self.end_dimension_choice(ctx);
                }
                Err(_) if outside => self.end_dimension_choice(ctx),
                Err(why) => {
                    field.error = Some(why.to_owned());
                    self.dimension_field = Some(field);
                }
            },
        }
    }

    fn end_dimension_choice(&mut self, ctx: &Context) {
        release_focus(ctx);
        if let Some(tool) = self.draw_tool.as_mut() {
            tool.end_series();
        }
    }

    fn apply_dimension(&mut self, target: DrawTarget, edit: &Edit, value: f64) {
        let tool = self.draw_tool.as_ref();
        let command = tool.and_then(DrawTool::dimension_command);
        let Some(tab) = self.tabs.get_mut(target.tab) else {
            return;
        };
        let sketchanova_doc::Project { pages, ids, .. } = &mut tab.project;
        let Some(page) = pages.get_mut(tab.page) else {
            return;
        };
        let result = match edit {
            Edit::New(c) => page
                .add_dimension(
                    ids,
                    target.sketch_id,
                    c.kind.with_value(value),
                    c.refs.clone(),
                    c.place,
                )
                .map(|_| ()),
            Edit::Change(id) => page.set_dimension(target.sketch_id, *id, value),
        };
        self.ribbon.notice = None;
        match result {
            Ok(()) => {
                // The tool stays active and shows the new dimension (FR-010).
                if let Edit::New(c) = edit
                    && let Some(sketch) = page.sketch(target.sketch_id)
                {
                    tab.selected_nodes.clear();
                    tab.selection = crate::constrain_tool::completed_selection(sketch, &c.refs);
                }
                tab.step_name = Some(match (edit, command) {
                    (Edit::New(_), Some(command)) => command.label(),
                    _ => CHANGE_STEP,
                });
            }
            Err(error) => {
                self.ribbon.warning = Some(crate::constraint_marks::Warning::new(target, error));
            }
        }
    }
}
