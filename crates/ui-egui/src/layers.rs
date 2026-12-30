//! Left panel: the layer tree of the page and the elements of each sketch, with visibility and
//! lock toggles. A click on the name of a sketch makes it the active sketch.
use crate::controls::NameEdit;
use crate::project_tool::{Parents, RowState, parents};
use crate::scene_tree_icons::{Role, icon_button};
use crate::{Guarded, Tab, ToolKind, TreeTool, cards::side_header, lock_reason, theme::DARK as T};
use egui::RichText;
use sketchanova_doc::{ElementRef, Id, MoveTarget, Sketch, TreeNode};
use sketchanova_sketch::{ConstraintCounts, Ref};
use std::collections::{BTreeMap, BTreeSet};

const THIN_BORDER: f32 = 1.0;
/// The indentation of a root row.
const ROOT_INSET: f32 = 4.0;
/// The indentation of each level, and the horizontal movement that changes the drop depth by one
/// level (spec 020, FR-005 and FR-010).
const DEPTH_STEP: f32 = 12.0;
const GRAB_WIDTH: f32 = 22.0;
const DRAG_START_DISTANCE: f32 = 6.0;
const BOX_PAD_X: f32 = 6.0;
const BOX_PAD_Y: f32 = 1.0;
const ROW_RADIUS: f32 = 7.0;
const PREVIEW_BAR_HALF: f32 = 1.5;
const LOCKED_SKETCH_TIP: &str = "The sketch is locked. Unlock it first.";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DragItem {
    Group(Id),
    Sketch(Id),
    Element {
        r: ElementRef,
        profile: Option<Id>,
        contains_profile: bool,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum DropTarget {
    Tree {
        parent: Option<Id>,
        index: usize,
        depth: usize,
        preview_y: f32,
    },
    Geometry {
        target: MoveTarget,
        highlight: Option<egui::Rect>,
        depth: usize,
        preview_y: f32,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TreeDrag {
    pub(crate) page: Id,
    pub(crate) item: DragItem,
    /// The depth of the row at the start of the drag.
    pub(crate) depth: usize,
    /// The press position. egui clears its own value in the frame of the release.
    pub(crate) start: egui::Pos2,
    pub(crate) target: Option<DropTarget>,
}

#[derive(Clone, Debug)]
struct ExitSlot {
    parent: Option<Id>,
    index: usize,
    depth: usize,
}

#[derive(Clone, Debug)]
enum RowKind {
    Group {
        id: Id,
        parent: Option<Id>,
        storage_index: usize,
        child_count: usize,
        open: bool,
    },
    Sketch {
        id: Id,
        count: usize,
        open: bool,
        parent: Option<Id>,
        storage_index: usize,
    },
    Element {
        sketch: Id,
        listed_index: usize,
        header: egui::Rect,
        profile: Option<(Id, usize)>,
        children: Vec<egui::Rect>,
    },
}

#[derive(Clone, Debug)]
struct RowHit {
    rect: egui::Rect,
    depth: usize,
    kind: RowKind,
    bottom_exits: Vec<ExitSlot>,
}

/// The indentation of a row box.
fn left_inset(depth: usize) -> f32 {
    ROOT_INSET + depth as f32 * DEPTH_STEP
}

/// Paints the guide line of an open parent, from its row to the lower edge `bottom` of its last
/// visible descendant. The line is in the middle of the indentation of the children (spec 020).
fn guide_line(ui: &egui::Ui, row: egui::Rect, depth: usize, bottom: f32, colour: egui::Color32) {
    let line = egui::Rect::from_x_y_ranges(
        egui::Rangef::point(row.left() + left_inset(depth) + DEPTH_STEP / 2.0).expand(1.0),
        egui::Rangef::new(row.bottom(), bottom),
    );
    ui.painter().extend(crate::theme::line_glow(line, colour));
}

/// The number of direct children of a parent. It is a part of the row body (spec 020, FR-011).
/// If the Project tool has some of the candidates, it shows their number (spec 024, FR-016).
fn child_count(ui: &mut egui::Ui, count: usize, state: Option<RowState>) {
    let (text, colour) = match state {
        Some(RowState::Part { chosen, of }) if chosen > 0 && chosen < of => {
            (format!("{chosen} of {of}"), T.candidate)
        }
        _ => (count.to_string(), T.text_dim),
    };
    ui.add_space(BOX_PAD_X);
    ui.label(RichText::new(text).small().color(colour));
}

/// The tooltip of the check mark of a row in the choice of the Project tool.
const REMOVE: &str = "Remove from the selection";

/// The name and the icon of a row that a tree tool cannot use.
fn refused_colour() -> egui::Color32 {
    T.text_dim.gamma_multiply(0.6)
}

/// The open state of a parent after a click: only a click on a selected and open parent closes
/// it (spec 020, FR-013).
fn open_after_click(selected: bool, open: bool) -> bool {
    !(selected && open)
}

/// Adds `id` to the set or removes it.
fn set_member(set: &mut BTreeSet<Id>, id: Id, member: bool) {
    if member {
        set.insert(id);
    } else {
        set.remove(&id);
    }
}

/// The highlight of a box (spec 013). The row hover wins over the reference highlight.
#[derive(Clone, Copy, PartialEq)]
enum Highlight {
    None,
    /// The reference sketch under the pointer on the canvas, or the source of a projection.
    Reference,
    /// The row under the pointer in this panel.
    RowHover,
}

impl Highlight {
    fn colours(self) -> Option<(egui::Color32, egui::Color32)> {
        match self {
            Highlight::None => None,
            Highlight::Reference => Some((T.reference_fill, T.reference_edge)),
            Highlight::RowHover => Some((T.row_hover_fill, T.row_hover_edge)),
        }
    }
}

struct BoxSpec {
    highlight: Highlight,
    /// The row is selected: the whole box gets the selection fill and glow (FR-010).
    selected: bool,
    /// The row is closed and contains a selected item: only the look of a selection (spec 028).
    holds_selected: bool,
    /// The state in the Project tool. A row in the choice has a check mark, and the candidate
    /// colour. A parent with a part of the choice has only the edge.
    state: Option<RowState>,
    /// The open state of a parent with children, for assistive technology (spec 020, FR-018).
    open: Option<bool>,
    depth: usize,
    body_id: egui::Id,
    /// The accessible name of the row body.
    name: String,
    dragging: bool,
    grab_id: egui::Id,
    grab_lock: Option<&'static str>,
    /// Draw the contents also outside the visible area.
    draw_all: bool,
}

struct BoxOutcome {
    /// The whole row from the panel edge: the indentation and the box. Used for drop targets.
    rect: egui::Rect,
    drag_started: bool,
    body: egui::Response,
    /// False if the press or the release was in a control (FR-011).
    clean: bool,
    /// The pointer is on the box.
    hovered: bool,
    /// A click on the check mark (spec 024, FR-019).
    remove: bool,
}

impl BoxOutcome {
    fn clicked(&self) -> bool {
        self.body.clicked() && (self.clean || !self.body.clicked_by(egui::PointerButton::Primary))
    }

    fn secondary_clicked(&self) -> bool {
        self.clean && self.body.secondary_clicked()
    }
}

/// Draws one indented box with the selection fill behind all controls, a body that senses
/// clicks, and a leading grab area. `add_contents` reports the rectangle of each
/// control, also a disabled one, so that the body ignores them (FR-010, FR-011, FR-013).
fn row_box(
    ui: &mut egui::Ui,
    spec: BoxSpec,
    add_contents: impl FnOnce(&mut egui::Ui, &mut Vec<egui::Rect>),
) -> BoxOutcome {
    let inset = left_inset(spec.depth);
    let chosen = spec.state.is_some_and(RowState::is_all);
    let partly = matches!(spec.state, Some(RowState::Part { chosen: 1.., .. }));
    let full_width = ui.available_width().max(inset + GRAB_WIDTH);
    let start_pos = ui.cursor().min;
    let box_left = start_pos.x + inset;
    // The body lies under the controls: register it first with a minimum height, then widen it.
    let min_content = ui
        .spacing()
        .interact_size
        .y
        .max(crate::scene_tree_icons::TARGET);
    let min_height = min_content + 2.0 * BOX_PAD_Y;
    let provisional = egui::Rect::from_min_size(
        egui::pos2(box_left, start_pos.y),
        egui::vec2(full_width - inset, min_height),
    );
    ui.interact(provisional, spec.body_id, egui::Sense::click());
    let fill_slot = ui.painter().add(egui::Shape::Noop);
    let glow_slot = ui.painter().add(egui::Shape::Noop);

    let content_width = (full_width - inset - GRAB_WIDTH - BOX_PAD_X).max(0.0);
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(egui::Rect::from_min_size(
                egui::pos2(box_left + GRAB_WIDTH, start_pos.y + BOX_PAD_Y),
                egui::vec2(content_width, ui.available_height().max(0.0)),
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let mut reserved = Vec::new();
    // The contents are never higher than the minimum, so a row that is not visible keeps its
    // height without them. This makes a tree with 10 000 rows fast (spec 024, SC-005).
    if spec.draw_all || ui.is_rect_visible(provisional) {
        child.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            add_contents(ui, &mut reserved);
        });
    }
    let content_height = child.min_rect().height().max(min_content);
    let total_height = BOX_PAD_Y + content_height + BOX_PAD_Y;
    let (row_rect, _) =
        ui.allocate_exact_size(egui::vec2(full_width, total_height), egui::Sense::empty());
    let box_rect = egui::Rect::from_min_max(egui::pos2(box_left, row_rect.top()), row_rect.max);

    let grab_rect =
        egui::Rect::from_min_size(box_rect.min, egui::vec2(GRAB_WIDTH, box_rect.height()));
    reserved.push(grab_rect);
    let accepts_pointer = |pos| box_rect.contains(pos) && !reserved.iter().any(|r| r.contains(pos));
    let body = ui.interact(box_rect, spec.body_id, egui::Sense::click());
    body.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::Role::Button,
            ui.is_enabled(),
            spec.selected || chosen,
            spec.name.clone(),
        )
    });
    if let Some(open) = spec.open {
        ui.ctx()
            .accesskit_node_builder(spec.body_id, |node| node.set_expanded(open));
    }
    // A press in a control, also a disabled one, never makes a body action.
    let pressed = ui.input(|input| input.pointer.any_pressed());
    if pressed {
        let origin = ui.input(|input| input.pointer.press_origin());
        let inside = origin.is_some_and(|pos| !accepts_pointer(pos));
        ui.data_mut(|data| data.insert_temp(spec.body_id, inside));
    }
    let by_pointer = ui.input(|input| input.pointer.interact_pos());
    let clean = by_pointer.is_none_or(|pos| {
        accepts_pointer(pos)
            && !ui
                .data(|data| data.get_temp::<bool>(spec.body_id))
                .unwrap_or(false)
    });

    let hovered = !spec.dragging && ui.rect_contains_pointer(box_rect);
    let highlight = if hovered {
        Highlight::RowHover
    } else {
        spec.highlight
    };
    let colours = highlight.colours();
    let selected_look = spec.selected || spec.holds_selected;
    let fill = if chosen {
        T.candidate_fill
    } else if selected_look {
        T.accent_soft
    } else {
        colours.map_or(T.panel, |c| c.0)
    };
    ui.painter().set(
        fill_slot,
        egui::Shape::rect_filled(box_rect, ROW_RADIUS, fill),
    );
    if selected_look || body.has_focus() {
        ui.painter().set(
            glow_slot,
            egui::Shape::Vec(crate::theme::glow_rounded(box_rect, ROW_RADIUS)),
        );
    }
    if body.has_focus() {
        ui.painter().rect_stroke(
            box_rect.shrink(1.),
            ROW_RADIUS - 1.0,
            egui::Stroke::new(1., T.text),
            egui::StrokeKind::Inside,
        );
    }
    let edge = if partly && highlight != Highlight::Reference {
        Some(T.candidate)
    } else {
        colours.map(|c| c.1)
    };
    if let Some(edge) = edge {
        ui.painter().rect_stroke(
            box_rect,
            ROW_RADIUS,
            egui::Stroke::new(THIN_BORDER, edge),
            egui::StrokeKind::Inside,
        );
    }

    let grab_sense = if chosen {
        egui::Sense::click()
    } else if spec.grab_lock.is_none() {
        egui::Sense::click_and_drag()
    } else {
        egui::Sense::hover()
    };
    let grab_resp = ui.interact(grab_rect, spec.grab_id, grab_sense);
    let remove = chosen && grab_resp.clicked();
    if remove && grab_resp.has_focus() {
        // The check mark goes away, so the keyboard continues on the row.
        ui.memory_mut(|m| m.request_focus(spec.body_id));
    }
    let drag_started = spec.grab_lock.is_none()
        && grab_resp.is_pointer_button_down_on()
        && ui.input(|input| input.pointer.primary_pressed());
    let grab_resp = if chosen {
        grab_resp.widget_info(|| {
            let name = format!("{REMOVE}: {}", spec.name);
            egui::WidgetInfo::labeled(egui::Role::Button, true, name)
        });
        grab_resp.on_hover_text(REMOVE)
    } else if let Some(why) = spec.grab_lock {
        grab_resp.on_hover_text(why)
    } else if grab_resp.is_pointer_button_down_on() || grab_resp.dragged() {
        grab_resp.on_hover_cursor(egui::CursorIcon::Grabbing)
    } else {
        grab_resp.on_hover_cursor(egui::CursorIcon::Grab)
    };

    if chosen || spec.grab_lock.is_none() {
        crate::theme::decorate(ui, &grab_resp, false);
    }
    let grip_color = if spec.grab_lock.is_some() {
        T.text_dim.gamma_multiply(0.35)
    } else if grab_resp.hovered() {
        T.text
    } else {
        T.text_dim
    };
    // The grip has no function while the tool is active, so its place shows the check mark.
    let (role, grip_color) = if chosen && (grab_resp.hovered() || grab_resp.has_focus()) {
        (Role::Close, T.danger)
    } else if chosen {
        (Role::Current, T.candidate)
    } else {
        (Role::Grip, grip_color)
    };
    if let Some(handle) = role.texture(ui.ctx()) {
        let rect = egui::Rect::from_center_size(
            grab_rect.center(),
            egui::Vec2::splat(crate::scene_tree_icons::SIZE),
        );
        crate::scene_tree_icons::paint(ui.painter(), rect, &handle, grip_color);
    }

    BoxOutcome {
        rect: row_rect,
        drag_started,
        body,
        clean,
        hovered,
        remove,
    }
}

/// An icon toggle. `lock` disables it with the reason as tooltip (FR-070).
fn toggle(
    ui: &mut egui::Ui,
    on: &mut bool,
    on_role: Role,
    off_role: Role,
    tip: &str,
    lock: Option<&str>,
    reserved: &mut Vec<egui::Rect>,
) {
    let role = if *on { on_role } else { off_role };
    // Only the unusual states stand out.
    let color = match role {
        Role::Lock => T.locked,
        Role::Hide => T.text,
        _ => T.text_dim,
    };
    let clicked = ui
        .add_enabled_ui(lock.is_none(), |ui| {
            let response = icon_button(ui, role, color, tip);
            reserved.push(response.rect);
            response
                .on_hover_text(tip)
                .on_disabled_hover_text(lock.unwrap_or_default())
                .clicked()
        })
        .inner;
    if clicked {
        *on = !*on;
    }
}

/// The lock of the row `id`. A closed lock is red, and it flashes after a click on the canvas that
/// it blocks (spec 028, FR-008 and FR-010).
fn lock_toggle(
    ui: &mut egui::Ui,
    on: &mut bool,
    id: Id,
    tip: &str,
    rows: &Rows,
    reserved: &mut Vec<egui::Rect>,
) {
    toggle(ui, on, Role::Lock, Role::Unlock, tip, rows.lock, reserved);
    if rows.flash.contains(&id)
        && let Some(&rect) = reserved.last()
        && let Some(handle) = Role::Lock.texture(ui.ctx())
    {
        ui.painter().rect_filled(rect, T.widget_radius, T.locked);
        let size = egui::Vec2::splat(crate::scene_tree_icons::SIZE);
        let icon = egui::Rect::from_center_size(rect.center(), size);
        crate::scene_tree_icons::paint(ui.painter(), icon, &handle, T.chrome);
    }
}

/// The rows that flash for the closed locks of an element: the row of the lock, or the closed row
/// that hides it. The tree does not open. The last row is the nearest to the element.
pub(crate) fn lock_rows(
    page: &sketchanova_doc::Page,
    r: ElementRef,
    closed_groups: &BTreeSet<Id>,
    expanded: &BTreeSet<Id>,
) -> Vec<Id> {
    let mut out = Vec::new();
    let mut hidden = None;
    let mut nodes = &page.layers[..];
    while let Some(g) = nodes.iter().find_map(|node| match node {
        TreeNode::Group(g) if holds(&g.children, r.sketch) => Some(g),
        _ => None,
    }) {
        out.extend(g.locked.then_some(hidden.unwrap_or(g.id)));
        if closed_groups.contains(&g.id) {
            hidden.get_or_insert(g.id);
        }
        nodes = &g.children;
    }
    if let Some(s) = page.sketch(r.sketch) {
        out.extend(s.locked.then_some(hidden.unwrap_or(s.id)));
        if !expanded.contains(&s.id) {
            hidden.get_or_insert(s.id);
        }
        let mut profiles = s.geometry.profiles_of(r.element).peekable();
        let mut parent = profiles.peek().map(|p| p.id);
        for p in profiles {
            out.extend(p.locked.then_some(hidden.unwrap_or(p.id)));
            if expanded.contains(&p.id) {
                parent = None;
            }
        }
        if s.geometry.element(r.element).is_some_and(|e| e.locked) {
            out.push(hidden.or(parent).unwrap_or(r.element));
        }
    }
    out.dedup();
    out
}

/// The rows that show the element under the pointer on the canvas: its own row, or the closed row
/// that hides it (spec 028, FR-012).
fn hover_rows(
    page: &sketchanova_doc::Page,
    r: ElementRef,
    closed_groups: &BTreeSet<Id>,
    expanded: &BTreeSet<Id>,
) -> Vec<Id> {
    let Parents { groups, sketches } = parents(page, r.sketch, r.element);
    if let Some(&group) = groups.iter().find(|id| closed_groups.contains(id)) {
        return vec![group];
    }
    if !expanded.contains(&r.sketch) {
        return vec![r.sketch];
    }
    // The sketch is the first, and the profiles follow.
    let profiles = &sketches[1..];
    if profiles.is_empty() || profiles.iter().any(|id| expanded.contains(id)) {
        vec![r.element]
    } else {
        profiles.to_vec()
    }
}

/// The duration of the flash of a lock, and of one of its three parts, in seconds.
const FLASH: f64 = 1.5;
const FLASH_STEP: f64 = 0.5;

/// The locks and the constraint symbols use the same three flashes.
pub(super) fn flash(ctx: &egui::Context, start: f64) -> Option<bool> {
    let time = ctx.input(|i| i.time) - start;
    if time >= FLASH {
        return None;
    }
    ctx.request_repaint_after(std::time::Duration::from_secs_f64(FLASH_STEP / 20.));
    Some(time % FLASH_STEP < FLASH_STEP / 2.)
}

/// True if the page tree holds the group or the sketch `id`.
fn has_node(nodes: &[TreeNode], id: Id) -> bool {
    nodes.iter().any(|n| match n {
        TreeNode::Group(g) => g.id == id || has_node(&g.children, id),
        TreeNode::Sketch(l) => l.id == id,
    })
}

/// True if `nodes` hold the sketch `id`, also inside groups. A collapsed group that holds the
/// reference sketch gets the highlight in its place (FR-065, FR-067).
pub(crate) fn holds(nodes: &[TreeNode], id: Id) -> bool {
    nodes.iter().any(|n| match n {
        TreeNode::Sketch(l) => l.id == id,
        TreeNode::Group(g) => holds(&g.children, id),
    })
}

/// True if one of the groups and sketches in `ids` is in `nodes`, at any depth.
fn holds_any(nodes: &[TreeNode], ids: &BTreeSet<Id>) -> bool {
    !ids.is_empty()
        && nodes.iter().any(|n| match n {
            TreeNode::Sketch(s) => ids.contains(&s.id),
            TreeNode::Group(g) => ids.contains(&g.id) || holds_any(&g.children, ids),
        })
}

#[derive(Clone, Copy)]
struct RowIcon {
    role: Role,
    tint: egui::Color32,
    construction: bool,
    counts: Option<ConstraintCounts>,
}

impl From<(Role, egui::Color32)> for RowIcon {
    fn from((role, tint): (Role, egui::Color32)) -> Self {
        Self {
            role,
            tint,
            construction: false,
            counts: None,
        }
    }
}

impl RowIcon {
    fn atom(self, ui: &egui::Ui, tint: Option<egui::Color32>) -> egui::Atom<'static> {
        use crate::scene_tree_icons::{SIZE, paint};
        use egui::{Rect, vec2};
        let color = tint.unwrap_or(self.tint);
        let Some(n) = self.counts else {
            return self.role.atom(ui, Some(color));
        };
        let handle = self.role.tree_texture(ui.ctx(), self.construction);
        let bar = if n.not_satisfied > 0 {
            Some(T.danger)
        } else if n.satisfied + n.no_effect > 0 {
            Some(T.constraint)
        } else {
            None
        };
        egui::Atom::paint(vec2(SIZE + 9., SIZE), move |ui, args| {
            let rect = Rect::from_min_size(args.rect.min, vec2(SIZE, SIZE));
            if let Some(h) = &handle {
                paint(ui.painter(), rect, h, color);
            }
            if let Some(fill) = bar {
                let center = rect.right_center() + vec2(5., 0.);
                ui.painter().rect_filled(
                    Rect::from_center_size(center, vec2(5., 16.)),
                    1.,
                    T.panel,
                );
                ui.painter()
                    .rect_filled(Rect::from_center_size(center, vec2(3., 14.)), 1., fill);
            }
        })
    }
}

fn constraint_tip(n: ConstraintCounts, composed: bool) -> Option<String> {
    let total = n.satisfied + n.not_satisfied + n.no_effect;
    if total == 0 {
        return (!composed).then(|| "No constraints".to_owned());
    }
    use sketchanova_sketch::ConstraintState::*;
    let mut text = format!("Constraints {total}");
    for (state, count) in [
        (NotSatisfied, n.not_satisfied),
        (Satisfied, n.satisfied),
        (NoEffect, n.no_effect),
    ] {
        if count > 0 {
            text.push_str(&format!(
                " · {} {count}",
                crate::constraint_marks::state_text(state)
            ));
        }
    }
    Some(text)
}

/// The icon and the name of a row. The row body owns the input and the selection paint.
fn row_label(
    ui: &mut egui::Ui,
    icon: impl Into<RowIcon>,
    name: RichText,
    tint: Option<egui::Color32>,
) -> egui::Response {
    let mut atoms = egui::Atoms::new(match tint {
        Some(color) => name.color(color),
        None => name,
    });
    atoms.push_left(icon.into().atom(ui, tint));
    egui::WidgetAtom::new(atoms)
        .sense(egui::Sense::empty())
        .wrap_mode(egui::TextWrapMode::Truncate)
        .show(ui)
        .response
}

/// The part of a row after its lock: the name, and `trailing` at the right end, from the right to
/// the left (spec 017, FR-012). A long name becomes shorter, so that `trailing` stays visible.
fn name_and_trailing(
    ui: &mut egui::Ui,
    reserved: &mut Vec<egui::Rect>,
    name: impl FnOnce(&mut egui::Ui, &mut Vec<egui::Rect>),
    trailing: impl FnOnce(&mut egui::Ui, &mut Vec<egui::Rect>),
) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        trailing(ui, reserved);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            name(ui, reserved);
        });
    });
}

/// The icon and the text field of a row during Rename. The result is false if the row has no
/// edit.
fn rename_field(
    ui: &mut egui::Ui,
    icon: impl Into<RowIcon>,
    item: Item,
    name: &mut String,
    edit: &mut Option<NameEdit>,
    reserved: &mut Vec<egui::Rect>,
) -> bool {
    let Some(page) = edit
        .as_ref()
        .filter(|e| e.in_tree && e.item == item)
        .map(|e| e.page)
    else {
        return false;
    };
    row_label(ui, icon, RichText::new(""), None);
    let response = crate::controls::name_field(ui, name, page, item, true, edit);
    // A click in the field is not a click on the row.
    reserved.push(response.rect);
    true
}

/// The identity of a row (spec 021).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Item {
    /// A group or a sketch.
    Node(Id),
    /// An element or a profile. An element has a row in each of its profiles, so the profile
    /// above the row is a part of the identity.
    Element { r: ElementRef, profile: Option<Id> },
}

impl Item {
    /// One selection can contain both items: two nodes, or two elements of one sketch (FR-004).
    fn fits(self, other: Item) -> bool {
        match (self, other) {
            (Item::Node(_), Item::Node(_)) => true,
            (Item::Element { r: a, .. }, Item::Element { r: b, .. }) => a.sketch == b.sketch,
            _ => false,
        }
    }
}

/// How a click changes the selection.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Pick {
    Only,
    Toggle,
    Range,
}

impl Pick {
    fn from(modifiers: egui::Modifiers) -> Self {
        if modifiers.shift {
            Pick::Range
        } else if modifiers.command {
            Pick::Toggle
        } else {
            Pick::Only
        }
    }
}

/// The selected elements, and the selected groups and sketches.
type Selected = (Vec<ElementRef>, BTreeSet<Id>);

/// The start of a Shift range.
#[derive(Clone, Debug)]
pub(crate) struct Anchor {
    row: Item,
    /// The command key removed the row, so the range must not contain it.
    gap: bool,
    /// The selection without the range. A new range from this anchor keeps it.
    base: Selected,
    /// The last result. If the selection is different, something else changed it.
    result: Selected,
}

/// The index in `order` where the range from `row` to `to` starts. After a `gap`, this is the
/// selected row nearest to the click, so that all gaps stay, or the row beside the gap.
pub(crate) fn range_start(
    row: Item,
    gap: bool,
    order: &[Item],
    to: usize,
    selected: impl Fn(Item) -> bool,
) -> Option<usize> {
    let at = order.iter().position(|&other| other == row)?;
    if !gap || at == to {
        return Some(at);
    }
    let selected = |&i: &usize| selected(order[i]);
    Some(if to > at {
        (at + 1..=to).rev().find(selected).unwrap_or(at + 1)
    } else {
        (to..at).find(selected).unwrap_or(at - 1)
    })
}

/// Applies a click to the selection of the tree (spec 021, FR-001 to FR-005). `order` has the
/// visible rows from the top to the bottom.
fn pick(
    item: Item,
    pick: Pick,
    order: &[Item],
    selection: &mut Vec<ElementRef>,
    nodes: &mut BTreeSet<Id>,
    anchor: &mut Option<Anchor>,
) {
    if pick == Pick::Range {
        let known = anchor
            .take()
            .filter(|a| (&a.result.0, &a.result.1) == (&*selection, &*nodes))
            // The canvas selected one element: the range starts there.
            .or_else(|| {
                let [only] = selection[..] else { return None };
                let row = order
                    .iter()
                    .find(|row| matches!(row, Item::Element { r, .. } if *r == only))?;
                Some(Anchor {
                    row: *row,
                    gap: false,
                    base: Selected::default(),
                    result: Selected::default(),
                })
            })
            .filter(|a| a.row.fits(item));
        if let Some(mut a) = known
            && let Some(to) = order.iter().position(|&row| row == item)
            && let Some(from) = range_start(a.row, a.gap, order, to, |row| match row {
                Item::Node(id) => a.base.1.contains(&id),
                Item::Element { r, .. } => a.base.0.contains(&r),
            })
        {
            (*selection, *nodes) = a.base.clone();
            let mut known: BTreeSet<ElementRef> = selection.iter().copied().collect();
            for row in &order[from.min(to)..=from.max(to)] {
                match *row {
                    Item::Node(id) if row.fits(item) => {
                        nodes.insert(id);
                    }
                    Item::Element { r, .. } if row.fits(item) && known.insert(r) => {
                        selection.push(r);
                    }
                    _ => {}
                }
            }
            a.result = (selection.clone(), nodes.clone());
            *anchor = Some(a);
            return;
        }
    }
    let add = pick == Pick::Toggle;
    let selected = match item {
        Item::Node(id) => {
            selection.clear();
            if !add {
                nodes.clear();
            }
            if !nodes.remove(&id) {
                nodes.insert(id);
            }
            nodes.contains(&id)
        }
        Item::Element { r, .. } => {
            nodes.clear();
            selection.retain(|s| s.sketch == r.sketch);
            crate::select(selection, Some(r), add);
            selection.contains(&r)
        }
    };
    let result = (selection.clone(), nodes.clone());
    *anchor = Some(Anchor {
        row: item,
        gap: !selected,
        // A plain click starts a new selection, so its range has no other items.
        base: if add {
            result.clone()
        } else {
            Selected::default()
        },
        result,
    });
}

/// The state that each row needs.
struct Rows<'a> {
    active: Option<Id>,
    /// The selected elements, as a set for a fast test of each row.
    selection: BTreeSet<ElementRef>,
    /// The selected groups and sketches.
    selected_nodes: &'a BTreeSet<Id>,
    /// The selected groups and sketches, and the sketches of the selected elements. A closed row
    /// that contains one of them has the look of a selection (spec 028).
    marked: BTreeSet<Id>,
    /// The rows whose lock has the look of a flash in this frame.
    flash: Vec<Id>,
    menu_target: Option<Item>,
    /// The sketch with the reference highlight: the reference sketch under the pointer, or the
    /// source of a selected projected element. It is visible and on this page.
    reference: Option<Id>,
    /// The rows of the element under the pointer on the canvas. They replace `reference`.
    hovered: Vec<Id>,
    /// The element under the pointer on the canvas, for the Project tool (spec 024, FR-021).
    revealed: Option<Id>,
    /// The row that must be visible: `revealed`, the element of the point under the pointer, or the
    /// row of the last click on the canvas (spec 028).
    scroll_to: Option<Id>,
    /// While a tree tool waits for a sketch: each sketch, with the reason if it cannot be
    /// chosen (FR-035, FR-062).
    choose: Option<BTreeMap<Id, Option<String>>>,
    /// The state of each row while the Project tool is active (spec 024).
    states: Option<BTreeMap<Id, RowState>>,
    /// The row that is the full choice of the Project tool. A second click closes it.
    only: Option<Item>,
    /// The chosen sketch of the tree tool, shown in the candidate colour.
    source: Option<Id>,
    /// The reason why sketch changes are disabled (FR-070).
    lock: Option<&'static str>,
    /// A tree tool is active: the active sketch and the selection stay as they are.
    tool_active: bool,
    element_lock: Option<&'static str>,
    /// True while a grab-area drag is active so collapsed bottom borders do not intercept drops.
    dragging: bool,
    /// The keyboard, a Rename field and assistive technology need all controls, also outside the
    /// visible area.
    draw_all: bool,
}

/// What a click or grab in the tree asks for.
#[derive(Default)]
struct Clicks {
    pick: Option<(Item, Pick)>,
    /// The sketch that a plain click makes active.
    activate: Option<Id>,
    /// All visible rows from the top to the bottom.
    order: Vec<Item>,
    menu_row: Option<(Item, egui::Response)>,
    /// The sketch chosen for the tree tool.
    choose: Option<Id>,
    /// The item and its depth.
    drag_start: Option<(DragItem, usize)>,
    /// The active edit of a name.
    edit: Option<NameEdit>,
    /// The row under the pointer.
    hover: Option<Item>,
    /// The place of the row `Rows::scroll_to`.
    scroll_to: Option<egui::Rect>,
}

impl Rows<'_> {
    /// Check the drag once at the press. An unselected row moves alone.
    fn element_drag(&self, sketch: &Sketch, element: Id, profile: Option<Id>) -> DragItem {
        let row = |element| ElementRef {
            sketch: sketch.id,
            element,
        };
        let r = row(element);
        let selected = self.selection.contains(&r);
        let contains_profile = sketch.geometry.elements.iter().any(|e| {
            e.is_composed()
                && (e.id == element || (selected && self.selection.contains(&row(e.id))))
        });
        DragItem::Element {
            r,
            profile,
            contains_profile,
        }
    }

    /// The state of the row in the Project tool, if the tool is active.
    fn state(&self, id: Id) -> Option<RowState> {
        self.states.as_ref()?.get(&id).copied()
    }

    /// True if the Project tool accepts a click on the row.
    fn accepts(&self, id: Id) -> bool {
        matches!(self.state(id), Some(RowState::Part { .. }))
    }

    /// The colour of a row that the Project tool refuses.
    fn refused_tint(&self, id: Id) -> Option<egui::Color32> {
        matches!(self.state(id), Some(RowState::Refused(_))).then_some(refused_colour())
    }

    /// The tooltip of a row: `project` or the reason of the Project tool, or `normal`.
    fn tip<'t>(&self, id: Id, project: &'t str, normal: &'t str) -> &'t str {
        match self.state(id) {
            Some(RowState::Refused(why)) => why,
            Some(RowState::Part { .. }) => project,
            None => normal,
        }
    }

    /// True if the row has the look of the normal selection. The Project tool shows only its
    /// own choice (spec 024, FR-015).
    fn node_selected(&self, id: Id) -> bool {
        self.states.is_none() && self.selected_nodes.contains(&id)
    }
}

impl Clicks {
    /// Keeps the row under the pointer, and a click on its check mark. All its candidates are in
    /// the choice, so Toggle removes them.
    fn point(&mut self, item: Item, row: &BoxOutcome) {
        if row.hovered {
            self.hover = Some(item);
        }
        if row.remove {
            self.pick = Some((item, Pick::Toggle));
        }
    }

    /// Keeps the place of the row that must be visible.
    fn place(&mut self, rows: &Rows, id: Id, row: &BoxOutcome) {
        if rows.scroll_to == Some(id) {
            self.scroll_to.get_or_insert(row.rect);
        }
    }

    /// Keeps the row for the context menu: a new right-click, or the row of the open menu.
    fn menu(&mut self, rows: &Rows, item: Item, row: &BoxOutcome) {
        let other = self.menu_row.as_ref();
        if row.secondary_clicked()
            || (rows.menu_target == Some(item)
                && !other.is_some_and(|(_, row)| row.secondary_clicked()))
        {
            self.menu_row = Some((item, row.body.clone()));
        }
    }
}

/// The open context menu. It closes if the page, the selection or the lock changes.
pub(super) struct TreeMenu {
    page: Id,
    target: Item,
    selected: Selected,
    lock: Option<&'static str>,
}

/// A command of the context menu.
#[derive(Clone, Copy, PartialEq)]
enum MenuCommand {
    Rename,
    Group,
    Clip(crate::canvas::Clip),
}

#[allow(clippy::too_many_arguments)]
fn sketch_ui(
    ui: &mut egui::Ui,
    sketch: &mut Sketch,
    parent: Option<Id>,
    storage_index: usize,
    depth: usize,
    shown: bool,
    locked: bool,
    rows: &Rows,
    clicks: &mut Clicks,
    expanded_sketches: &mut BTreeSet<Id>,
    bottom_exits: Vec<ExitSlot>,
    hits: &mut Vec<RowHit>,
) {
    let shown = shown && sketch.visible;
    let path_locked = locked || sketch.locked;
    let order = sketch.geometry.rows();
    let count = order.len();
    let is_open = expanded_sketches.contains(&sketch.id);
    let holds_selected =
        !is_open && rows.marked.contains(&sketch.id) && !rows.node_selected(sketch.id);
    let refused = rows
        .choose
        .as_ref()
        .and_then(|m| m.get(&sketch.id).cloned().flatten());
    let tip = match (&rows.choose, &refused) {
        (Some(_), Some(why)) => why.as_str(),
        (Some(_), None) => "Insert from this sketch",
        (None, _) if rows.tool_active => "Stop the active tool first.",
        (None, _) if count > 0 && is_open => {
            "Make this the active sketch. Click it again to hide the contents."
        }
        (None, _) if count > 0 => "Make this the active sketch and show the contents.",
        (None, _) => "Make this the active sketch",
    };
    let sketch_box = row_box(
        ui,
        BoxSpec {
            highlight: if rows.reference == Some(sketch.id) || rows.hovered.contains(&sketch.id) {
                Highlight::Reference
            } else {
                Highlight::None
            },
            selected: rows.node_selected(sketch.id),
            holds_selected,
            state: rows.state(sketch.id),
            open: (count > 0).then_some(is_open),
            depth,
            body_id: ui.make_persistent_id(("sketch_body", sketch.id)),
            name: sketch.name.clone(),
            dragging: rows.dragging,
            grab_id: ui.make_persistent_id(("sketch_grab", sketch.id)),
            grab_lock: rows.lock,
            draw_all: rows.draw_all,
        },
        |ui, reserved| {
            let tip = "Lock / unlock sketch";
            lock_toggle(ui, &mut sketch.locked, sketch.id, tip, rows, reserved);
            let size = egui::TextStyle::Button.resolve(ui.style()).size;
            let name = RichText::new(&sketch.name).font(crate::theme::display(size + 1.0));
            let tint = if refused.is_some() {
                Some(refused_colour())
            } else if rows.source == Some(sketch.id) {
                Some(T.candidate)
            } else {
                rows.refused_tint(sketch.id)
            };
            // The active sketch has a blue name. Its icon keeps the class colour.
            let name = if tint.is_none() && rows.active == Some(sketch.id) {
                // The accent has a contrast of only 3.6:1 on the selection fill.
                name.color(if holds_selected || rows.node_selected(sketch.id) {
                    T.selection_edge
                } else {
                    T.accent
                })
            } else {
                name
            };
            name_and_trailing(
                ui,
                reserved,
                |ui, reserved| {
                    let (item, edit) = (Item::Node(sketch.id), &mut clicks.edit);
                    if !rename_field(
                        ui,
                        (Role::Sketch, T.sketch_icon),
                        item,
                        &mut sketch.name,
                        edit,
                        reserved,
                    ) {
                        row_label(ui, (Role::Sketch, T.sketch_icon), name, tint);
                    }
                },
                |ui, reserved| {
                    toggle(
                        ui,
                        &mut sketch.visible,
                        Role::Show,
                        Role::Hide,
                        "Show / hide sketch",
                        None,
                        reserved,
                    );
                    child_count(ui, count, rows.state(sketch.id));
                },
            );
        },
    );
    let project = "Project all geometry of this sketch";
    let tip = rows.tip(sketch.id, project, tip);
    sketch_box.body.clone().on_hover_text(tip);
    clicks.menu(rows, Item::Node(sketch.id), &sketch_box);
    clicks.point(Item::Node(sketch.id), &sketch_box);
    clicks.place(rows, sketch.id, &sketch_box);
    clicks.order.push(Item::Node(sketch.id));
    if sketch_box.clicked() {
        match (&rows.choose, refused, rows.tool_active) {
            _ if rows.accepts(sketch.id) => {
                let pick = Pick::from(ui.input(|input| input.modifiers));
                clicks.pick = Some((Item::Node(sketch.id), pick));
                if pick == Pick::Only && count > 0 {
                    let open = open_after_click(rows.only == Some(Item::Node(sketch.id)), is_open);
                    set_member(expanded_sketches, sketch.id, open);
                }
            }
            (Some(_), None, _) => clicks.choose = Some(sketch.id),
            // The selection stays, so its row shows now (spec 028, FR-006).
            (None, _, false)
                if holds_selected
                    && Pick::from(ui.input(|input| input.modifiers)) == Pick::Only =>
            {
                set_member(expanded_sketches, sketch.id, true);
            }
            (None, _, false) => {
                let pick = Pick::from(ui.input(|input| input.modifiers));
                clicks.pick = Some((Item::Node(sketch.id), pick));
                if pick == Pick::Only {
                    clicks.activate = Some(sketch.id);
                    if count > 0 {
                        // With more than one selected item, the click makes a new selection.
                        let selected = rows.selected_nodes.iter().eq([&sketch.id]);
                        let open = open_after_click(selected, is_open);
                        set_member(expanded_sketches, sketch.id, open);
                    }
                }
            }
            // The tool keeps the selection. The click only opens or closes the sketch.
            (None, _, true) if count > 0 => set_member(expanded_sketches, sketch.id, !is_open),
            _ => {}
        }
    }
    if sketch_box.drag_started {
        clicks.drag_start = Some((DragItem::Sketch(sketch.id), depth));
    }
    let sketch_rect = sketch_box.rect;
    let show_children = expanded_sketches.contains(&sketch.id) && count > 0;
    hits.push(RowHit {
        rect: sketch_rect,
        depth,
        kind: RowKind::Sketch {
            id: sketch.id,
            count,
            open: show_children,
            parent,
            storage_index,
        },
        bottom_exits: if show_children {
            Vec::new()
        } else {
            bottom_exits.clone()
        },
    });
    if show_children {
        // One pass for all rows. A search for each row is slow in a large sketch.
        let counts = if sketch.geometry.constraints.is_empty() {
            BTreeMap::new()
        } else {
            sketch.geometry.index().constraint_counts()
        };
        let elements = sketch.geometry.elements.iter().enumerate();
        let at: BTreeMap<Id, usize> = elements.map(|(i, e)| (e.id, i)).collect();
        let protected: BTreeSet<_> = sketch
            .geometry
            .elements
            .iter()
            .filter(|e| e.locked)
            .flat_map(|e| e.members().iter().copied())
            .collect();
        // List geometry in reverse storage order so the top row draws in front.
        for (listed_index, &id) in order.iter().enumerate().rev() {
            // The storage order gives the drawing order, also in a profile (spec 032).
            let index = at.get(&id).copied().unwrap_or(usize::MAX);
            let e = sketch.geometry.elements.get(index);
            let loops = e
                .filter(|e| e.is_composed())
                .map(|e| sketch.geometry.loops(e.members()));
            let mut children = e.map(|e| e.members().to_vec()).unwrap_or_default();
            children.sort_by_key(|id| at.get(id));
            let open = loops.is_some_and(|l| !l.is_closed());
            let Some(e) = sketch.geometry.elements.get_mut(index) else {
                continue;
            };
            let grab_lock = rows
                .element_lock
                .or_else(|| path_locked.then_some(LOCKED_SKETCH_TIP))
                .or_else(|| e.locked.then_some("This row is locked. Unlock it first."));
            let profile = (!children.is_empty()).then_some(ProfileRow {
                count: children.len(),
                open,
                expanded: expanded_sketches.contains(&id),
                holds_selected: rows.states.is_none()
                    && !expanded_sketches.contains(&id)
                    && children.iter().any(|&element| {
                        let sketch = sketch.id;
                        rows.selection.contains(&ElementRef { sketch, element })
                    })
                    && !rows.selection.contains(&ElementRef {
                        sketch: sketch.id,
                        element: id,
                    }),
            });
            let row = GeometryRow {
                counts: counts.get(&id).copied().unwrap_or_default(),
                sketch: sketch.id,
                parent: None,
                depth: depth + 1,
                shown,
                grab_lock,
                profile,
            };
            let elem_box = geometry_row(ui, e, row, rows, clicks, expanded_sketches);
            let shown = shown && e.visible;
            if elem_box.drag_started {
                clicks.drag_start = Some((rows.element_drag(sketch, id, None), depth + 1));
            }
            let mut rect = elem_box.rect;
            let mut child_rects = Vec::new();
            if expanded_sketches.contains(&id) {
                for child in children.into_iter().rev() {
                    let e = at.get(&child);
                    let Some(e) = e.and_then(|&i| sketch.geometry.elements.get_mut(i)) else {
                        continue;
                    };
                    let row = GeometryRow {
                        counts: counts.get(&child).copied().unwrap_or_default(),
                        sketch: sketch.id,
                        parent: Some(id),
                        depth: depth + 2,
                        shown,
                        grab_lock: grab_lock.or_else(|| {
                            (e.locked || protected.contains(&child))
                                .then_some("This row is locked. Unlock it first.")
                        }),
                        profile: None,
                    };
                    let child_box = geometry_row(ui, e, row, rows, clicks, expanded_sketches);
                    if child_box.drag_started {
                        clicks.drag_start =
                            Some((rows.element_drag(sketch, child, Some(id)), depth + 2));
                    }
                    // A group or sketch still sees one rectangle for the complete profile.
                    child_rects.push(child_box.rect);
                    rect = rect.union(child_box.rect);
                }
                guide_line(ui, elem_box.rect, depth + 1, rect.bottom(), T.modify_icon);
            }
            hits.push(RowHit {
                rect,
                depth: depth + 1,
                kind: RowKind::Element {
                    sketch: sketch.id,
                    listed_index,
                    header: elem_box.rect,
                    profile: profile.map(|p| (id, p.count)),
                    children: child_rects,
                },
                bottom_exits: if listed_index == 0 {
                    bottom_exits.clone()
                } else {
                    Vec::new()
                },
            });
        }
        if let Some(last) = hits.last() {
            guide_line(ui, sketch_rect, depth, last.rect.bottom(), T.sketch_icon);
        }
    }
}

#[derive(Clone, Copy)]
struct ProfileRow {
    count: usize,
    open: bool,
    expanded: bool,
    holds_selected: bool,
}

struct GeometryRow {
    counts: ConstraintCounts,
    sketch: Id,
    /// The profile above the row. An element can have a row in two profiles.
    parent: Option<Id>,
    depth: usize,
    /// The sketch and the profile above are visible.
    shown: bool,
    grab_lock: Option<&'static str>,
    profile: Option<ProfileRow>,
}

/// The row of an element or of a profile.
fn geometry_row(
    ui: &mut egui::Ui,
    e: &mut sketchanova_doc::Element,
    row: GeometryRow,
    rows: &Rows,
    clicks: &mut Clicks,
    expanded: &mut BTreeSet<Id>,
) -> BoxOutcome {
    let elem_ref = ElementRef {
        sketch: row.sketch,
        element: e.id,
    };
    let item = Item::Element {
        r: elem_ref,
        profile: row.parent,
    };
    let kind = e.shape.kind();
    // The colour of the commands that make profiles (spec 019, FR-030; spec 031, FR-012).
    let class = if e.is_natural() || e.is_composed() {
        T.modify_icon
    } else {
        T.geometry_icon
    };
    let natural = format!("{kind}, a natural profile");
    let normal = if e.is_natural() { &natural } else { kind };
    let key = (row.sketch, row.parent, e.id);
    let elem_box = row_box(
        ui,
        BoxSpec {
            highlight: if rows.revealed == Some(e.id) || rows.hovered.contains(&e.id) {
                Highlight::Reference
            } else {
                Highlight::None
            },
            selected: rows.states.is_none() && rows.selection.contains(&elem_ref),
            holds_selected: row.profile.is_some_and(|p| p.holds_selected),
            state: rows.state(e.id),
            open: row.profile.map(|p| p.expanded),
            depth: row.depth,
            body_id: ui.make_persistent_id(("element_body", key)),
            name: e.name.clone(),
            dragging: rows.dragging,
            grab_id: ui.make_persistent_id(("element_grab", key)),
            grab_lock: row.grab_lock,
            draw_all: rows.draw_all,
        },
        |ui, reserved| {
            // Each profile has a lock (spec 031, FR-018). Only a file or a change to construction
            // geometry gives a different locked element. Its lock must show.
            let profile = e.is_composed() || e.is_natural();
            if profile || e.locked {
                let tip = if profile {
                    "Lock / unlock profile"
                } else {
                    "Unlock element"
                };
                lock_toggle(ui, &mut e.locked, e.id, tip, rows, reserved);
            }
            let hidden = (!(row.shown && e.visible)).then_some(T.text_dim);
            let tint = rows.refused_tint(e.id).or(hidden);
            let icon = RowIcon {
                role: Role::for_kind(kind),
                tint: tint.unwrap_or(class),
                construction: e.style.construction,
                counts: Some(row.counts),
            };
            let label = |ui: &mut egui::Ui, reserved: &mut Vec<egui::Rect>| {
                if !rename_field(ui, icon, item, &mut e.name, &mut clicks.edit, reserved) {
                    row_label(ui, icon, RichText::new(&e.name), tint);
                }
            };
            name_and_trailing(ui, reserved, label, |ui, reserved| {
                toggle(
                    ui,
                    &mut e.visible,
                    Role::Show,
                    Role::Hide,
                    "Show / hide",
                    None,
                    reserved,
                );
                let Some(p) = row.profile else {
                    return;
                };
                child_count(ui, p.count, rows.state(e.id));
                if p.open {
                    ui.add_space(BOX_PAD_X);
                    ui.label(RichText::new("Open").small().color(T.contextual));
                }
            });
        },
    );
    let (project, normal) = match row.profile.map(|p| p.expanded) {
        Some(true) => (
            "Project all elements of this profile",
            "Composed profile. Click it again to hide the elements.",
        ),
        Some(false) => (
            "Project all elements of this profile",
            "Composed profile. Click to show the elements.",
        ),
        None => ("Project this element", normal),
    };
    let tip = rows.tip(e.id, project, normal);
    elem_box.body.clone().on_hover_ui(|ui| {
        ui.label(tip);
        if let Some(text) = constraint_tip(row.counts, e.is_composed()) {
            ui.label(text);
        }
    });
    clicks.place(rows, e.id, &elem_box);
    clicks.order.push(item);
    clicks.menu(rows, item, &elem_box);
    clicks.point(item, &elem_box);
    if elem_box.clicked() {
        let pick = Pick::from(ui.input(|input| input.modifiers));
        let accepts = rows.accepts(e.id);
        // The selection stays, so its row shows now (spec 028, FR-006).
        let only_open = pick == Pick::Only && row.profile.is_some_and(|p| p.holds_selected);
        if accepts || !(rows.tool_active || only_open) {
            clicks.pick = Some((item, pick));
        }
        if !rows.tool_active {
            clicks.activate = Some(row.sketch);
        }
        if let Some(p) = row.profile {
            if accepts {
                if pick == Pick::Only {
                    let open = open_after_click(rows.only == Some(item), p.expanded);
                    set_member(expanded, e.id, open);
                }
            } else if rows.tool_active {
                set_member(expanded, e.id, !p.expanded);
            } else if pick == Pick::Only {
                let open = open_after_click(rows.selection.iter().eq([&elem_ref]), p.expanded);
                set_member(expanded, e.id, open);
            }
        }
    }
    elem_box
}

#[allow(clippy::too_many_arguments)]
fn nodes_ui(
    ui: &mut egui::Ui,
    nodes: &mut [TreeNode],
    parent: Option<Id>,
    depth: usize,
    shown: bool,
    locked: bool,
    rows: &Rows,
    clicks: &mut Clicks,
    expanded_sketches: &mut BTreeSet<Id>,
    closed_groups: &mut BTreeSet<Id>,
    ancestor_exits: &[ExitSlot],
    hits: &mut Vec<RowHit>,
) {
    // Top of the list is the top of the drawing order.
    for (storage_index, node) in nodes.iter_mut().enumerate().rev() {
        let mut combined_exits = vec![ExitSlot {
            parent,
            index: storage_index,
            depth,
        }];
        if storage_index == 0 {
            combined_exits.extend(ancestor_exits.iter().cloned());
        }
        match node {
            TreeNode::Sketch(sketch) => {
                sketch_ui(
                    ui,
                    sketch,
                    parent,
                    storage_index,
                    depth,
                    shown,
                    locked,
                    rows,
                    clicks,
                    expanded_sketches,
                    combined_exits,
                    hits,
                );
            }
            TreeNode::Group(g) => {
                let is_open = !closed_groups.contains(&g.id);
                let count = g.children.len();
                // The outermost visible collapsed group takes the highlight of a sketch inside.
                let reference = rows.hovered.contains(&g.id)
                    || !is_open && rows.reference.is_some_and(|u| holds(&g.children, u));
                let holds_selected =
                    !is_open && holds_any(&g.children, &rows.marked) && !rows.node_selected(g.id);
                let group_box = row_box(
                    ui,
                    BoxSpec {
                        highlight: if reference {
                            Highlight::Reference
                        } else {
                            Highlight::None
                        },
                        selected: rows.node_selected(g.id),
                        holds_selected,
                        state: rows.state(g.id),
                        open: (count > 0).then_some(is_open),
                        depth,
                        body_id: ui.make_persistent_id(("group_body", g.id)),
                        name: g.name.clone(),
                        dragging: rows.dragging,
                        grab_id: ui.make_persistent_id(("group_grab", g.id)),
                        grab_lock: rows.lock,
                        draw_all: rows.draw_all,
                    },
                    |ui, reserved| {
                        let tip = "Lock / unlock group";
                        lock_toggle(ui, &mut g.locked, g.id, tip, rows, reserved);
                        let size = egui::TextStyle::Body.resolve(ui.style()).size;
                        let name = RichText::new(&g.name).font(crate::theme::display(size));
                        name_and_trailing(
                            ui,
                            reserved,
                            |ui, reserved| {
                                let (item, edit) = (Item::Node(g.id), &mut clicks.edit);
                                if !rename_field(
                                    ui,
                                    (Role::Group, T.group_icon),
                                    item,
                                    &mut g.name,
                                    edit,
                                    reserved,
                                ) {
                                    row_label(
                                        ui,
                                        (Role::Group, T.group_icon),
                                        name,
                                        rows.refused_tint(g.id),
                                    );
                                }
                            },
                            |ui, reserved| {
                                toggle(
                                    ui,
                                    &mut g.visible,
                                    Role::Show,
                                    Role::Hide,
                                    "Show / hide group",
                                    None,
                                    reserved,
                                );
                                child_count(ui, count, rows.state(g.id));
                            },
                        );
                    },
                );
                let tip = match (count, is_open) {
                    (0, _) => "",
                    (_, true) => "Click the selected group to hide the contents.",
                    (_, false) => "Click to show the contents.",
                };
                let tip = rows.tip(g.id, "Project all geometry of this group", tip);
                if !tip.is_empty() {
                    group_box.body.clone().on_hover_text(tip);
                }
                clicks.order.push(Item::Node(g.id));
                clicks.menu(rows, Item::Node(g.id), &group_box);
                clicks.point(Item::Node(g.id), &group_box);
                clicks.place(rows, g.id, &group_box);
                if group_box.clicked() {
                    // A tool keeps the selection. The click then only opens or closes the group,
                    // so that the user can reach a source sketch in it (spec 020, FR-017).
                    let accepts = rows.accepts(g.id);
                    let blocked = !accepts && (rows.tool_active || rows.choose.is_some());
                    let pick = Pick::from(ui.input(|input| input.modifiers));
                    // The selection stays, so its row shows now (spec 028, FR-006).
                    let only_open = holds_selected && pick == Pick::Only;
                    if !blocked && !only_open {
                        clicks.pick = Some((Item::Node(g.id), pick));
                    }
                    if count > 0 && (blocked || pick == Pick::Only) {
                        let selected = if accepts {
                            rows.only == Some(Item::Node(g.id))
                        } else {
                            blocked || rows.selected_nodes.iter().eq([&g.id])
                        };
                        let open = open_after_click(selected, is_open);
                        set_member(closed_groups, g.id, !open);
                    }
                }
                if group_box.drag_started {
                    clicks.drag_start = Some((DragItem::Group(g.id), depth));
                }
                let group_rect = group_box.rect;
                let open_now = !closed_groups.contains(&g.id);
                let show_children = open_now && !g.children.is_empty();
                hits.push(RowHit {
                    rect: group_rect,
                    depth,
                    kind: RowKind::Group {
                        id: g.id,
                        parent,
                        storage_index,
                        child_count: g.children.len(),
                        open: open_now,
                    },
                    bottom_exits: if show_children {
                        Vec::new()
                    } else {
                        combined_exits.clone()
                    },
                });
                if show_children {
                    nodes_ui(
                        ui,
                        &mut g.children,
                        Some(g.id),
                        depth + 1,
                        shown && g.visible,
                        locked || g.locked,
                        rows,
                        clicks,
                        expanded_sketches,
                        closed_groups,
                        &combined_exits,
                        hits,
                    );
                    if let Some(last) = hits.last() {
                        guide_line(ui, group_rect, depth, last.rect.bottom(), T.group_icon);
                    }
                }
            }
        }
    }
}

fn tree_target(
    page: &sketchanova_doc::Page,
    drag_id: Id,
    parent: Option<Id>,
    index: usize,
    depth: usize,
    preview_y: f32,
) -> Option<DropTarget> {
    page.can_move_node(drag_id, parent, index)
        .then_some(DropTarget::Tree {
            parent,
            index,
            depth,
            preview_y,
        })
}

/// The depth that a drag asks for. Each full step to the right or to the left changes it by one
/// level, so a vertical drag keeps the depth (spec 020, FR-010).
fn drop_depth(start: usize, moved: f32) -> usize {
    start.saturating_add_signed((moved / DEPTH_STEP).trunc() as isize)
}

fn pick_exit_target(
    page: &sketchanova_doc::Page,
    drag_id: Id,
    exits: &[ExitSlot],
    desired: usize,
    preview_y: f32,
) -> Option<DropTarget> {
    let valid: Vec<&ExitSlot> = exits
        .iter()
        .filter(|exit| page.can_move_node(drag_id, exit.parent, exit.index))
        .collect();
    if valid.is_empty() {
        return None;
    }
    let chosen = if valid.len() == 1 {
        valid[0]
    } else {
        valid
            .into_iter()
            .min_by_key(|exit| exit.depth.abs_diff(desired))?
    };
    Some(DropTarget::Tree {
        parent: chosen.parent,
        index: chosen.index,
        depth: chosen.depth,
        preview_y,
    })
}

fn resolve_tree_drop(
    page: &sketchanova_doc::Page,
    hits: &[RowHit],
    drag_id: Id,
    pointer: egui::Pos2,
    desired: usize,
) -> Option<DropTarget> {
    let first = hits.first()?;
    let last = hits.last()?;
    if pointer.y <= first.rect.top() {
        return tree_target(page, drag_id, None, page.layers.len(), 0, first.rect.top());
    }
    if pointer.y >= last.rect.bottom() {
        return pick_exit_target(
            page,
            drag_id,
            &last.bottom_exits,
            desired,
            last.rect.bottom(),
        );
    }
    for (idx, hit) in hits.iter().enumerate() {
        if pointer.y >= hit.rect.top() && pointer.y <= hit.rect.bottom() {
            let rel_y = (pointer.y - hit.rect.top()) / hit.rect.height().max(1.0);
            return match hit.kind {
                RowKind::Group {
                    id,
                    parent,
                    storage_index,
                    child_count,
                    open,
                } => {
                    if rel_y < 0.25 {
                        tree_target(
                            page,
                            drag_id,
                            parent,
                            storage_index + 1,
                            hit.depth,
                            hit.rect.top(),
                        )
                    } else if rel_y <= 0.75 || (open && child_count > 0) {
                        let preview_y = if open && child_count > 0 {
                            hit.rect.bottom()
                        } else {
                            hit.rect.center().y
                        };
                        tree_target(
                            page,
                            drag_id,
                            Some(id),
                            child_count,
                            hit.depth + 1,
                            preview_y,
                        )
                    } else {
                        pick_exit_target(
                            page,
                            drag_id,
                            &hit.bottom_exits,
                            desired,
                            hit.rect.bottom(),
                        )
                    }
                }
                RowKind::Sketch {
                    parent,
                    storage_index,
                    ..
                } => {
                    if rel_y < 0.5 {
                        tree_target(
                            page,
                            drag_id,
                            parent,
                            storage_index + 1,
                            hit.depth,
                            hit.rect.top(),
                        )
                    } else if !hit.bottom_exits.is_empty() {
                        pick_exit_target(
                            page,
                            drag_id,
                            &hit.bottom_exits,
                            desired,
                            hit.rect.bottom(),
                        )
                    } else {
                        None
                    }
                }
                RowKind::Element { .. } => {
                    if !hit.bottom_exits.is_empty() && rel_y >= 0.5 {
                        pick_exit_target(
                            page,
                            drag_id,
                            &hit.bottom_exits,
                            desired,
                            hit.rect.bottom(),
                        )
                    } else {
                        None
                    }
                }
            };
        }
        if let Some(next) = hits.get(idx + 1)
            && pointer.y > hit.rect.bottom()
            && pointer.y < next.rect.top()
        {
            let mid = (hit.rect.bottom() + next.rect.top()) * 0.5;
            if pointer.y <= mid {
                if !hit.bottom_exits.is_empty() {
                    return pick_exit_target(
                        page,
                        drag_id,
                        &hit.bottom_exits,
                        desired,
                        hit.rect.bottom(),
                    );
                }
                if let RowKind::Group {
                    id,
                    child_count,
                    open: true,
                    ..
                } = hit.kind
                {
                    return tree_target(
                        page,
                        drag_id,
                        Some(id),
                        child_count,
                        hit.depth + 1,
                        hit.rect.bottom(),
                    );
                }
                return None;
            }
            return match next.kind {
                RowKind::Group {
                    parent,
                    storage_index,
                    ..
                }
                | RowKind::Sketch {
                    parent,
                    storage_index,
                    ..
                } => tree_target(
                    page,
                    drag_id,
                    parent,
                    storage_index + 1,
                    next.depth,
                    next.rect.top(),
                ),
                RowKind::Element { .. } => None,
            };
        }
    }
    None
}

fn resolve_sketch_drop(
    hits: &[RowHit],
    pointer: egui::Pos2,
    desired: usize,
    dragged: Id,
    contains_profile: bool,
) -> Option<DropTarget> {
    let y = pointer.y;
    let last = hits.last()?;
    if y < hits.first()?.rect.top() - 8. || y > last.rect.bottom() + 8. {
        return None;
    }
    // Each row includes half of the gap to the next row.
    let midpoint = |above: egui::Rect, below: egui::Rect| (above.bottom() + below.top()) * 0.5;
    let hit = hits
        .windows(2)
        .find(|pair| y <= midpoint(pair[0].rect, pair[1].rect))
        .map_or(last, |pair| &pair[0]);
    let drop = |sketch, profile, index, depth, preview_y, highlight| {
        Some(DropTarget::Geometry {
            target: MoveTarget {
                sketch,
                profile,
                index,
            },
            depth,
            preview_y,
            highlight,
        })
    };
    match &hit.kind {
        RowKind::Group { .. } => None,
        RowKind::Sketch {
            id, count, open, ..
        } => drop(
            *id,
            None,
            *count,
            hit.depth + 1,
            hit.rect.bottom(),
            (!open).then_some(hit.rect),
        ),
        RowKind::Element {
            sketch,
            listed_index,
            header,
            profile,
            children,
        } => {
            let beside = |above: bool| {
                drop(
                    *sketch,
                    None,
                    *listed_index + usize::from(above),
                    hit.depth,
                    if above {
                        hit.rect.top()
                    } else {
                        hit.rect.bottom()
                    },
                    None,
                )
            };
            // A drop on the same profile changes nothing, even with a locked member.
            if profile.is_some_and(|(id, _)| id == dragged) {
                return None;
            }
            // A composed profile can only go beside the complete target (spec 032, FR-010).
            let Some(&(id, count)) = profile.as_ref().filter(|_| !contains_profile) else {
                return beside(y < hit.rect.center().y);
            };
            let inside =
                |index, at, highlight| drop(*sketch, Some(id), index, hit.depth + 1, at, highlight);
            if children
                .first()
                .is_none_or(|first| y <= midpoint(*header, *first))
            {
                let fraction = (y - header.top()) / header.height().max(1.);
                if fraction < 0.25 || (fraction > 0.75 && children.is_empty()) {
                    return beside(fraction < 0.25);
                }
                return inside(
                    count,
                    header.bottom(),
                    children.is_empty().then_some(*header),
                );
            }
            for (i, row) in children.iter().enumerate() {
                if y < row.center().y {
                    return inside(count - i, row.top(), None);
                }
                if let Some(next) = children.get(i + 1)
                    && y <= midpoint(*row, *next)
                {
                    return inside(count - i - 1, row.bottom(), None);
                }
            }
            if desired <= hit.depth {
                beside(false)
            } else {
                inside(0, hit.rect.bottom(), None)
            }
        }
    }
}

fn resolve_drop_target(
    page: &sketchanova_doc::Page,
    hits: &[RowHit],
    item: DragItem,
    pointer: egui::Pos2,
    desired: usize,
) -> Option<DropTarget> {
    match item {
        DragItem::Group(id) | DragItem::Sketch(id) => {
            resolve_tree_drop(page, hits, id, pointer, desired)
        }
        DragItem::Element {
            r,
            contains_profile,
            ..
        } => resolve_sketch_drop(hits, pointer, desired, r.element, contains_profile),
    }
}

fn paint_preview_bar(
    painter: &egui::Painter,
    panel_left: f32,
    panel_right: f32,
    target: DropTarget,
) {
    if let DropTarget::Geometry {
        highlight: Some(rect),
        depth,
        ..
    } = target
    {
        let row = rect.with_min_x(panel_left + left_inset(depth.saturating_sub(1)));
        painter.rect_filled(row, ROW_RADIUS, T.accent_soft.gamma_multiply(0.24));
        painter.rect_stroke(
            row,
            ROW_RADIUS,
            egui::Stroke::new(1.5, T.accent),
            egui::StrokeKind::Inside,
        );
        return;
    }
    let (depth, preview_y) = match target {
        DropTarget::Tree {
            depth, preview_y, ..
        }
        | DropTarget::Geometry {
            depth, preview_y, ..
        } => (depth, preview_y),
    };
    let left = (panel_left + left_inset(depth)).min(panel_right - 8.0);
    let bar = egui::Rect::from_min_max(
        egui::pos2(left, preview_y - PREVIEW_BAR_HALF),
        egui::pos2(panel_right, preview_y + PREVIEW_BAR_HALF),
    );
    painter.rect_filled(bar, 0.0, T.accent);
}

/// `tool` is the tree tool of this tab, if it is active. `blocked` is the kind of the active
/// tree tool (FR-035, FR-062, FR-070). The result gives the clipboard or Delete command.
pub fn show(
    ui: &mut egui::Ui,
    tab: &mut Tab,
    tool: Option<&mut TreeTool>,
    blocked: Option<ToolKind>,
    tool_active: bool,
    modal: &mut Option<crate::Modal>,
    notice: &mut Option<String>,
) -> Option<crate::canvas::Clip> {
    let active = tab.active_sketch();
    let Tab {
        project,
        page,
        selection,
        active_sketches,
        expanded_sketches,
        selected_nodes,
        anchor,
        name_edit,
        closed_groups,
        tree_menu,
        tree_drag,
        hover_sketch,
        hover_element,
        scroll_row,
        lock_flash,
        step_name,
        ..
    } = tab;
    let Some(page) = project.pages.get_mut(*page) else {
        *tree_drag = None;
        return None;
    };
    // A selection has only nodes or only elements (spec 021, FR-004). The canvas and the commands
    // can select elements. A command can remove a node.
    if !selection.is_empty() {
        selected_nodes.clear();
    }
    selected_nodes.retain(|&id| has_node(&page.layers, id));
    let lock = lock_reason(blocked, false, Guarded::TreeChange);
    if tree_drag
        .as_ref()
        .is_some_and(|drag| drag.page != page.id || lock.is_some())
    {
        *tree_drag = None;
    }
    if tree_drag.is_some()
        && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::Escape))
    {
        *tree_drag = None;
        ui.ctx().request_repaint();
    }
    side_header(ui, "Layers", |ui| {
        let add = |ui: &mut egui::Ui, role, tint, name: &str| {
            let button = ui.add_enabled_ui(lock.is_none(), |ui| icon_button(ui, role, tint, name));
            let response = button.inner.on_hover_text(name);
            response.on_disabled_hover_text(lock.unwrap_or_default())
        };
        // From right to left.
        if add(ui, Role::AddSketch, T.sketch_icon, "Add sketch").clicked() {
            let name = format!("Sketch {}", page.sketches().len() + 1);
            page.layers
                .push(TreeNode::Sketch(Sketch::new(&mut project.ids, name)));
        }
        if add(ui, Role::AddGroup, T.group_icon, "Add group").clicked()
            && page.add_group(&mut project.ids).is_ok()
        {
            *step_name = Some("Add Group");
        }
    });
    ui.separator();
    // The source of a selected projected element (FR-067).
    let source = match selection[..] {
        [r] => page.element(r).and_then(|(l, e)| {
            let link = e.link?;
            l.geometry
                .projections
                .iter()
                .find(|p| p.id == link)
                .map(|p| p.source_sketch)
        }),
        _ => None,
    };
    let insert = match tool.as_deref() {
        Some(TreeTool::Insert(t)) => Some(t),
        _ => None,
    };
    let chosen = insert
        .and_then(|t| t.chosen)
        .filter(|c| c.0 == page.id)
        .map(|c| c.1);
    let choose = insert.filter(|t| t.choosing).map(|t| {
        let sketches = page.sketches().into_iter().map(|v| v.sketch.id);
        sketches
            .map(|id| (id, t.refused(page.id, id).map(str::to_owned)))
            .collect()
    });
    let states = match tool.as_deref() {
        Some(TreeTool::Project(t)) => Some(t.rows(page)),
        _ => None,
    };
    let only = match tool.as_deref() {
        Some(TreeTool::Project(t)) => states.as_ref().and_then(|s| t.only(s)),
        _ => None,
    };
    let reveal = match tool.as_deref() {
        Some(TreeTool::Project(t)) => t.reveal,
        _ => None,
    };
    let revealed = reveal.map(|hit| hit.element);
    let scroll_to = revealed.or(scroll_row.take());
    let revealed = revealed.filter(|&id| reveal.is_some_and(|hit| hit.part.1 == Ref::Element(id)));
    // Open only in this frame, so the tree closes when the pointer leaves the candidate.
    let mut parents = reveal.map_or_else(Parents::default, |hit| {
        parents(page, hit.part.0, hit.element)
    });
    parents.groups.retain(|id| closed_groups.remove(id));
    parents.sketches.retain(|&id| expanded_sketches.insert(id));
    let marked = if states.is_none() {
        let sketches = selection.iter().map(|r| r.sketch);
        sketches.chain(selected_nodes.iter().copied()).collect()
    } else {
        BTreeSet::new()
    };
    let mut flash = Vec::new();
    if let Some((ids, start)) = &*lock_flash {
        if let Some(on) = self::flash(ui.ctx(), *start) {
            if on {
                flash.clone_from(ids);
            }
        } else {
            *lock_flash = None;
        }
    }
    let mut hovered = hover_element.map_or_else(Vec::new, |r| {
        hover_rows(page, r, closed_groups, expanded_sketches)
    });
    if let [selected] = selection.as_slice() {
        for part in &tab.constraint_hover {
            if let sketchanova_sketch::Ref::Element(element) = *part {
                hovered.extend(hover_rows(
                    page,
                    ElementRef {
                        sketch: selected.sketch,
                        element,
                    },
                    closed_groups,
                    expanded_sketches,
                ));
            }
        }
    }
    let rows = Rows {
        active,
        selection: selection.iter().copied().collect(),
        selected_nodes,
        marked,
        flash,
        menu_target: tree_menu.as_ref().map(|menu| menu.target),
        revealed,
        scroll_to,
        // Only one box has the highlight.
        reference: hover_sketch
            .or(source)
            .filter(|_| revealed.is_none() && hovered.is_empty())
            .filter(|id| {
                page.sketches()
                    .iter()
                    .any(|v| v.sketch.id == *id && v.visible)
            }),
        hovered,
        choose,
        only,
        states,
        source: chosen,
        lock,
        tool_active: blocked.is_some(),
        element_lock: lock.or(tool_active.then_some("Stop the active tool first.")),
        dragging: tree_drag.is_some(),
        draw_all: name_edit.is_some()
            // Only a focus in this card. The keyboard goes from there to all controls.
            || ui
                .memory(|m| m.focused())
                .and_then(|id| ui.ctx().read_response(id))
                .is_some_and(|r| r.layer_id == ui.layer_id())
            // shortcut: with assistive technology or a Rename field, a tree with 10 000 rows needs
            // more time for each frame. If a user reports this, draw only the necessary rows.
            || ui
                .ctx()
                .accesskit_node_builder(ui.scope_id(), |_| ())
                .is_some(),
    };
    let mut clicks = Clicks {
        edit: name_edit.take(),
        ..Clicks::default()
    };
    let mut hits = Vec::new();
    // The card height agrees with the content. Longer content scrolls (FR-022).
    let mut area = egui::ScrollArea::vertical();
    // The scroll position of the last frame, the position before the tree opened for the pointer,
    // and the next position. They are in the memory as the scroll state, so they stay if the tool
    // or the tab changes. A scroll request of egui comes one frame later and would win.
    type Offsets = (f32, Option<f32>, Option<f32>);
    let offset_id = ui.make_persistent_id("tree offset");
    let (last, before, next): Offsets = ui.data(|d| d.get_temp(offset_id)).unwrap_or_default();
    let (before, now) = match tool.as_deref() {
        Some(TreeTool::Project(t)) if t.reveal.is_some() => {
            ((!t.kept).then(|| before.unwrap_or(last)), next)
        }
        // A row of the last click on the canvas asks for `next` one time (spec 028).
        _ => (None, before.or(next)),
    };
    if let Some(y) = now {
        area = area.vertical_scroll_offset(y);
    }
    let scroll = area
        .auto_shrink([false, true])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            nodes_ui(
                ui,
                &mut page.layers,
                None,
                0,
                true,
                false,
                &rows,
                &mut clicks,
                expanded_sketches,
                closed_groups,
                &[],
                &mut hits,
            )
        });
    let last = scroll.state.clamped_offset().y;
    let view = scroll.inner_rect;
    let next = clicks.scroll_to.and_then(|row| {
        let by = (row.bottom() - view.bottom()).max(0.0) + (row.top() - view.top()).min(0.0);
        (by != 0.0).then_some(last + by)
    });
    if next.is_some() {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp::<Offsets>(offset_id, (last, before, next)));
    // A key on a row can select it during this time. It then stays open.
    if clicks.pick.is_none() {
        closed_groups.extend(parents.groups);
        for id in parents.sketches {
            expanded_sketches.remove(&id);
        }
    }
    if let Some((item, depth)) = clicks.drag_start
        && lock.is_none()
        && tree_drag.is_none()
    {
        *tree_drag = Some(TreeDrag {
            page: page.id,
            item,
            depth,
            start: ui
                .input(|input| input.pointer.press_origin())
                .unwrap_or_default(),
            target: None,
        });
    }
    if let Some(drag) = tree_drag.as_mut() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        // A press on a grip changes nothing. An actual move clears the sketch selection.
        let moved = ui.input(|input| {
            input
                .pointer
                .press_origin()
                .zip(input.pointer.latest_pos())
                .is_some_and(|(from, to)| from.distance(to) > DRAG_START_DISTANCE)
        });
        if moved && !matches!(drag.item, DragItem::Element { .. }) {
            selected_nodes.clear();
        }
        let pointer = ui.input(|input| input.pointer.latest_pos().or(input.pointer.interact_pos()));
        drag.target = pointer.and_then(|pos| {
            if matches!(drag.item, DragItem::Element { .. })
                && (tool_active
                    || !view.contains(pos)
                    || pos.distance(drag.start) <= DRAG_START_DISTANCE)
            {
                return None;
            }
            let desired = drop_depth(drag.depth, pos.x - drag.start.x);
            resolve_drop_target(page, &hits, drag.item, pos, desired)
        });
        if let Some(DropTarget::Geometry { target, .. }) = drag.target {
            let sketch = target.sketch;
            let check = match target.profile {
                Some(element) => page.check_element(ElementRef { sketch, element }),
                None => page.check_node(sketch),
            };
            if let Err(why) = check {
                drag.target = None;
                if !ui.input(|i| i.pointer.primary_down()) {
                    *notice = Some(why.to_string());
                }
            }
        }
        if let Some(target) = drag.target
            && let Some(first) = hits.first()
        {
            let painter = ui.painter().with_clip_rect(scroll.inner_rect.expand(2.0));
            paint_preview_bar(&painter, first.rect.left(), first.rect.right(), target);
        }
        if !ui.input(|input| input.pointer.primary_down()) {
            let finished = tree_drag.take();
            if lock.is_none()
                && let Some(TreeDrag {
                    item,
                    target: Some(target),
                    ..
                }) = finished
            {
                match (item, target) {
                    (
                        DragItem::Group(id) | DragItem::Sketch(id),
                        DropTarget::Tree { parent, index, .. },
                    ) => {
                        if page.move_node(id, parent, index) == Ok(true) {
                            if let Some(active_id) = active {
                                active_sketches.insert(page.id, active_id);
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                    (DragItem::Element { r, profile, .. }, DropTarget::Geometry { target, .. }) => {
                        match page.move_request(r, profile, selection, target) {
                            Ok(request) => crate::change_rows(
                                tab,
                                crate::RowChange::Move(request),
                                false,
                                modal,
                                notice,
                            ),
                            Err(why) => *notice = Some(why.to_string()),
                        }
                        ui.ctx().request_repaint();
                        return None;
                    }
                    _ => {}
                }
            }
        }
    }
    match tool {
        Some(TreeTool::Project(t)) => {
            if t.in_tree != clicks.hover {
                t.in_tree = clicks.hover;
                ui.ctx().request_repaint();
            }
            if let Some((item, how)) = clicks.pick.take() {
                t.click(page, item, how, &clicks.order);
                ui.ctx().request_repaint();
            }
        }
        // The rows offer only sketches that the tool accepts.
        Some(TreeTool::Insert(t)) => {
            if let Some(sketch) = clicks.choose {
                let _ = t.choose(page.id, sketch);
            }
        }
        None => {}
    }
    if let Some((item, how)) = clicks.pick {
        pick(item, how, &clicks.order, selection, selected_nodes, anchor);
    }
    if let Some(sketch) = clicks.activate {
        active_sketches.insert(page.id, sketch);
    }

    *name_edit = clicks.edit;

    let popup_id = ui.make_persistent_id("sketch context menu");
    let Some((target, response)) = clicks.menu_row else {
        *tree_menu = None;
        egui::Popup::close_id(ui.ctx(), popup_id);
        return None;
    };
    if response.secondary_clicked() {
        let selected = match target {
            Item::Node(id) => selected_nodes.contains(&id),
            Item::Element { r, .. } => selection.contains(&r),
        };
        // A tool keeps the selection. The menu then shows why its commands are disabled.
        if !selected && blocked.is_none() {
            pick(
                target,
                Pick::Only,
                &clicks.order,
                selection,
                selected_nodes,
                anchor,
            );
            if let Item::Element { r, .. } = target {
                active_sketches.insert(page.id, r.sketch);
            }
        }
        *tree_menu = Some(TreeMenu {
            page: page.id,
            target,
            selected: (selection.clone(), selected_nodes.clone()),
            lock,
        });
    }
    let mut command = None;
    if let Some(menu) = tree_menu.as_ref()
        && menu.page == page.id
        && menu.target == target
        && menu.lock == lock
        && (&menu.selected.0, &menu.selected.1) == (&*selection, &*selected_nodes)
    {
        let sketches: Vec<Id> = selected_nodes.iter().copied().collect();
        let only_sketches = sketches.iter().all(|&id| page.sketch(id).is_some());
        command = egui::Popup::context_menu(&response)
            .id(popup_id)
            .show(|ui| {
                let mut command = None;
                let why = lock.map(str::to_owned).or_else(|| {
                    if sketches.len() + selection.len() > 1 {
                        return Some("Select one item.".to_owned());
                    }
                    let refused = match target {
                        Item::Node(id) => page.check_node(id),
                        Item::Element { r, .. } => page.check_element(r),
                    };
                    refused.err().map(|e| e.to_string())
                });
                crate::controls::menu_buttons(ui);
                if crate::controls::rename_entry(ui, None, why.as_deref()) {
                    command = Some(MenuCommand::Rename);
                }
                if sketches.len() > 1 && only_sketches {
                    let why = lock.or_else(|| {
                        let refused = !page.can_group_sketches(&sketches);
                        refused.then_some("Select sketches with the same parent.")
                    });
                    let group = ui
                        .add_enabled(why.is_none(), egui::Button::new("Group Sketches"))
                        .on_disabled_hover_text(why.unwrap_or_default());
                    if group.clicked() {
                        command = Some(MenuCommand::Group);
                    }
                }
                if let Some(clip) = crate::clipboard_buttons(
                    ui,
                    page,
                    selection,
                    matches!(target, Item::Element { .. }),
                    tool_active || blocked.is_some(),
                ) {
                    command = Some(MenuCommand::Clip(clip));
                }
                if crate::delete_button(ui, page, selected_nodes, selection, lock) {
                    command = Some(MenuCommand::Clip(crate::canvas::Clip::Delete));
                }
                if command.is_some() {
                    ui.close();
                }
                command
            })
            .and_then(|output| output.inner);
        let name = match target {
            Item::Node(id) => page.node_name_mut(id).cloned(),
            Item::Element { r, .. } => page.element(r).map(|(_, e)| e.name.clone()),
        };
        if command == Some(MenuCommand::Rename)
            && let Some(before) = name
        {
            *name_edit = Some(NameEdit {
                page: page.id,
                item: target,
                before,
                in_tree: true,
                start: true,
                seen: true,
            });
        }
        if command == Some(MenuCommand::Group)
            && let Ok(group) = page.group_sketches(&sketches, &mut project.ids)
        {
            if let Some(sketch) = active {
                active_sketches.insert(page.id, sketch);
            }
            closed_groups.remove(&group);
            selected_nodes.clear();
            *step_name = Some("Group Sketches");
        }
    } else {
        egui::Popup::close_id(ui.ctx(), popup_id);
    }
    if !egui::Popup::is_id_open(ui.ctx(), popup_id) {
        *tree_menu = None;
    }
    match command {
        Some(MenuCommand::Clip(clip)) => Some(clip),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sketchanova_doc::{Group, Ids};

    /// The fills of a box: normal, reference highlight, row hover and selection.
    const BOX_FILLS: [egui::Color32; 5] = [
        T.panel,
        T.reference_fill,
        T.row_hover_fill,
        T.accent_soft,
        T.candidate_fill,
    ];

    struct Panel {
        ctx: egui::Context,
        tab: Tab,
        tool: Option<TreeTool>,
        blocked: Option<ToolKind>,
        output: egui::FullOutput,
        /// The user selected Delete in the context menu.
        delete: bool,
        modal: Option<crate::Modal>,
        notice: Option<String>,
        /// The width of the screen in points.
        width: f32,
    }

    impl Panel {
        fn new(project: sketchanova_doc::Project) -> Self {
            let mut panel = Self {
                ctx: egui::Context::default(),
                tab: Tab::new(project),
                tool: None,
                blocked: None,
                output: egui::FullOutput::default(),
                delete: false,
                modal: None,
                notice: None,
                width: 400.0,
            };
            panel.ctx.set_fonts(crate::theme::fonts(&[]));
            panel.refresh();
            panel
        }

        fn frame_dt(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers, dt: f64) {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(self.width, 600.0),
                )),
                time: Some(self.ctx.input(|input| input.time + dt)),
                events: [vec![egui::Event::ModifiersChanged(modifiers)], events].concat(),
                ..Default::default()
            };
            self.output = self.ctx.run_ui(input, |ui| {
                self.delete |= show(
                    ui,
                    &mut self.tab,
                    self.tool.as_mut(),
                    self.blocked,
                    self.blocked.is_some(),
                    &mut self.modal,
                    &mut self.notice,
                ) == Some(crate::canvas::Clip::Delete);
            });
            self.output.textures_delta.clear();
        }

        fn frame(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
            self.frame_dt(events, modifiers, 0.25);
        }

        fn refresh(&mut self) {
            self.frame(vec![], egui::Modifiers::NONE);
        }

        /// Clicks a parent until it opens or closes: one click, or two if the first only selects.
        fn toggle(&mut self, pos: egui::Pos2) {
            let state = |tab: &Tab| (tab.expanded_sketches.clone(), tab.closed_groups.clone());
            let before = state(&self.tab);
            self.press(pos);
            if state(&self.tab) == before {
                self.press(pos);
            }
            assert_ne!(state(&self.tab), before);
        }

        fn row_box_rect(&self, label: &str) -> egui::Rect {
            let pos = self.pos(label);
            self.output
                .shapes
                .iter()
                .find_map(|entry| match &entry.shape {
                    egui::Shape::Rect(rect)
                        if BOX_FILLS.contains(&rect.fill) && rect.rect.contains(pos) =>
                    {
                        Some(rect.rect)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing box container for {label}"))
        }

        /// True if the group, sketch or profile with this name is open.
        fn is_open(&self, name: &str) -> bool {
            fn find(nodes: &[TreeNode], tab: &Tab, name: &str) -> Option<bool> {
                nodes.iter().find_map(|node| match node {
                    TreeNode::Group(g) if g.name == name => {
                        Some(!tab.closed_groups.contains(&g.id))
                    }
                    TreeNode::Group(g) => find(&g.children, tab, name),
                    TreeNode::Sketch(l) if l.name == name => {
                        Some(tab.expanded_sketches.contains(&l.id))
                    }
                    TreeNode::Sketch(l) => l
                        .geometry
                        .elements
                        .iter()
                        .find(|e| e.name == name)
                        .map(|e| tab.expanded_sketches.contains(&e.id)),
                })
            }
            find(&self.tab.project.pages[0].layers, &self.tab, name).unwrap()
        }

        /// True if a group is in the selection.
        fn group_selected(&self) -> bool {
            let sketches = self.tab.project.pages[self.tab.page].sketches();
            let is_sketch = |id: &Id| sketches.iter().any(|v| v.sketch.id == *id);
            !self.tab.selected_nodes.iter().all(is_sketch)
        }

        /// The names of the selected elements, in the sequence of the selection.
        fn elements(&self) -> Vec<String> {
            let page = &self.tab.project.pages[self.tab.page];
            let name = |r: &ElementRef| page.element(*r).unwrap().1.name.clone();
            self.tab.selection.iter().map(name).collect()
        }

        /// The fill of the box of a row.
        fn box_fill(&self, label: &str) -> egui::Color32 {
            let pos = self.pos(label);
            self.output
                .shapes
                .iter()
                .find_map(|entry| match &entry.shape {
                    egui::Shape::Rect(rect)
                        if BOX_FILLS.contains(&rect.fill) && rect.rect.contains(pos) =>
                    {
                        Some(rect.fill)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("Missing box container for {label}"))
        }

        /// The number of boxes with this fill.
        fn boxes_with(&self, fill: egui::Color32) -> usize {
            self.output
                .shapes
                .iter()
                .filter(|entry| matches!(&entry.shape, egui::Shape::Rect(rect) if rect.fill == fill && rect.rect.width() > 200.0))
                .count()
        }

        /// The distance from the left edge of the panel to the box of a row.
        fn row_inset(&self, label: &str) -> f32 {
            self.row_box_rect(label).left() - self.panel_left()
        }

        /// The left edge of the panel: the left edge of the widest row.
        fn panel_left(&self) -> f32 {
            self.output
                .shapes
                .iter()
                .filter_map(|entry| match &entry.shape {
                    egui::Shape::Rect(rect) if BOX_FILLS.contains(&rect.fill) => {
                        Some(rect.rect.left())
                    }
                    _ => None,
                })
                .fold(f32::MAX, f32::min)
                - ROOT_INSET
        }

        fn grab_pos(&self, label: &str) -> egui::Pos2 {
            let box_rect = self.row_box_rect(label);
            egui::pos2(box_rect.left() + GRAB_WIDTH / 2.0, box_rect.center().y)
        }

        fn drag_start(&mut self, pos: egui::Pos2) {
            let modifiers = egui::Modifiers::NONE;
            self.frame(vec![egui::Event::PointerMoved(pos)], modifiers);
            self.frame(
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers,
                }],
                modifiers,
            );
        }

        fn drag_move(&mut self, pos: egui::Pos2) {
            self.frame(vec![egui::Event::PointerMoved(pos)], egui::Modifiers::NONE);
        }

        fn drag_end(&mut self, pos: egui::Pos2) {
            let modifiers = egui::Modifiers::NONE;
            self.frame(vec![egui::Event::PointerMoved(pos)], modifiers);
            self.frame(
                vec![egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers,
                }],
                modifiers,
            );
            self.refresh();
        }

        fn press_escape(&mut self) {
            self.frame(
                vec![egui::Event::Key {
                    key: egui::Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                egui::Modifiers::NONE,
            );
            self.refresh();
        }

        fn preview_bar(&self) -> Option<egui::Rect> {
            self.output
                .shapes
                .iter()
                .find_map(|entry| match &entry.shape {
                    egui::Shape::Rect(rect)
                        if rect.fill == T.accent
                            && (rect.rect.height() - 2.0 * PREVIEW_BAR_HALF).abs() < 0.01 =>
                    {
                        Some(rect.rect)
                    }
                    _ => None,
                })
        }

        fn labels(&self, label: &str) -> impl Iterator<Item = &egui::epaint::TextShape> {
            self.output
                .shapes
                .iter()
                .filter_map(move |shape| match &shape.shape {
                    egui::Shape::Text(text) if text.galley.text() == label => Some(text),
                    _ => None,
                })
        }

        fn pos(&self, label: &str) -> egui::Pos2 {
            let text = self
                .labels(label)
                .next()
                .unwrap_or_else(|| panic!("Missing {label}"));
            text.pos + text.galley.size() / 2.0
        }

        fn image(&self, label: &str) -> &egui::epaint::Mesh {
            let text = self.labels(label).next().unwrap();
            let center = text.pos + text.galley.size() / 2.0;
            self.output
                .shapes
                .iter()
                .find_map(|shape| {
                    let egui::Shape::Mesh(mesh) = &shape.shape else {
                        return None;
                    };
                    let bounds = mesh.calc_bounds();
                    (mesh.texture_id != egui::TextureId::default()
                        && (bounds.center().y - center.y).abs() < 3.0
                        && (0.0..21.0).contains(&(text.pos.x - bounds.right())))
                    .then_some(mesh.as_ref())
                })
                .unwrap_or_else(|| panic!("Missing image for {label}"))
        }

        fn icon_pos(&self, label: &str) -> egui::Pos2 {
            self.image(label).calc_bounds().center()
        }

        fn name_colour(&self, label: &str) -> egui::Color32 {
            let text = self.labels(label).next().unwrap();
            text.galley.job.sections[0].format.color
        }

        /// The active sketch has a coloured name and the class colour on its icon.
        fn check_active(&self, label: &str, name: egui::Color32) {
            assert_eq!(self.name_colour(label), name);
            assert_eq!(self.icon_tint(label), T.sketch_icon);
        }

        fn icon_tint(&self, label: &str) -> egui::Color32 {
            self.image(label).vertices[0].color
        }

        fn hover(&mut self, pos: egui::Pos2) {
            self.frame(vec![egui::Event::PointerMoved(pos)], egui::Modifiers::NONE);
            for _ in 0..4 {
                self.refresh();
            }
        }

        /// The centre of an icon of `role` that is not a row icon, at height `y`.
        fn role_pos(&self, role: Role, y: Option<f32>) -> Option<egui::Pos2> {
            let id = role.texture(&self.ctx)?.id();
            self.output.shapes.iter().find_map(|shape| {
                let egui::Shape::Mesh(mesh) = &shape.shape else {
                    return None;
                };
                let centre = mesh.calc_bounds().center();
                (mesh.texture_id == id && y.is_none_or(|y| (centre.y - y).abs() < 3.0))
                    .then_some(centre)
            })
        }

        /// The Add sketch button in the panel header.
        fn add_pos(&self) -> egui::Pos2 {
            self.role_pos(Role::AddSketch, None)
                .expect("Missing Add icon")
        }

        /// A control of a row. The glyphs "👁", "–", "🔒" and "·" name the icons Show, Hide,
        /// Lock and Unlock. Other values are texts.
        fn control(&self, row: &str, glyph: &str) -> egui::Pos2 {
            let row = self.pos(row);
            let role = match glyph {
                "👁" => Some(Role::Show),
                "–" => Some(Role::Hide),
                "🔒" => Some(Role::Lock),
                "·" => Some(Role::Unlock),
                _ => None,
            };
            if let Some(role) = role {
                return self
                    .role_pos(role, Some(row.y))
                    .unwrap_or_else(|| panic!("Missing {glyph} at {row:?}"));
            }
            self.labels(glyph)
                .map(|text| text.pos + text.galley.size() / 2.0)
                .find(|pos| (pos.y - row.y).abs() < 3.0)
                .unwrap_or_else(|| panic!("Missing {glyph} at {row:?}"))
        }

        fn click(&mut self, pos: egui::Pos2, modifiers: egui::Modifiers) {
            self.pointer_click(pos, modifiers, egui::PointerButton::Primary);
        }

        fn secondary(&mut self, pos: egui::Pos2) {
            self.pointer_click(pos, egui::Modifiers::NONE, egui::PointerButton::Secondary);
        }

        fn pointer_click(
            &mut self,
            pos: egui::Pos2,
            modifiers: egui::Modifiers,
            button: egui::PointerButton,
        ) {
            self.frame(vec![egui::Event::PointerMoved(pos)], modifiers);
            for pressed in [true, false] {
                self.frame(
                    vec![egui::Event::PointerButton {
                        pos,
                        button,
                        pressed,
                        modifiers,
                    }],
                    modifiers,
                );
            }
            self.refresh();
        }

        fn press(&mut self, pos: egui::Pos2) {
            self.click(pos, egui::Modifiers::NONE);
        }

        fn sketch(&self, name: &str) -> Id {
            self.tab.project.pages[self.tab.page]
                .sketches()
                .iter()
                .find(|view| view.sketch.name == name)
                .unwrap()
                .sketch
                .id
        }
    }

    #[test]
    fn sketch_labels_select_and_retarget_the_context_menu() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        crate::theme::apply(&panel.ctx, &T);
        panel.refresh();
        let outline = panel.sketch("Outline");
        let holes = panel.sketch("Holes");
        let construction = panel.sketch("Construction");
        panel.press(panel.icon_pos("Outline"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
        // An element clears the sketch, and the sketch clears the element (spec 021, FR-004).
        panel.press(panel.pos("Left edge"));
        assert!(panel.tab.selected_nodes.is_empty());
        panel.press(panel.pos("Outline"));
        let geometry = panel.tab.selection.clone();
        assert!(geometry.is_empty());
        let before = panel.tab.project.clone();

        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline, holes]));
        assert_eq!(panel.tab.active_sketch(), Some(outline));
        panel.check_active("Outline", T.selection_edge);
        assert_eq!(panel.tab.selection, geometry);
        for name in ["Outline", "Holes"] {
            let pos = panel.pos(name);
            assert!(panel.output.shapes.iter().any(|entry| {
                matches!(&entry.shape, egui::Shape::Rect(rect)
                    if rect.rect.contains(pos) && rect.fill == T.accent_soft)
            }));
        }
        assert!(
            panel
                .output
                .shapes
                .iter()
                .any(|entry| matches!(&entry.shape,
            egui::Shape::Vec(parts) if parts.iter().any(|part| matches!(part,
            egui::Shape::Rect(r) if r.stroke.color == T.selection_edge))))
        );
        panel.click(panel.icon_pos("Holes"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        panel.secondary(panel.icon_pos("Holes"));
        assert_eq!(panel.labels("Group Sketches").count(), 1);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline, holes]));
        panel.press(egui::pos2(360.0, 480.0));
        assert_eq!(panel.labels("Group Sketches").count(), 0);
        // An element has its own menu (spec 021, FR-009).
        panel.secondary(panel.pos("Left edge"));
        assert_eq!(panel.labels("Group Sketches").count(), 0);
        assert_eq!(panel.elements(), ["Left edge"]);
        assert!(panel.tab.selected_nodes.is_empty());
        panel.press(egui::pos2(360.0, 480.0));
        panel.secondary(panel.pos("Construction"));
        assert_eq!(panel.labels("Group Sketches").count(), 0);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([construction]));
        assert_eq!(panel.tab.active_sketch(), Some(outline));
        assert_eq!(panel.tab.selection, geometry);
        assert_eq!(panel.tab.project, before);
        assert!(!panel.tab.changed());

        let mut groups = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        groups.secondary(groups.icon_pos("Reference"));
        assert!(groups.group_selected());
        assert_eq!(groups.labels("Group Sketches").count(), 0);
    }

    #[test]
    fn group_sketches_from_the_menu_preserves_sketch_and_disclosure() {
        let mut project = sketchanova_doc::Project::new("Panel");
        for name in ["C", "B", "A"] {
            project.pages[0]
                .layers
                .push(TreeNode::Sketch(Sketch::new(&mut project.ids, name)));
        }
        let bottom = project.pages[0].sketches()[0].sketch.id;
        project.pages[0].sketch_mut(bottom).unwrap().name = "D".into();
        let line = project.pages[0]
            .sketch_mut(bottom)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                sketchanova_geom::Point::new(0.0, 0.0),
                sketchanova_geom::Point::new(10.0, 0.0),
            )
            .unwrap();
        let mut panel = Panel::new(project.clone());
        let a = panel.sketch("A");
        let c = panel.sketch("C");
        panel.tab.expanded_sketches.insert(c);
        // An empty sketch only becomes selected (spec 020, FR-014).
        panel.press(panel.pos("A"));
        assert!(!panel.is_open("A"));
        panel.click(panel.icon_pos("C"), egui::Modifiers::COMMAND);
        panel.secondary(panel.pos("C"));
        panel.press(panel.pos("Group Sketches"));
        for pair in ["Group 1", "A", "C", "B", "D"].windows(2) {
            assert!(panel.pos(pair[0]).y < panel.pos(pair[1]).y);
        }
        assert!(panel.pos("C").x > panel.pos("B").x);
        assert!(panel.tab.changed());
        assert_eq!(panel.tab.active_sketch(), Some(a));
        panel.check_active("A", T.accent);
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([c]));
        assert!(panel.tab.selected_nodes.is_empty());

        // Reuse the group ID in a tab with a different sketch selection.
        let id = Id(project.ids.next);
        panel.tab.closed_groups.insert(id);
        panel.refresh();
        assert_eq!(panel.labels("A").count(), 0);
        panel.tab = Tab::new(project);
        panel.refresh();
        let d = panel.sketch("D");
        assert!(panel.tab.active_sketches.is_empty());
        assert_eq!(panel.tab.active_sketch(), Some(d));
        panel.tab.selection.push(ElementRef {
            sketch: d,
            element: line,
        });
        panel.click(panel.pos("A"), egui::Modifiers::COMMAND);
        panel.click(panel.pos("D"), egui::Modifiers::COMMAND);
        panel.secondary(panel.icon_pos("D"));
        panel.press(panel.pos("Group Sketches"));
        assert_eq!(panel.tab.active_sketch(), Some(d));
        assert_eq!(panel.tab.project.pages[0].sketches()[0].sketch.id, c);
        // The selection of nodes cleared the geometry (spec 021, FR-004).
        assert!(panel.tab.selection.is_empty());
        assert_eq!(panel.labels("A").count(), 1);
        assert_eq!(panel.labels("D").count(), 1);
    }

    #[test]
    fn nested_menu_refuses_cross_parent_selection_and_stale_commands() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let outline = panel.sketch("Outline");
        let holes = panel.sketch("Holes");
        let construction = panel.sketch("Construction");
        let crate::Project { pages, ids, .. } = &mut panel.tab.project;
        pages[0].group_sketches(&[outline, holes], ids).unwrap();
        panel.refresh();
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Construction"), egui::Modifiers::COMMAND);
        let before = panel.tab.project.clone();
        panel.secondary(panel.pos("Outline"));
        // The sketches have different parents: the command shows the reason (spec 021, FR-011).
        panel.hover(panel.pos("Group Sketches"));
        assert_eq!(
            panel
                .labels("Select sketches with the same parent.")
                .count(),
            1
        );
        panel.press(panel.pos("Group Sketches"));
        assert_eq!(panel.tab.project, before);
        panel.press(egui::pos2(360.0, 480.0));
        assert_eq!(
            panel.tab.selected_nodes,
            BTreeSet::from([outline, construction])
        );

        for change in ["selection", "target", "guard", "dismiss", "page", "tab"] {
            // The click of the last case can select a geometry row.
            panel.tab.selection.clear();
            panel.tab.selected_nodes = BTreeSet::from([holes, outline]);
            panel.secondary(panel.pos("Holes"));
            let command = panel.pos("Group Sketches");
            let mut original_tab = None;
            match change {
                "selection" => {
                    panel.tab.selected_nodes.remove(&outline);
                }
                "target" => {
                    panel.tab.project.pages[0].delete_sketch(holes).unwrap();
                }
                "guard" => panel.blocked = Some(ToolKind::Project),
                "dismiss" => panel.press(egui::pos2(360.0, 480.0)),
                "page" => {
                    panel.tab.show_page(1);
                    panel.tab.show_page(0);
                }
                "tab" => {
                    let replacement = Tab::new(before.clone());
                    let mut original = std::mem::replace(&mut panel.tab, replacement);
                    original.tree_menu = None;
                    panel.tab.selected_nodes = original.selected_nodes.clone();
                    original_tab = Some(original);
                }
                _ => unreachable!(),
            }
            let expected = panel.tab.project.clone();
            panel.refresh();
            assert_eq!(panel.labels("Group Sketches").count(), 0, "{change}");
            panel.press(command);
            assert_eq!(panel.tab.project, expected, "{change}");
            if let Some(original) = original_tab {
                panel.tab = original;
            }
            panel.blocked = None;
            panel.tab.project = before.clone();
            panel.refresh();
        }
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        panel.secondary(panel.pos("Holes"));
        panel.press(panel.pos("Group Sketches"));
        assert_eq!(panel.labels("Group 1").count(), 2);
        assert!(panel.pos("Holes").y < panel.pos("Outline").y);
        assert_eq!(panel.tab.active_sketch(), Some(outline));
        assert!(panel.tab.selected_nodes.is_empty());
    }

    #[test]
    fn both_sketch_tools_disable_group_sketches_and_keep_source_choice() {
        for kind in [ToolKind::Project, ToolKind::Insert] {
            let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
            let target = panel.sketch("Holes");
            let source = panel.sketch("Outline");
            let crate::Project { pages, ids, .. } = &mut panel.tab.project;
            pages[0].group_sketches(&[target, source], ids).unwrap();
            let page = &pages[0];
            panel.tool = Some(match kind {
                ToolKind::Project => {
                    let tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
                    TreeTool::Project(tool)
                }
                ToolKind::Insert => {
                    let mut tool = crate::insert_tool::InsertTool::start(page, target).unwrap();
                    tool.choosing = true;
                    TreeTool::Insert(tool)
                }
            });
            panel.blocked = Some(kind);
            panel.tab.selected_nodes = BTreeSet::from([target, source]);
            panel.refresh();
            let before = panel.tab.project.clone();
            panel.secondary(panel.pos("Holes"));
            let command = panel.pos("Group Sketches");
            panel.hover(command);
            let why = lock_reason(Some(kind), false, Guarded::TreeChange).unwrap();
            assert_eq!(panel.labels(why).count(), 1);
            panel.press(command);
            assert_eq!(panel.tab.project, before);
            assert_eq!(panel.tab.selected_nodes, BTreeSet::from([target, source]));
            panel.press(egui::pos2(360.0, 480.0));
            panel.click(panel.icon_pos("Outline"), egui::Modifiers::COMMAND);
            match panel.tool.as_ref().unwrap() {
                TreeTool::Project(tool) => {
                    assert!(tool.picked.len() > 1);
                    assert!(tool.picked.iter().all(|p| p.0 == source));
                }
                TreeTool::Insert(tool) => {
                    assert_eq!(tool.chosen, Some((before.pages[0].id, source)))
                }
            }
            assert_eq!(panel.tab.selected_nodes, BTreeSet::from([target, source]));
            panel.press(panel.control("Group 1", "👁"));
            assert!(
                panel.tab.project.pages[0]
                    .sketches()
                    .iter()
                    .filter(|view| [target, source].contains(&view.sketch.id))
                    .all(|view| !view.visible)
            );
        }
    }

    #[test]
    fn layers_panel_shows_no_emoji_glyphs() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        panel.refresh();
        for shape in &panel.output.shapes {
            if let egui::Shape::Text(text) = &shape.shape {
                let text = text.galley.text();
                assert!(
                    !["👁", "🔒", "–", "·", "⠿"].iter().any(|g| text.contains(g)),
                    "text glyph {text:?}"
                );
            }
        }
        panel.add_pos();
        panel.control("Features", "👁");
        panel.control("Features", "·");
    }

    #[test]
    fn row_icons_follow_roles_through_rename_and_disclosure() {
        use crate::scene_tree_icons::Role;

        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        let folder = panel.image("Features");
        assert_eq!(folder.texture_id, panel.image("Details").texture_id);
        assert_eq!(
            folder.texture_id,
            Role::Group.texture(&panel.ctx).unwrap().id()
        );
        let sheet = panel.image("Centre lines").texture_id;
        assert_eq!(sheet, Role::Sketch.texture(&panel.ctx).unwrap().id());
        assert_ne!(folder.texture_id, sheet);
        assert_eq!(panel.labels("Axis X").count(), 0);

        panel.toggle(panel.pos("Centre lines"));
        assert_ne!(panel.image("Axis X").texture_id, sheet);
        panel.toggle(panel.pos("Centre lines"));
        assert_eq!(panel.labels("Axis X").count(), 0);
        assert_eq!(panel.image("Centre lines").texture_id, sheet);

        panel.press(panel.add_pos());
        let name = format!("Sketch {}", panel.tab.project.pages[0].sketches().len());
        panel.control(&name, "0");
        let empty = panel.sketch(&name);
        panel.tab.project.pages[0].sketch_mut(empty).unwrap().name = "Empty".into();
        panel.refresh();
        assert_eq!(panel.image("Empty").texture_id, sheet);
    }

    #[test]
    fn row_image_has_no_accessibility_node() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.ctx.enable_accesskit();
        panel.refresh();
        let nodes = &panel
            .output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes;
        let mut holes = nodes
            .iter()
            .filter(|(_, node)| node.label() == Some("Holes"));
        let (_, row) = holes.next().unwrap();
        assert!(holes.next().is_none());
        assert_eq!(row.role(), egui::accesskit::Role::Button);
        assert!(row.supports_action(egui::accesskit::Action::Focus));
        assert!(row.children().is_empty());
        assert!(
            !nodes
                .iter()
                .any(|(_, node)| node.role() == egui::accesskit::Role::Image)
        );
    }

    #[test]
    fn sketch_controls_and_child_selection_use_separate_targets() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let holes = panel.sketch("Holes");

        assert_eq!(panel.labels("▸").count(), 0);
        assert_eq!(panel.labels("▾").count(), 0);
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert_eq!(panel.labels("Left edge").count(), 0);
        panel.press(panel.icon_pos("Holes"));
        assert_eq!(panel.tab.active_sketch(), Some(holes));
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([holes]));
        assert_eq!(panel.tab.active_sketch(), Some(holes));
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([holes]));
        assert!(!panel.tab.changed());
        assert_eq!(panel.labels("Hole A").count(), 1);
        assert_eq!(panel.labels("Hole B").count(), 1);
        assert_eq!(panel.labels("Left edge").count(), 0);

        panel.press(panel.icon_pos("Hole A"));
        assert_eq!(panel.tab.active_sketch(), Some(holes));
        assert_eq!(panel.tab.selection.len(), 1);
        panel.click(panel.pos("Hole B"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selection.len(), 2);
        panel.click(panel.icon_pos("Hole B"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selection.len(), 1);
        panel.click(panel.pos("Hole B"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selection.len(), 2);

        panel.press(panel.control("Hole A", "👁"));
        let sketch = panel.tab.project.pages[0].sketch(holes).unwrap();
        assert!(
            !sketch
                .geometry
                .elements
                .iter()
                .find(|e| e.name == "Hole A")
                .unwrap()
                .visible
        );
        panel.press(panel.control("Holes", "👁"));
        assert!(!panel.tab.project.pages[0].sketch(holes).unwrap().visible);
        panel.press(panel.control("Holes", "·"));
        assert!(panel.tab.project.pages[0].sketch(holes).unwrap().locked);
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([holes]));
        let project = panel.tab.project.clone();
        panel.toggle(panel.pos("Holes"));
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
        assert_eq!(panel.tab.active_sketch(), Some(holes));
        assert_eq!(panel.tab.project, project);
    }

    #[test]
    fn disclosure_uses_the_current_tab_even_for_equal_sketch_ids() {
        let project = sketchanova_doc::Project::sample("Panel");
        let mut panel = Panel::new(project.clone());
        panel.toggle(panel.pos("Holes"));
        assert_eq!(panel.labels("Hole A").count(), 1);
        let first = std::mem::replace(&mut panel.tab, Tab::new(project));
        panel.refresh();
        assert_eq!(panel.labels("Hole A").count(), 0);
        panel.tab = first;
        panel.refresh();
        assert_eq!(panel.labels("Hole A").count(), 1);
    }

    #[test]
    fn a_group_preserves_child_disclosure_and_inherited_controls() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        let centre = panel.sketch("Centre lines");
        panel.tab.hover_sketch = Some(centre);
        let folder = panel.image("Reference").texture_id;
        panel.toggle(panel.pos("Centre lines"));
        let active = panel.tab.active_sketch();
        assert_eq!(panel.labels("Axis X").count(), 1);
        // The first click only selects the open group.
        panel.press(panel.icon_pos("Reference"));
        assert_eq!(panel.labels("Axis X").count(), 1);
        assert_eq!(panel.tab.active_sketch(), active);
        assert_eq!(panel.icon_tint("Axis X"), T.text_dim);
        // The sketch is hidden at first: it gets no highlight.
        panel.hover(egui::pos2(390.0, 590.0));
        assert_eq!(panel.box_fill("Centre lines"), T.panel);
        panel.toggle(panel.pos("Reference"));
        assert_eq!(panel.labels("Centre lines").count(), 0);
        assert_eq!(panel.image("Reference").texture_id, folder);
        assert!(panel.tab.expanded_sketches.contains(&centre));
        panel.toggle(panel.icon_pos("Reference"));
        assert_eq!(panel.labels("Axis X").count(), 1);

        let effective = |panel: &Panel| {
            let view = panel.tab.project.pages[0]
                .sketches()
                .into_iter()
                .find(|v| v.sketch.id == centre)
                .unwrap();
            (view.visible, view.locked)
        };
        assert_eq!(effective(&panel), (false, true));
        panel.press(panel.control("Reference", "–"));
        assert_ne!(panel.icon_tint("Axis X"), T.text_dim);
        panel.press(panel.control("Reference", "🔒"));
        assert_eq!(effective(&panel), (true, false));
        assert_eq!(panel.labels("Axis X").count(), 1);
        assert_eq!(panel.tab.active_sketch(), active);
        // Now the sketch is visible: its box has the highlight, and then the collapsed group.
        panel.hover(egui::pos2(390.0, 590.0));
        assert_eq!(panel.box_fill("Centre lines"), T.reference_fill);
        panel.toggle(panel.pos("Reference"));
        panel.hover(egui::pos2(390.0, 590.0));
        assert_eq!(panel.labels("Centre lines").count(), 0);
        // The group is selected: it keeps the selection fill and shows the reference edge.
        let rect = panel.row_box_rect("Reference");
        assert_eq!(panel.box_fill("Reference"), T.accent_soft);
        assert!(panel.output.shapes.iter().any(|e| matches!(&e.shape,
            egui::Shape::Rect(r) if r.stroke.color == T.reference_edge && r.rect == rect)));
    }

    #[test]
    fn only_a_sketch_name_can_choose_a_source_during_the_insert_tool() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.toggle(panel.pos("Outline"));
        panel.press(panel.pos("Holes"));
        let target = panel.sketch("Holes");
        let source = panel.sketch("Outline");
        let page = &panel.tab.project.pages[0];
        let page_id = page.id;
        let mut tool = crate::insert_tool::InsertTool::start(page, target).unwrap();
        tool.choosing = true;
        let refusal = tool.refused(page_id, target).unwrap().to_owned();
        panel.tool = Some(TreeTool::Insert(tool));
        panel.blocked = Some(ToolKind::Insert);
        panel.refresh();
        assert_eq!(panel.icon_tint("Holes"), T.text_dim.gamma_multiply(0.6));
        panel.hover(panel.icon_pos("Holes"));
        assert_eq!(panel.labels(&refusal).count(), 1);
        panel.hover(panel.icon_pos("Outline"));
        assert_eq!(panel.labels("Insert from this sketch").count(), 1);
        panel.press(panel.add_pos());
        panel.press(panel.control("Outline", "·"));
        panel.press(panel.icon_pos("Left edge"));
        panel.press(panel.icon_pos("Holes"));
        panel.press(panel.pos("Holes"));
        assert!(!panel.tab.changed());
        assert!(panel.tab.selection.is_empty());
        assert!(panel.tab.expanded_sketches.contains(&source));
        let chosen = |panel: &Panel| match panel.tool.as_ref().unwrap() {
            TreeTool::Insert(tool) => tool.chosen,
            TreeTool::Project(_) => unreachable!(),
        };
        assert_eq!(chosen(&panel), None);
        panel.press(panel.pos("Outline"));
        assert_eq!(chosen(&panel), Some((page_id, source)));
        assert_eq!(panel.icon_tint("Outline"), T.candidate);
        assert!(panel.is_open("Outline"));
        panel.press(panel.pos("Construction"));
        assert_eq!(panel.tab.active_sketch(), Some(target));
    }

    /// F-08 of the review: a key on a row while the tree is open for the pointer on the canvas.
    #[test]
    fn a_row_that_a_key_selects_stays_open() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.press(panel.pos("Holes"));
        let (target, outline) = (panel.sketch("Holes"), panel.sketch("Outline"));
        let page = &panel.tab.project.pages[0];
        let geometry = &page.sketch(outline).unwrap().geometry;
        let element = geometry.elements.iter().find(|e| e.name == "Top edge");
        let element = element.unwrap().id;
        let tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
        panel.tool = Some(TreeTool::Project(tool));
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        let body = panel.ctx.viewport(|v| {
            let mut row = v.prev_pass.widgets.get_layer(egui::LayerId::background());
            let rect = panel.row_box_rect("Outline");
            row.find(|w| w.sense.senses_click() && w.rect == rect)
                .map(|w| w.id)
        });
        panel.ctx.memory_mut(|m| m.request_focus(body.unwrap()));
        let reveal = |panel: &mut Panel, on: bool| {
            let Some(TreeTool::Project(tool)) = &mut panel.tool else {
                unreachable!()
            };
            tool.reveal = on.then_some(crate::project_tool::Hit {
                part: (outline, Ref::Element(element)),
                element,
            });
            panel.refresh();
        };
        reveal(&mut panel, true);
        assert_eq!(panel.labels("Top edge").count(), 1);
        reveal(&mut panel, false);
        assert_eq!(panel.labels("Top edge").count(), 0);

        reveal(&mut panel, true);
        for pressed in [true, false] {
            let key = egui::Event::Key {
                key: egui::Key::Space,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            panel.frame(vec![key], egui::Modifiers::NONE);
        }
        reveal(&mut panel, false);
        assert!(panel.is_open("Outline"));
    }

    /// Spec 024, FR-019 and FR-022.
    #[test]
    fn a_check_mark_removes_its_row_from_the_choice() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.press(panel.pos("Holes"));
        let target = panel.sketch("Holes");
        let page = &panel.tab.project.pages[0];
        let tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
        panel.tool = Some(TreeTool::Project(tool));
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        let tool = |panel: &Panel| match panel.tool.as_ref().unwrap() {
            TreeTool::Project(tool) => tool.clone(),
            TreeTool::Insert(_) => unreachable!(),
        };
        panel.press(panel.pos("Outline"));
        panel.refresh();
        assert_eq!(tool(&panel).picked.len(), 4);
        assert!(panel.is_open("Outline"));

        let y = panel.pos("Outline").y;
        let mark = panel.role_pos(Role::Current, Some(y)).unwrap();
        panel.hover(mark);
        assert!(panel.role_pos(Role::Close, Some(y)).is_some());
        assert_eq!(panel.labels(REMOVE).count(), 1);
        panel.press(mark);
        assert!(tool(&panel).picked.is_empty());
        assert!(panel.is_open("Outline"));
        // The grip has no function during the tool.
        panel.press(mark);
        assert!(tool(&panel).picked.is_empty());

        // F-03: a click on one of many selected rows does not close it.
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Construction"), egui::Modifiers::COMMAND);
        assert_eq!(tool(&panel).picked.len(), 6);
        panel.press(panel.pos("Outline"));
        assert_eq!(tool(&panel).picked.len(), 4);
        assert!(panel.is_open("Outline"));

        // F-09: after a removal with the keyboard, the row has the focus.
        panel.refresh();
        let ctx = panel.ctx.clone();
        let y = panel.pos("Outline").y;
        let grip = panel.role_pos(Role::Current, Some(y)).unwrap();
        panel.hover(grip);
        let mark = ctx.viewport(|v| v.interact_widgets.hovered.iter().next().copied());
        ctx.memory_mut(|m| m.request_focus(mark.unwrap()));
        panel.refresh();
        let space = |pressed| egui::Event::Key {
            key: egui::Key::Space,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        };
        panel.frame(vec![space(true)], egui::Modifiers::NONE);
        panel.frame(vec![space(false)], egui::Modifiers::NONE);
        panel.refresh();
        assert!(tool(&panel).picked.is_empty());
        let focus = ctx.memory(|m| m.focused());
        assert!(focus.is_some() && focus != mark);

        // The canvas gets the row under the pointer.
        let outline = panel.sketch("Outline");
        assert_eq!(tool(&panel).in_tree, Some(Item::Node(outline)));
        panel.hover(egui::pos2(590.0, 590.0));
        assert_eq!(tool(&panel).in_tree, None);
    }

    /// A row outside the visible area has no contents, but it must have the same height.
    #[test]
    fn the_contents_never_change_the_height_of_a_row() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.toggle(panel.pos("Outline"));
        let height = crate::scene_tree_icons::TARGET + 2.0 * BOX_PAD_Y;
        for row in ["Outline", "Top edge", "Holes"] {
            assert_eq!(panel.row_box_rect(row).height(), height, "{row}");
        }
    }

    /// Spec 024, Story 1: the clicks change only the choice of the tool.
    #[test]
    fn clicks_choose_geometry_for_the_project_tool() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.toggle(panel.pos("Outline"));
        panel.press(panel.pos("Holes"));
        let target = panel.sketch("Holes");
        let page = &panel.tab.project.pages[0];
        let tool = crate::project_tool::ProjectTool::start(page, target).unwrap();
        panel.tool = Some(TreeTool::Project(tool));
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        let before = (
            panel.tab.selection.clone(),
            panel.tab.selected_nodes.clone(),
        );
        let count = |panel: &Panel| match panel.tool.as_ref().unwrap() {
            TreeTool::Project(tool) => tool.picked.len(),
            TreeTool::Insert(_) => unreachable!(),
        };
        panel.press(panel.pos("Top edge"));
        panel.refresh();
        assert_eq!(count(&panel), 1);
        assert_eq!(panel.box_fill("Top edge"), T.candidate_fill);
        // The check mark is in the place of the grip.
        assert!(panel.role_pos(Role::Current, None).is_some());
        panel.click(panel.pos("Bottom edge"), egui::Modifiers::COMMAND);
        assert_eq!(count(&panel), 2);
        panel.click(panel.pos("Bottom edge"), egui::Modifiers::COMMAND);
        assert_eq!(count(&panel), 1);
        // The projected Left edge and the target are not candidates.
        panel.press(panel.pos("Left edge"));
        panel.press(panel.pos("Holes"));
        assert_eq!(count(&panel), 1);
        // A range goes across the closed Holes to a different sketch.
        panel.click(panel.pos("Construction"), egui::Modifiers::SHIFT);
        panel.refresh();
        assert!(count(&panel) >= 3, "{}", count(&panel));
        assert_eq!(panel.box_fill("Construction"), T.candidate_fill);
        // A click on a sketch chooses all candidates and opens it. The second click closes it.
        panel.press(panel.pos("Construction"));
        assert_eq!(count(&panel), 2);
        assert!(panel.is_open("Construction"));
        panel.press(panel.pos("Construction"));
        assert_eq!(count(&panel), 2);
        assert!(!panel.is_open("Construction"));

        // Story 3: the state of a parent, and the reason of a refused row.
        assert_eq!(panel.labels("1 of 4").count(), 0);
        panel.press(panel.pos("Top edge"));
        panel.refresh();
        assert_eq!(panel.labels("1 of 4").count(), 1);
        assert_ne!(panel.box_fill("Outline"), T.candidate_fill);
        assert_eq!(panel.boxes_with(T.accent_soft), 0);
        for (row, tip) in [
            ("Outline", "Project all geometry of this sketch"),
            ("Top edge", "Project this element"),
            ("Left edge", "Already projected into this sketch."),
            ("Holes", "This is the target of the projection."),
        ] {
            panel.hover(panel.icon_pos(row));
            assert_eq!(panel.labels(tip).count(), 1, "{row}");
            let refused = tip.starts_with("Already") || tip.starts_with("This");
            assert_eq!(panel.icon_tint(row) == refused_colour(), refused, "{row}");
        }

        assert_eq!(panel.tab.active_sketch(), Some(target));
        assert_eq!(
            (
                panel.tab.selection.clone(),
                panel.tab.selected_nodes.clone()
            ),
            before
        );
        assert!(!panel.tab.changed());
    }

    #[test]
    fn class_icons_keep_state_overrides() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        crate::theme::apply(&panel.ctx, &T);
        panel.refresh();
        panel.check_active("Outline", T.accent);
        assert_eq!(
            panel.icon_tint("Holes"),
            egui::Color32::from_rgb(255, 189, 133)
        );
        panel.toggle(panel.pos("Holes"));
        let circle = Role::Circle.texture(&panel.ctx).unwrap();
        assert_eq!(panel.image("Hole A").texture_id, circle.id());
        panel.press(panel.icon_pos("Hole A"));
        // The element is selected, thus its sketch is not (spec 021, FR-004).
        panel.check_active("Holes", T.accent);
        assert_eq!(panel.name_colour("Hole A"), T.text);
        assert_eq!(
            panel.icon_tint("Hole A"),
            egui::Color32::from_rgb(0xd2, 0xf2, 0x4a)
        );
        panel.press(panel.control("Holes", "👁"));
        panel.press(panel.control("Holes", "·"));
        assert_eq!(panel.icon_tint("Hole A"), T.text_dim);
        assert_eq!(panel.image("Hole A").texture_id, circle.id());
    }

    #[test]
    fn counts_follow_sketch_edits_and_a_new_sketch_starts_closed() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let outline = panel.sketch("Outline");
        let holes = panel.sketch("Holes");
        let count = panel.tab.project.pages[0]
            .sketch(outline)
            .unwrap()
            .geometry
            .elements
            .len();
        panel.control("Outline", &count.to_string());
        panel.control("Holes", "4");
        let add_line = |panel: &mut Panel, y, name: &str| {
            let sketchanova_doc::Project { pages, ids, .. } = &mut panel.tab.project;
            let sketch = pages[0].sketch_mut(outline).unwrap();
            let id = sketch
                .geometry
                .add_line(
                    ids,
                    sketchanova_geom::Point::new(0.0, y),
                    sketchanova_geom::Point::new(10.0, y),
                )
                .unwrap();
            sketch.geometry.element_mut(id).unwrap().name = name.into();
            panel.refresh();
        };

        let first = "First added line";
        add_line(&mut panel, 40.0, first);
        panel.control("Outline", &(count + 1).to_string());
        assert_eq!(panel.labels(first).count(), 0);
        panel.toggle(panel.pos("Outline"));
        assert_eq!(panel.labels(first).count(), 1);
        let second = "Second added line";
        add_line(&mut panel, 50.0, second);
        assert_eq!(panel.labels(second).count(), 1);
        panel.toggle(panel.pos("Outline"));
        panel.control("Outline", &(count + 2).to_string());
        panel.toggle(panel.pos("Outline"));
        panel.control("Holes", "4");
        assert_eq!(panel.labels("Hole A").count(), 0);
        // All eyes are in one column (spec 020, FR-007).
        assert_eq!(
            panel.control(second, "👁").x,
            panel.control("Outline", "👁").x
        );
        assert_eq!(panel.row_inset(second), 16.0);
        assert!(panel.pos("Holes").y < panel.pos("Outline").y);

        let previous_count = panel.tab.project.pages[0].sketches().len();
        panel.press(panel.add_pos());
        let new_name = format!("Sketch {}", previous_count + 1);
        panel.control(&new_name, "0");
        assert_eq!(panel.labels("▸").count(), 0);
        assert_eq!(panel.labels("▾").count(), 0);
        assert!(
            !panel
                .tab
                .expanded_sketches
                .contains(&panel.sketch(&new_name))
        );
        assert_eq!(
            panel.tab.project.pages[0].sketches().len(),
            previous_count + 1
        );
        assert_eq!(panel.tab.active_sketch(), Some(outline));
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([outline]));
        assert!(!panel.tab.expanded_sketches.contains(&holes));
    }

    /// The counts are in one column at the right end, also with a long name (spec 017, FR-012).
    #[test]
    fn counts_are_at_the_right_end_of_the_row() {
        let mut project = sketchanova_doc::Project::sample("Panel");
        let id = project.pages[0].sketches()[0].sketch.id;
        project.pages[0].sketch_mut(id).unwrap().name = "A very long sketch name ".repeat(4);
        let mut panel = Panel::new(project);
        panel.width = 248.0;
        panel.refresh();
        let rights: Vec<_> = ["5", "4", "2"]
            .into_iter()
            .flat_map(|count| panel.labels(count))
            .map(|text| text.pos.x + text.galley.size().x)
            .collect();
        assert_eq!(rights.len(), 3);
        for right in &rights {
            assert!((rights[0] - right).abs() < 0.01, "{right}");
        }
        // The count is directly before the eye, and the eye is inside the narrow row.
        for name in ["Outline", "Holes", "Construction"] {
            let Some(row) = panel.labels(name).next().map(|_| panel.row_box_rect(name)) else {
                continue;
            };
            let eye = panel.role_pos(Role::Show, Some(row.center().y)).unwrap();
            assert!(eye.x > rights[0] && eye.x + 8.0 < row.right(), "{name}");
        }
        // The count is text: no box in the row has a control edge (spec 020, FR-011).
        assert!(!panel.output.shapes.iter().any(|s| matches!(&s.shape,
            egui::Shape::Rect(r) if r.stroke.color == T.border_control)));
    }

    #[test]
    fn a_group_holds_sketches_in_nested_groups() {
        let mut ids = Ids::default();
        let inner = Sketch::new(&mut ids, "inner");
        let outer = Sketch::new(&mut ids, "outer");
        let nodes = vec![
            TreeNode::Sketch(outer.clone()),
            TreeNode::Group(Group {
                id: ids.fresh(),
                name: "g".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Group(Group {
                    id: ids.fresh(),
                    name: "h".into(),
                    visible: true,
                    locked: false,
                    children: vec![TreeNode::Sketch(inner.clone())],
                })],
            }),
        ];
        assert!(holds(&nodes, inner.id));
        assert!(holds(&nodes, outer.id));
        let TreeNode::Group(g) = &nodes[1] else {
            unreachable!()
        };
        assert!(holds(&g.children, inner.id));
        assert!(!holds(&g.children, outer.id));
    }

    #[test]
    fn box_containers_span_full_width_with_depth_borders_and_zero_chevrons() {
        let mut project = sketchanova_doc::Project::new("Depths");
        let page = &mut project.pages[0];
        let root_sketch_id = page.sketches()[0].sketch.id;
        page.sketch_mut(root_sketch_id).unwrap().name = "Root Sketch".into();
        let root_line = page
            .sketch_mut(root_sketch_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                sketchanova_geom::Point::new(0.0, 0.0),
                sketchanova_geom::Point::new(5.0, 0.0),
            )
            .unwrap();
        page.sketch_mut(root_sketch_id)
            .unwrap()
            .geometry
            .element_mut(root_line)
            .unwrap()
            .name = "Root Geom".into();

        let mut deep_sketch = Sketch::new(&mut project.ids, "Depth 3 Sketch");
        let deep_line = deep_sketch
            .geometry
            .add_line(
                &mut project.ids,
                sketchanova_geom::Point::new(0.0, 2.0),
                sketchanova_geom::Point::new(5.0, 2.0),
            )
            .unwrap();
        deep_sketch.geometry.element_mut(deep_line).unwrap().name = "Depth 4 Geom".into();
        let deep_sketch_id = deep_sketch.id;

        let g2 = Group {
            id: project.ids.fresh(),
            name: "Group D2".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Sketch(deep_sketch)],
        };
        let g1 = Group {
            id: project.ids.fresh(),
            name: "Group D1".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Group(g2)],
        };
        let g0 = Group {
            id: project.ids.fresh(),
            name: "Group D0".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Group(g1)],
        };
        page.layers.push(TreeNode::Group(g0));

        let mut panel = Panel::new(project);
        panel.tab.expanded_sketches.insert(root_sketch_id);
        panel.tab.expanded_sketches.insert(deep_sketch_id);
        panel.refresh();

        assert_eq!(panel.labels("▸").count(), 0);
        assert_eq!(panel.labels("▾").count(), 0);

        let rows = [
            ("Group D0", 4.0_f32),
            ("Group D1", 16.0),
            ("Group D2", 28.0),
            ("Depth 3 Sketch", 40.0),
            ("Depth 4 Geom", 52.0),
            ("Root Sketch", 4.0),
            ("Root Geom", 16.0),
        ];
        let first_box = panel.row_box_rect("Group D0");
        assert!(first_box.width() > 340.0);
        let left = panel.panel_left();
        for (label, expected_left) in rows {
            let rect = panel.row_box_rect(label);
            assert_eq!(rect.left() - left, expected_left, "{label} inset");
            assert!(
                (rect.right() - first_box.right()).abs() < 0.01,
                "{label} right mismatch"
            );
        }
    }

    #[test]
    fn collapsed_group_bottom_border_scales_with_direct_children_up_to_cap() {
        let mut project = sketchanova_doc::Project::new("Collapsed");
        let page = &mut project.pages[0];
        let root_sketch = page.sketches()[0].sketch.id;
        for i in 0..4 {
            page.sketch_mut(root_sketch)
                .unwrap()
                .geometry
                .add_line(
                    &mut project.ids,
                    sketchanova_geom::Point::new(0.0, f64::from(i)),
                    sketchanova_geom::Point::new(10.0, f64::from(i)),
                )
                .unwrap();
        }

        let mut group_ids = Vec::new();
        for (name, count, add_nested) in [
            ("Empty Group", 0usize, false),
            ("One Child", 1, true),
            ("Three Children", 3, false),
            ("Eight Children", 8, false),
            ("Ten Children", 10, false),
        ] {
            let mut children = Vec::new();
            for index in 0..count {
                if add_nested && index == 0 {
                    // Deeper grandchildren must not add to the outer group's direct child count.
                    let nested_children = (0..5)
                        .map(|n| {
                            TreeNode::Sketch(Sketch::new(&mut project.ids, format!("Sub {n}")))
                        })
                        .collect();
                    children.push(TreeNode::Group(Group {
                        id: project.ids.fresh(),
                        name: "Nested".into(),
                        visible: true,
                        locked: false,
                        children: nested_children,
                    }));
                } else {
                    children.push(TreeNode::Sketch(Sketch::new(
                        &mut project.ids,
                        format!("{name} {index}"),
                    )));
                }
            }
            let gid = project.ids.fresh();
            group_ids.push((name, gid));
            page.layers.push(TreeNode::Group(Group {
                id: gid,
                name: name.into(),
                visible: true,
                locked: false,
                children,
            }));
        }

        let mut panel = Panel::new(project);
        for (_, gid) in &group_ids {
            panel.tab.closed_groups.insert(*gid);
        }
        panel.refresh();

        // A collapsed group has no bottom bar: every row has the height of an empty group.
        let height = panel.row_box_rect("Empty Group").height();
        for name in [
            "One Child",
            "Three Children",
            "Eight Children",
            "Ten Children",
        ] {
            assert_eq!(panel.row_box_rect(name).height(), height, "{name}");
        }
        assert_eq!(panel.row_box_rect("Sketch 1").height(), height);
        // The row shows the child count.
        panel.control("Ten Children", "10");

        // The lower edge of the box is a part of the body: a click selects and opens the group.
        let lower = egui::pos2(
            panel.row_box_rect("Three Children").center().x,
            panel.row_box_rect("Three Children").bottom() - 1.0,
        );
        panel.press(lower);
        assert!(!panel.tab.closed_groups.contains(&group_ids[2].1));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([group_ids[2].1]));
        // An empty group only becomes selected (spec 020, FR-014).
        panel.press(panel.pos("Empty Group"));
        assert!(panel.tab.closed_groups.contains(&group_ids[0].1));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([group_ids[0].1]));
    }

    #[test]
    fn open_sketch_lists_geometry_in_reverse_order_and_grab_area_enforces_locks() {
        let mut project = sketchanova_doc::Project::new("Order");
        let page = &mut project.pages[0];
        let sketch_id = page.sketches()[0].sketch.id;
        page.sketch_mut(sketch_id).unwrap().name = "Sketch A".into();
        for (i, name) in ["Back", "Middle", "Front"].into_iter().enumerate() {
            let y = i as f64 * 5.0;
            let elem = page
                .sketch_mut(sketch_id)
                .unwrap()
                .geometry
                .add_line(
                    &mut project.ids,
                    sketchanova_geom::Point::new(0.0, y),
                    sketchanova_geom::Point::new(10.0, y),
                )
                .unwrap();
            page.sketch_mut(sketch_id)
                .unwrap()
                .geometry
                .element_mut(elem)
                .unwrap()
                .name = name.into();
        }
        let second = Sketch::new(&mut project.ids, "Sketch B");
        page.layers.push(TreeNode::Sketch(second));

        let mut panel = Panel::new(project);
        // Clicking the grab area must not activate or toggle disclosure.
        panel.press(panel.grab_pos("Sketch B"));
        assert_eq!(panel.tab.active_sketch(), Some(sketch_id));
        assert!(panel.tab.expanded_sketches.is_empty());

        panel.toggle(panel.pos("Sketch A"));
        assert!(panel.pos("Front").y < panel.pos("Middle").y);
        assert!(panel.pos("Middle").y < panel.pos("Back").y);

        // Hovering an enabled grab area shows the Grab cursor.
        panel.hover(panel.grab_pos("Front"));
        assert_eq!(
            panel.output.platform_output.cursor_icon,
            egui::CursorIcon::Grab
        );

        // Locking the sketch keeps the sketch grab area enabled and locks geometry grab areas.
        panel.press(panel.control("Sketch A", "·"));
        panel.hover(panel.grab_pos("Sketch A"));
        assert_eq!(
            panel.output.platform_output.cursor_icon,
            egui::CursorIcon::Grab
        );
        panel.hover(panel.grab_pos("Front"));
        assert_eq!(panel.labels(LOCKED_SKETCH_TIP).count(), 1);

        // An active tree tool disables all grab areas with the active-tool tooltip.
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        panel.hover(panel.grab_pos("Sketch A"));
        assert_eq!(panel.labels("Stop the active tool first.").count(), 1);
    }

    #[test]
    fn group_drag_moves_subtrees_respects_depth_x_cycles_escape_and_guards() {
        let mut project = sketchanova_doc::Project::new("Group Drag");
        let page = &mut project.pages[0];
        let base_id = page.sketches()[0].sketch.id;
        page.sketch_mut(base_id).unwrap().name = "Base".into();
        let leaf = Sketch::new(&mut project.ids, "Leaf");
        let inner_id = project.ids.fresh();
        let group_a_id = project.ids.fresh();
        let group_b_id = project.ids.fresh();
        page.layers.extend([
            TreeNode::Group(Group {
                id: group_b_id,
                name: "Group B".into(),
                visible: true,
                locked: false,
                children: Vec::new(),
            }),
            TreeNode::Group(Group {
                id: group_a_id,
                name: "Group A".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Group(Group {
                    id: inner_id,
                    name: "Inner".into(),
                    visible: true,
                    locked: false,
                    children: vec![TreeNode::Sketch(leaf)],
                })],
            }),
        ]);

        let mut panel = Panel::new(project);
        // Collapse Inner and verify it moves with its entire subtree without expanding.
        panel.toggle(panel.pos("Inner"));
        assert_eq!(panel.labels("Leaf").count(), 0);
        // Select Base first; starting a grab drag must clear multi-sketch selection.
        panel.tab.selected_nodes.insert(base_id);

        // Self-drop refusal: hovering over Inner itself shows no preview bar.
        let inner_grab = panel.grab_pos("Inner");
        let inner_center = panel.row_box_rect("Inner").center();
        panel.drag_start(inner_grab);
        // A press on the grip keeps the selection. An actual move clears it.
        assert!(!panel.tab.selected_nodes.is_empty());
        assert_eq!(
            panel.output.platform_output.cursor_icon,
            egui::CursorIcon::Grabbing
        );
        panel.drag_move(inner_center);
        assert!(panel.tab.selected_nodes.is_empty());
        assert_eq!(panel.preview_bar(), None);

        // Esc cancels the active drag with zero changes and does not restart while held.
        let before_esc = panel.tab.project.clone();
        let top_of_group_a = egui::pos2(
            panel.row_box_rect("Group A").center().x,
            panel.row_box_rect("Group A").top() + 1.0,
        );
        panel.drag_move(top_of_group_a);
        assert!(panel.preview_bar().is_some());
        panel.press_escape();
        assert!(panel.tab.tree_drag.is_none());
        assert_eq!(panel.preview_bar(), None);
        panel.drag_end(top_of_group_a);
        assert_eq!(panel.tab.project, before_esc);
        assert!(!panel.tab.changed());

        // Drag Inner to the top of the page root (above Group A).
        panel.drag_start(panel.grab_pos("Inner"));
        let root_top = egui::pos2(
            panel.panel_left() + 8.0,
            panel.row_box_rect("Group A").top() + 1.0,
        );
        panel.drag_move(root_top);
        let bar = panel.preview_bar().unwrap();
        assert!((bar.left() - (panel.panel_left() + ROOT_INSET)).abs() < 0.01);
        panel.drag_end(root_top);
        assert_eq!(panel.row_inset("Inner"), 4.0);
        assert!(panel.pos("Inner").y < panel.pos("Group A").y);
        // Group A stays as an empty group.
        assert_eq!(panel.labels("Group A").count(), 1);
        // Expand Inner to confirm its Leaf child moved with it.
        panel.toggle(panel.pos("Inner"));
        assert_eq!(panel.labels("Leaf").count(), 1);
        assert_eq!(panel.row_inset("Leaf"), 16.0);

        // Drag Inner into empty Group B (middle zone).
        let group_b_center = panel.row_box_rect("Group B").center();
        panel.drag_start(panel.grab_pos("Inner"));
        panel.drag_move(group_b_center);
        let bar = panel.preview_bar().unwrap();
        let expected_left = panel.panel_left() + left_inset(1);
        assert!((bar.left() - expected_left).abs() < 0.01);
        panel.drag_end(group_b_center);
        assert_eq!(panel.row_inset("Inner"), 16.0);
        assert_eq!(panel.row_inset("Leaf"), 28.0);

        // Descendant cycle refusal: dragging Group B over its descendant Inner shows no preview.
        let inner_mid = panel.row_box_rect("Inner").center();
        panel.drag_start(panel.grab_pos("Group B"));
        panel.drag_move(inner_mid);
        assert_eq!(panel.preview_bar(), None);
        let before_cycle = panel.tab.project.clone();
        panel.drag_end(inner_mid);
        assert_eq!(panel.tab.project, before_cycle);

        // Horizontal depth X selection at the bottom of open Group B:
        // Move Group A to the bottom of Leaf with leftward X -> root (depth 0),
        // vs rightward X -> inside Inner (depth 2).
        let leaf_bottom = panel.row_box_rect("Leaf").bottom() - 1.0;
        let panel_left = panel.panel_left();
        let grip = panel.grab_pos("Group A");
        panel.drag_start(grip);
        // A vertical drag keeps the root depth, also with a small horizontal movement.
        panel.drag_move(egui::pos2(grip.x + DEPTH_STEP - 1.0, leaf_bottom));
        let root_bar = panel.preview_bar().unwrap();
        assert!((root_bar.left() - (panel_left + ROOT_INSET)).abs() < 0.01);
        let deep = egui::pos2(grip.x + 2.0 * DEPTH_STEP + 1.0, leaf_bottom);
        panel.drag_move(deep);
        let deep_bar = panel.preview_bar().unwrap();
        assert!((deep_bar.left() - (panel_left + left_inset(2))).abs() < 0.01);
        panel.drag_end(deep);
        assert_eq!(panel.row_inset("Group A"), 28.0);

        // Active tree tool disables grab areas and refuses drag start.
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        let before_locked = panel.tab.project.clone();
        panel.drag_start(panel.grab_pos("Group A"));
        assert!(panel.tab.tree_drag.is_none());
        panel.drag_end(panel.row_box_rect("Base").center());
        assert_eq!(panel.tab.project, before_locked);
    }

    #[test]
    fn tree_drag_enters_collapsed_group_extracts_to_root_and_survives_drift() {
        use sketchanova_sketch::Ref;

        let mut project = sketchanova_doc::Project::new("Sketch Drag");
        let page = &mut project.pages[0];
        let source_id = page.sketches()[0].sketch.id;
        page.sketch_mut(source_id).unwrap().name = "Source".into();
        let line_id = page
            .sketch_mut(source_id)
            .unwrap()
            .geometry
            .add_line(
                &mut project.ids,
                sketchanova_geom::Point::new(0.0, 0.0),
                sketchanova_geom::Point::new(10.0, 0.0),
            )
            .unwrap();
        let target = Sketch::new(&mut project.ids, "Target");
        let target_id = target.id;
        let group_child = Sketch::new(&mut project.ids, "Inside");
        let group_id = project.ids.fresh();
        page.layers.extend([
            TreeNode::Sketch(target),
            TreeNode::Group(Group {
                id: group_id,
                name: "Closed Group".into(),
                visible: true,
                locked: false,
                children: vec![TreeNode::Sketch(group_child)],
            }),
        ]);
        page.project(
            &mut project.ids,
            target_id,
            source_id,
            Ref::Element(line_id),
        )
        .unwrap();

        let mut panel = Panel::new(project);
        // Active sketch starts as fallback default (first sketch = Source) with empty active_sketches.
        assert!(panel.tab.active_sketches.is_empty());
        assert_eq!(panel.tab.active_sketch(), Some(source_id));

        panel.toggle(panel.pos("Closed Group"));

        // Drag Source into Closed Group (middle zone) while drifting horizontally past panel edge.
        let group_y = panel.row_box_rect("Closed Group").center().y;
        panel.drag_start(panel.grab_pos("Source"));
        let drifted = egui::pos2(550.0, group_y);
        panel.drag_move(drifted);
        assert!(panel.preview_bar().is_some());
        panel.drag_end(drifted);

        // The collapsed group counts both children at once.
        panel.control("Closed Group", "2");
        // Fallback active sketch (Source) stays active even though root order changed.
        assert_eq!(panel.tab.active_sketch(), Some(source_id));
        panel.tab.project.pages[0].refresh_projections();
        assert!(
            panel.tab.project.pages[0]
                .sketch(target_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );

        // Open Closed Group and extract Source to the very top of the page root.
        panel.toggle(panel.pos("Closed Group"));
        assert_eq!(panel.row_inset("Source"), 16.0);
        let top_y = panel.row_box_rect("Closed Group").top() + 1.0;
        let drop_top = egui::pos2(panel.panel_left() + 6.0, top_y);
        panel.drag_start(panel.grab_pos("Source"));
        panel.drag_move(drop_top);
        panel.drag_end(drop_top);

        assert_eq!(panel.row_inset("Source"), 4.0);
        assert!(panel.pos("Source").y < panel.pos("Closed Group").y);
        assert_eq!(panel.tab.active_sketch(), Some(source_id));
        panel.tab.project.pages[0].refresh_projections();
        assert!(
            panel.tab.project.pages[0]
                .sketch(target_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );
        panel.tab.project.validate().unwrap();
    }

    #[test]
    fn flange_selection_moves_to_a_closed_sketch_in_a_group() {
        fn circles(page: &sketchanova_doc::Page) -> Vec<String> {
            let svg = sketchanova_io::svg::to_svg(page, &Default::default(), |_| {});
            let mut rows: Vec<_> = svg
                .lines()
                .filter(|row| row.starts_with("<circle "))
                .map(str::to_owned)
                .collect();
            rows.sort();
            rows
        }

        for selected in [true, false] {
            let project = sketchanova_io::from_json(crate::FLANGE_SAMPLE)
                .unwrap()
                .project;
            let mut panel = Panel::new(project);
            panel.toggle(panel.pos("Profile"));
            panel.press(panel.pos("Shaft"));
            panel.click(panel.pos("Bore"), egui::Modifiers::COMMAND);
            panel.tab.record().unwrap();
            let before = panel.tab.project.clone();
            let shapes = circles(&before.pages[0]);
            assert_eq!(shapes.len(), 9);
            let name = if selected { "Bore" } else { "Outer edge" };
            panel.drag_start(panel.grab_pos(name));
            panel.drag_move(panel.pos("Guide"));
            assert!(panel.tab.tree_drag.as_ref().unwrap().target.is_none());
            panel.drag_move(panel.pos("Holes"));
            assert!(!panel.is_open("Holes"));
            assert!(matches!(
                panel.tab.tree_drag.as_ref().unwrap().target,
                Some(DropTarget::Geometry {
                    highlight: Some(_),
                    ..
                })
            ));
            // The highlight must leave the name and the controls visible.
            let name = panel.pos("Holes");
            assert!(
                panel
                    .output
                    .shapes
                    .iter()
                    .any(|entry| matches!(&entry.shape,
                egui::Shape::Rect(r) if r.rect.contains(name) && r.rect.width() > 200.0
                    && r.fill.a() > 0 && r.fill.a() < 128))
            );
            panel.drag_end(panel.pos("Holes"));
            assert!(panel.is_open("Holes"));
            let active = panel.tab.active_sketch().unwrap();
            assert_eq!(
                panel.tab.project.pages[0].sketch(active).unwrap().name,
                "Holes"
            );
            assert!(panel.tab.selection.iter().all(|r| r.sketch == active));
            if selected {
                assert_eq!(panel.elements(), ["Shaft", "Bore"]);
            } else {
                assert_eq!(panel.elements(), ["Outer edge"]);
            }
            assert_eq!(panel.tab.step_name, Some("Move"));
            panel.tab.project.validate().unwrap();
            assert_eq!(circles(&panel.tab.project.pages[0]), shapes);
            let text = sketchanova_io::to_json(&panel.tab.project).unwrap();
            assert_eq!(
                sketchanova_io::from_json(&text).unwrap().project,
                panel.tab.project
            );
            panel.tab.record().unwrap();
            panel.tab.step(false).unwrap();
            assert!(sketchanova_engine::same_content(
                &panel.tab.project,
                &before
            ));
        }
    }

    #[test]
    fn a_drag_to_an_empty_hidden_sketch_and_a_refused_selection() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let mut target = Sketch::new(&mut p.ids, "Empty");
        let id = target.id;
        target.visible = false;
        p.pages[0].layers.push(TreeNode::Sketch(target));
        let source = p.pages[0].sketches()[0].sketch.id;
        let g = &mut p.pages[0].sketch_mut(source).unwrap().geometry;
        g.elements[1].locked = true;
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        panel.press(panel.pos("Bottom edge"));
        panel.click(panel.pos("Right edge"), egui::Modifiers::COMMAND);
        let before = panel.tab.project.clone();
        let selection = panel.tab.selection.clone();
        let active = panel.tab.active_sketch();
        panel.drag_start(panel.grab_pos("Bottom edge"));
        panel.drag_end(panel.pos("Empty"));
        assert_eq!(panel.tab.project, before);
        assert_eq!(panel.tab.selection, selection);
        assert_eq!(panel.tab.active_sketch(), active);
        assert!(panel.notice.as_deref().unwrap().contains("locked"));
        panel.drag_start(panel.grab_pos("Top edge"));
        panel.drag_end(panel.pos("Empty"));
        assert_eq!(panel.elements(), ["Top edge"]);
        assert_eq!(panel.tab.active_sketch(), Some(id));
        assert!(panel.is_open("Empty"));
        assert!(!panel.tab.project.pages[0].sketch(id).unwrap().visible);
    }

    #[test]
    fn a_closed_profile_accepts_the_front_element_only_when_unlocked() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let s = p.pages[0].sketches()[1].sketch.id;
        let g = &mut p.pages[0].sketch_mut(s).unwrap().geometry;
        let rows = g.rows();
        let (id, _) = g.create_profile(&mut p.ids, &rows[..2]).unwrap();
        let ring = g.element_mut(id).unwrap();
        ring.name = "Ring".into();
        ring.locked = true;
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Holes"));
        panel.drag_start(panel.grab_pos("Hole C"));
        panel.drag_move(panel.pos("Ring"));
        assert!(panel.tab.tree_drag.as_ref().unwrap().target.is_none());
        panel.drag_end(panel.pos("Ring"));
        assert!(panel.notice.as_deref().unwrap().contains("locked"));
        panel.tab.project.pages[0]
            .sketch_mut(s)
            .unwrap()
            .geometry
            .element_mut(id)
            .unwrap()
            .locked = false;
        panel.refresh();
        panel.drag_start(panel.grab_pos("Hole C"));
        panel.drag_move(panel.pos("Ring"));
        assert!(matches!(
            panel.tab.tree_drag.as_ref().unwrap().target,
            Some(DropTarget::Geometry {
                highlight: Some(_),
                ..
            })
        ));
        panel.drag_end(panel.pos("Ring"));
        assert_eq!(
            panel.tab.project.pages[0]
                .sketch(s)
                .unwrap()
                .geometry
                .profile_rows(id)
                .unwrap(),
            rows[..3]
        );
    }

    fn profile_panel() -> Panel {
        use sketchanova_geom::Point;
        let mut p = sketchanova_doc::Project::new("Rows");
        let s = p.pages[0].sketches()[0].sketch.id;
        let g = &mut p.pages[0].sketch_mut(s).unwrap().geometry;
        for (x, name) in [(0., "Back"), (20., "Middle"), (40., "Front")] {
            let members = [1., 2., 3.].map(|r| {
                let id = g.add_circle(&mut p.ids, Point::new(x, 0.), r).unwrap();
                g.element_mut(id).unwrap().name = format!("{name} {r}");
                id
            });
            let (id, _) = g.create_profile(&mut p.ids, &members).unwrap();
            g.element_mut(id).unwrap().name = name.into();
        }
        let line = g
            .add_line(&mut p.ids, Point::default(), Point::new(1., 1.))
            .unwrap();
        g.element_mut(line).unwrap().name = "Edge".into();
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Sketch 1"));
        panel
    }

    fn drop_beside_middle(panel: &mut Panel, from: &str, to: egui::Pos2, above: bool) {
        let header = panel.row_box_rect("Middle");
        let bottom = if panel.is_open("Middle") {
            panel.row_box_rect("Middle 1").bottom()
        } else {
            header.bottom()
        };
        panel.drag_start(panel.grab_pos(from));
        panel.drag_move(to);
        let bar = panel.preview_bar().unwrap();
        let y = if above { header.top() } else { bottom };
        assert!((bar.center().y - y).abs() < 0.01);
        assert!((bar.left() - header.left()).abs() < 0.01);
        panel.drag_end(to);
        assert!(panel.notice.is_none() && panel.modal.is_none());
        assert_eq!(panel.pos(from).y < panel.pos("Middle").y, above);
    }

    #[test]
    fn composed_profile_moves_beside_both_halves_of_a_closed_profile() {
        for (from, above) in [("Back", true), ("Front", false)] {
            let mut panel = profile_panel();
            let header = panel.row_box_rect("Middle");
            let offset = header.height() * if above { -0.1 } else { 0.1 };
            let to = header.center() + egui::vec2(0., offset);
            drop_beside_middle(&mut panel, from, to, above);
        }
    }

    #[test]
    fn composed_profile_uses_the_full_height_of_an_open_profile() {
        for (from, child, above) in [("Back", "Middle 3", true), ("Front", "Middle 1", false)] {
            let mut panel = profile_panel();
            panel.toggle(panel.pos("Middle"));
            let to = panel.pos(child);
            drop_beside_middle(&mut panel, from, to, above);
        }
    }

    #[test]
    fn composed_profile_on_itself_has_no_effect_or_notice() {
        for locked_member in [false, true] {
            let mut panel = profile_panel();
            if locked_member {
                panel.toggle(panel.pos("Middle"));
                let y = panel.pos("Middle 1").y;
                panel.press(panel.role_pos(Role::Unlock, Some(y)).unwrap());
                assert!(panel.role_pos(Role::Lock, Some(y)).is_some());
            }
            let before = panel.tab.project.clone();
            let selection = panel.tab.selection.clone();
            let nodes = panel.tab.selected_nodes.clone();
            panel.drag_start(panel.grab_pos("Middle"));
            panel.drag_end(panel.row_box_rect("Middle").center());
            assert_eq!(panel.tab.project, before);
            assert_eq!(panel.tab.selection, selection);
            assert_eq!(panel.tab.selected_nodes, nodes);
            assert!(panel.notice.is_none() && panel.modal.is_none());
            assert!(panel.tab.step_name.is_none());
        }
    }

    #[test]
    fn an_unselected_line_can_still_enter_a_profile() {
        let mut panel = profile_panel();
        panel.press(panel.pos("Back"));
        panel.drag_start(panel.grab_pos("Edge"));
        let to = panel.row_box_rect("Middle").center();
        panel.drag_move(to);
        assert!(matches!(
            panel.tab.tree_drag.as_ref().unwrap().target,
            Some(DropTarget::Geometry {
                highlight: Some(_),
                ..
            })
        ));
        panel.drag_end(to);
        assert_eq!(panel.elements(), ["Edge"]);
        panel.toggle(panel.pos("Middle"));
        assert!(panel.pos("Edge").y > panel.pos("Middle").y);
        assert!(panel.pos("Edge").y < panel.pos("Middle 3").y);
    }

    #[test]
    fn composed_profile_in_the_selection_limits_the_drop_of_a_line() {
        let mut panel = profile_panel();
        panel.press(panel.pos("Back"));
        panel.click(panel.pos("Edge"), egui::Modifiers::COMMAND);
        let to = panel.row_box_rect("Middle").center();
        drop_beside_middle(&mut panel, "Edge", to, false);
        assert_eq!(panel.elements(), ["Back", "Edge"]);
        assert!(panel.pos("Back").y > panel.pos("Edge").y);
    }

    #[test]
    fn a_move_that_exceeds_the_id_limit_hides_the_rule_number() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        p.ids.next = u64::MAX - (1 << 32);
        p.validate().unwrap();
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        let before = panel.tab.project.clone();
        panel.drag_start(panel.grab_pos("Bottom edge"));
        panel.drag_end(panel.pos("Holes"));
        assert_eq!(panel.tab.project, before);
        assert_eq!(
            panel.notice.as_deref(),
            Some("The change is not possible: the next id is too large.")
        );
    }

    #[test]
    fn a_late_refusal_keeps_the_selection_and_active_sketch() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let s = p.pages[0].sketches()[0].sketch.id;
        let g = &mut p.pages[0].sketch_mut(s).unwrap().geometry;
        let point = g
            .add_point(&mut p.ids, sketchanova_geom::Point::default())
            .unwrap();
        g.add_element(
            &mut p.ids,
            "Dot",
            sketchanova_doc::Shape::Point { p: point },
        )
        .unwrap();
        let t = p.pages[0].sketches()[1].sketch.id;
        let g = &mut p.pages[0].sketch_mut(t).unwrap().geometry;
        let (ring, _) = g.create_profile(&mut p.ids, &g.rows()[..2]).unwrap();
        g.element_mut(ring).unwrap().name = "Ring".into();
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        panel.toggle(panel.pos("Holes"));
        panel.press(panel.pos("Hole C"));
        let before = panel.tab.project.clone();
        let active = panel.tab.active_sketch();
        panel.drag_start(panel.grab_pos("Dot"));
        panel.drag_end(panel.pos("Ring"));
        assert!(panel.notice.as_deref().unwrap().contains("only lines"));
        assert_eq!(panel.tab.project, before);
        assert_eq!(panel.elements(), ["Hole C"]);
        assert_eq!(panel.tab.active_sketch(), active);
        assert!(panel.modal.is_none());
    }

    #[test]
    fn the_lower_quarter_of_the_profile_header_depends_on_the_open_state() {
        for open in [false, true] {
            let mut panel = profile_panel();
            if open {
                panel.toggle(panel.pos("Middle"));
            }
            let header = panel.row_box_rect("Middle");
            let to = egui::pos2(header.center().x, header.bottom() - 1.);
            panel.drag_start(panel.grab_pos("Edge"));
            panel.drag_move(to);
            let bar = panel.preview_bar().unwrap();
            assert!((bar.center().y - header.bottom()).abs() < 0.01);
            assert_eq!(bar.left() > header.left(), open);
            panel.drag_end(to);
            assert!(panel.notice.is_none());
            assert_eq!(panel.row_inset("Edge") > panel.row_inset("Middle"), open);
            assert!(panel.pos("Edge").y > panel.pos("Middle").y);
            if open {
                assert!(panel.pos("Edge").y < panel.pos("Middle 3").y);
            }
        }
    }

    #[test]
    fn the_bar_changes_sides_at_the_middle_of_each_gap_in_a_profile() {
        let mut panel = profile_panel();
        panel.toggle(panel.pos("Middle"));
        let from = panel.grab_pos("Edge");
        panel.drag_start(from);
        for (above, below) in [("Middle", "Middle 3"), ("Middle 3", "Middle 2")] {
            let bottom = panel.row_box_rect(above).bottom();
            let top = panel.row_box_rect(below).top();
            assert!(top > bottom);
            for (fraction, expected) in [(0.25, bottom), (0.5, bottom), (0.75, top)] {
                panel.drag_move(egui::pos2(from.x, bottom + (top - bottom) * fraction));
                assert!((panel.preview_bar().unwrap().center().y - expected).abs() < 0.01);
            }
        }
    }

    #[test]
    fn the_gap_before_a_group_keeps_the_element_target_to_the_midpoint() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let group = group(&mut p.ids, "Next", Vec::new());
        p.pages[0].layers.insert(0, group);
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        let bottom = panel.row_box_rect("Bottom edge").bottom();
        let top = panel.row_box_rect("Next").top();
        assert!(top > bottom);
        let from = panel.grab_pos("Left edge");
        panel.drag_start(from);
        for fraction in [0.25, 0.5, 0.75] {
            panel.drag_move(egui::pos2(from.x, bottom + (top - bottom) * fraction));
            assert_eq!(panel.preview_bar().is_some(), fraction <= 0.5);
        }
        panel.drag_end(egui::pos2(from.x, (top + bottom) * 0.5));
        assert!(panel.pos("Left edge").y > panel.pos("Bottom edge").y);
    }

    #[test]
    fn an_element_drag_outside_the_scroll_area_has_no_target() {
        let mut p = sketchanova_doc::Project::new("Rows");
        let s = p.pages[0].sketches()[0].sketch.id;
        let g = &mut p.pages[0].sketch_mut(s).unwrap().geometry;
        for i in 0..40 {
            let id = g
                .add_circle(
                    &mut p.ids,
                    sketchanova_geom::Point::default(),
                    f64::from(i + 1),
                )
                .unwrap();
            g.element_mut(id).unwrap().name = format!("Row {i}");
        }
        let middle = g.elements[16].id;
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Sketch 1"));
        let top = panel.row_box_rect("Sketch 1").top();
        panel.tab.scroll_row = Some(middle);
        panel.refresh();
        panel.refresh();
        let from = panel.grab_pos("Row 20");
        panel.drag_start(from);
        for (y, inside) in [
            (top + 1., true),
            (top - 1., false),
            (599., true),
            (601., false),
        ] {
            panel.drag_move(egui::pos2(from.x, y));
            assert_eq!(
                panel.tab.tree_drag.as_ref().unwrap().target.is_some(),
                inside,
                "{y}"
            );
        }
    }

    #[test]
    fn the_profile_grips_and_depth_select_the_exact_gap() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let sketch = p.pages[0].sketches()[0].sketch.id;
        let g = &mut p.pages[0].sketch_mut(sketch).unwrap().geometry;
        let edges = g.rows();
        let (id, _) = g.create_profile(&mut p.ids, &edges).unwrap();
        g.element_mut(id).unwrap().name = "Border".into();
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        panel.toggle(panel.pos("Border"));
        assert!(panel.pos("Left edge").y < panel.pos("Bottom edge").y);
        let from = panel.grab_pos("Bottom edge");
        panel.drag_start(from);
        let to = egui::pos2(from.x, panel.row_box_rect("Left edge").top() + 1.);
        panel.drag_end(to);
        assert!(panel.pos("Left edge").y > panel.pos("Bottom edge").y);
        let before = panel.tab.project.clone();
        let from = panel.grab_pos("Bottom edge");
        let last = panel.row_box_rect("Right edge").bottom() - 1.;
        panel.drag_start(from);
        let gap = |panel: &Panel| match panel.tab.tree_drag.as_ref().unwrap().target.unwrap() {
            DropTarget::Geometry { target, .. } => (target.profile, target.index),
            _ => unreachable!(),
        };
        let header = panel.row_box_rect("Border");
        for (y, expected) in [
            (header.top() + 1., (None, 1)),
            (header.center().y, (Some(id), 5)),
            (header.bottom() - 1., (Some(id), 5)),
            (last, (Some(id), 0)),
        ] {
            panel.drag_move(egui::pos2(from.x, y));
            assert_eq!(gap(&panel), expected);
        }
        let outside = egui::pos2(from.x - DEPTH_STEP - 1., last);
        panel.drag_move(outside);
        assert_eq!(gap(&panel), (None, 0));
        panel.drag_end(outside);
        assert!(matches!(panel.modal, Some(crate::Modal::Dissolve(_))));
        assert_eq!(panel.tab.project, before);
    }

    #[test]
    fn the_notice_includes_removed_constraints_and_lost_projections() {
        let mut p = sketchanova_doc::Project::sample("Plate");
        let (a, b) = (
            p.pages[0].sketches()[0].sketch.id,
            p.pages[0].sketches()[1].sketch.id,
        );
        let g = &mut p.pages[0].sketch_mut(a).unwrap().geometry;
        let edge = g.elements[0].id;
        p.pages[0]
            .project(&mut p.ids, b, a, Ref::Element(edge))
            .unwrap();
        let mut panel = Panel::new(p);
        panel.toggle(panel.pos("Outline"));
        panel.tab.record().unwrap();
        let before = panel.tab.project.clone();
        panel.drag_start(panel.grab_pos("Bottom edge"));
        panel.drag_end(panel.pos("Holes"));
        assert_eq!(
            panel.notice.as_deref(),
            Some("The move removed 2 constraints. 1 projection lost its source.")
        );
        panel.tab.record().unwrap();
        panel.tab.step(false).unwrap();
        assert!(sketchanova_engine::same_content(
            &panel.tab.project,
            &before
        ));
    }

    #[test]
    fn geometry_drag_reorders_within_sketch_refuses_outside_obeys_locks_and_escape() {
        use sketchanova_sketch::{ConstraintKind, Ref};

        let mut project = sketchanova_doc::Project::new("Geom Drag");
        let page = &mut project.pages[0];
        let sketch_id = page.sketches()[0].sketch.id;
        page.sketch_mut(sketch_id).unwrap().name = "Main Sketch".into();
        let mut elem_ids = Vec::new();
        for (i, name) in ["Back", "Middle", "Front"].into_iter().enumerate() {
            let y = i as f64 * 4.0;
            let id = page
                .sketch_mut(sketch_id)
                .unwrap()
                .geometry
                .add_line(
                    &mut project.ids,
                    sketchanova_geom::Point::new(0.0, y),
                    sketchanova_geom::Point::new(10.0, y),
                )
                .unwrap();
            page.sketch_mut(sketch_id)
                .unwrap()
                .geometry
                .element_mut(id)
                .unwrap()
                .name = name.into();
            elem_ids.push(id);
        }
        let constraint_id = page
            .sketch_mut(sketch_id)
            .unwrap()
            .geometry
            .add_constraint(
                &mut project.ids,
                ConstraintKind::Horizontal,
                vec![Ref::Element(elem_ids[0])],
            )
            .unwrap();
        let other_sketch = Sketch::new(&mut project.ids, "Other Sketch");
        let other_id = other_sketch.id;
        let holder_group = project.ids.fresh();
        page.layers.extend([
            TreeNode::Sketch(other_sketch),
            TreeNode::Group(Group {
                id: holder_group,
                name: "Holder".into(),
                visible: true,
                locked: false,
                children: Vec::new(),
            }),
        ]);
        page.project(
            &mut project.ids,
            other_id,
            sketch_id,
            Ref::Element(elem_ids[0]),
        )
        .unwrap();

        let mut panel = Panel::new(project);
        panel.toggle(panel.pos("Main Sketch"));
        // Select Back before dragging to confirm selection stays intact across reorder.
        panel.press(panel.pos("Back"));
        let selected_ref = ElementRef {
            sketch: sketch_id,
            element: elem_ids[0],
        };
        assert_eq!(panel.tab.selection, vec![selected_ref]);

        // An empty sketch has a highlight. A group has no target.
        let before_outside = panel.tab.project.clone();
        panel.drag_start(panel.grab_pos("Back"));
        panel.drag_move(panel.row_box_rect("Other Sketch").center());
        assert!(matches!(
            panel.tab.tree_drag.as_ref().and_then(|d| d.target),
            Some(DropTarget::Geometry {
                highlight: Some(_),
                ..
            })
        ));
        assert_eq!(panel.preview_bar(), None);
        panel.drag_move(panel.row_box_rect("Holder").center());
        assert_eq!(panel.preview_bar(), None);
        panel.drag_end(panel.row_box_rect("Holder").center());
        assert_eq!(panel.tab.project, before_outside);
        assert!(!panel.tab.changed());

        // Drag Back to the top of Front, then cancel with Esc -> zero change.
        let top_of_front = egui::pos2(
            panel.row_box_rect("Front").center().x,
            panel.row_box_rect("Front").top() + 1.0,
        );
        panel.drag_start(panel.grab_pos("Back"));
        panel.drag_move(top_of_front);
        let bar = panel.preview_bar().unwrap();
        let expected_left = panel.panel_left() + left_inset(1);
        assert!((bar.left() - expected_left).abs() < 0.01);
        panel.press_escape();
        assert!(panel.tab.tree_drag.is_none());
        panel.drag_end(top_of_front);
        assert_eq!(panel.tab.project, before_outside);

        // Drag Back to the top of Front and release -> Back moves to frontmost draw position.
        panel.drag_start(panel.grab_pos("Back"));
        panel.drag_move(top_of_front);
        panel.drag_end(top_of_front);
        assert!(panel.pos("Back").y < panel.pos("Front").y);
        assert!(panel.pos("Front").y < panel.pos("Middle").y);
        let storage_order: Vec<Id> = panel.tab.project.pages[0]
            .sketch(sketch_id)
            .unwrap()
            .geometry
            .elements
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(storage_order, vec![elem_ids[1], elem_ids[2], elem_ids[0]]);
        assert!(
            panel.tab.project.pages[0]
                .sketch(sketch_id)
                .unwrap()
                .geometry
                .constraint(constraint_id)
                .is_some()
        );
        assert_eq!(panel.tab.selection, vec![selected_ref]);
        panel.tab.project.pages[0].refresh_projections();
        assert!(
            panel.tab.project.pages[0]
                .sketch(other_id)
                .unwrap()
                .geometry
                .projections
                .iter()
                .all(|pr| !pr.lost)
        );

        // Move Main Sketch into Holder, lock Holder (ancestor lock), and verify:
        // 1) Geometry grab area inside Main Sketch is disabled.
        // 2) Main Sketch itself can still be dragged out of the locked Holder group.
        let holder_center = panel.row_box_rect("Holder").center();
        panel.drag_start(panel.grab_pos("Main Sketch"));
        panel.drag_move(holder_center);
        panel.drag_end(holder_center);
        panel.press(panel.control("Holder", "·"));
        let before_locked_geom = panel.tab.project.clone();
        panel.drag_start(panel.grab_pos("Middle"));
        assert!(panel.tab.tree_drag.is_none());
        panel.drag_end(panel.row_box_rect("Back").left_top());
        assert_eq!(panel.tab.project, before_locked_geom);

        // Locked Main Sketch can still be moved back to root!
        let root_top = egui::pos2(
            panel.panel_left() + 6.0,
            panel.row_box_rect("Holder").top() + 1.0,
        );
        panel.drag_start(panel.grab_pos("Main Sketch"));
        assert!(panel.tab.tree_drag.is_some());
        panel.drag_move(root_top);
        panel.drag_end(root_top);
        assert_eq!(panel.row_inset("Main Sketch"), 4.0);
        panel.tab.project.validate().unwrap();
    }

    #[test]
    fn shift_selects_a_range_of_elements_from_the_anchor() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let holes = panel.sketch("Holes");
        let shift = egui::Modifiers::SHIFT;
        panel.press(panel.pos("Holes"));
        // The rows have the reverse sequence of the storage.
        let mut names = ["Hole A", "Hole B", "Hole C", "Center bore"];
        names.sort_by(|a, b| panel.pos(a).y.total_cmp(&panel.pos(b).y));
        panel.press(panel.pos(names[1]));
        assert!(panel.tab.selected_nodes.is_empty(), "one kind only");
        panel.click(panel.pos(names[3]), shift);
        assert_eq!(panel.elements(), names[1..=3]);
        // The next range starts at the same anchor, also in the other direction.
        panel.click(panel.pos(names[0]), shift);
        assert_eq!(panel.elements(), names[0..=1]);
        // The command key adds and removes one element and sets the anchor.
        panel.click(panel.pos(names[3]), egui::Modifiers::COMMAND);
        assert_eq!(panel.elements(), [names[0], names[1], names[3]]);
        panel.click(panel.pos(names[0]), egui::Modifiers::COMMAND);
        assert_eq!(panel.elements(), [names[1], names[3]]);
        assert!(panel.tab.expanded_sketches.contains(&holes));
        assert_eq!(panel.tab.active_sketch(), Some(holes));
        // A range does not cross into a different sketch: the click starts a new selection.
        panel.press(panel.pos("Outline"));
        panel.press(panel.pos(names[0]));
        panel.click(panel.pos("Left edge"), shift);
        assert_eq!(panel.elements(), ["Left edge"]);
        assert!(!panel.tab.changed());
    }

    #[test]
    fn a_range_of_nodes_has_groups_and_sketches_but_no_geometry() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        let shift = egui::Modifiers::SHIFT;
        panel.press(panel.pos("Centre lines"));
        let active = panel.tab.active_sketch();
        // Without an anchor of the same kind, Shift selects only the row.
        panel.press(panel.pos("Axis X"));
        panel.click(panel.pos("Reference"), shift);
        assert!(panel.tab.selection.is_empty());
        assert_eq!(panel.tab.selected_nodes.len(), 1);
        panel.click(panel.pos("Features"), shift);
        // Reference, Centre lines and Features. The open geometry rows are not in the range.
        assert_eq!(panel.tab.selected_nodes.len(), 3);
        assert!(panel.group_selected());
        assert!(panel.tab.selection.is_empty());
        assert_eq!(panel.tab.active_sketch(), active);
        // The children of a closed parent are not in a range.
        panel.press(panel.pos("Reference"));
        panel.press(panel.pos("Reference"));
        panel.click(panel.pos("Features"), shift);
        assert_eq!(panel.tab.selected_nodes.len(), 2);
        // A click on an element clears the nodes.
        panel.press(panel.pos("Base"));
        panel.press(panel.pos("Left"));
        assert!(panel.tab.selected_nodes.is_empty());
        assert_eq!(panel.elements(), ["Left"]);
    }

    /// An element with a row in two profiles is in the selection one time, and the range uses the
    /// row that the user clicked.
    #[test]
    fn a_shared_element_is_selected_one_time() {
        let sketch = Id(1);
        let element = |id| ElementRef {
            sketch,
            element: Id(id),
        };
        let row = |id, profile: Option<u64>| Item::Element {
            r: element(id),
            profile: profile.map(Id),
        };
        let order = [
            row(10, None),
            row(5, Some(10)),
            row(11, None),
            row(5, Some(11)),
            row(6, Some(11)),
        ];
        let (mut selection, mut nodes, mut anchor) = (vec![], BTreeSet::from([Id(9)]), None);
        let mut go = |item, how| {
            pick(item, how, &order, &mut selection, &mut nodes, &mut anchor);
            (selection.clone(), nodes.is_empty())
        };
        assert_eq!(go(order[3], Pick::Only), (vec![element(5)], true));
        assert_eq!(go(order[4], Pick::Range).0, [element(5), element(6)]);
        go(order[0], Pick::Only);
        let all = [10, 5, 11, 6].map(element);
        assert_eq!(go(order[4], Pick::Range).0, all);
        // An anchor that is not visible gives a new selection.
        assert_eq!(go(row(77, None), Pick::Only).0, [element(77)]);
        assert_eq!(go(order[0], Pick::Range).0, [element(10)]);
    }

    /// A Shift-click keeps the items outside its range and the gaps (spec 021, FR-003).
    #[test]
    fn a_range_keeps_the_gaps_of_the_selection() {
        let order: Vec<Item> = (0..9).map(|i| Item::Node(Id(i))).collect();
        // A click: its key (n: none, c: command, s: Shift), its row and the expected selection.
        let run = |clicks: &[(char, usize, &[u64])]| {
            let (mut selection, mut nodes, mut anchor) = (vec![], BTreeSet::new(), None);
            for &(key, row, expected) in clicks {
                let how = match key {
                    'c' => Pick::Toggle,
                    's' => Pick::Range,
                    _ => Pick::Only,
                };
                pick(
                    order[row],
                    how,
                    &order,
                    &mut selection,
                    &mut nodes,
                    &mut anchor,
                );
                let found: Vec<u64> = nodes.iter().map(|id| id.0).collect();
                assert_eq!(found, expected, "{key} {row} in {clicks:?}");
            }
        };
        // A removed row stays a gap, in both directions, also after a second Shift-click.
        run(&[
            ('n', 1, &[1]),
            ('s', 4, &[1, 2, 3, 4]),
            ('c', 2, &[1, 3, 4]),
            ('s', 6, &[1, 3, 4, 5, 6]),
            ('s', 5, &[1, 3, 4, 5]),
            ('s', 0, &[0, 1, 3, 4]),
        ]);
        // An added row starts a second range. The first part stays.
        run(&[
            ('n', 1, &[1]),
            ('c', 3, &[1, 3]),
            ('s', 5, &[1, 3, 4, 5]),
            ('s', 4, &[1, 3, 4]),
            ('c', 7, &[1, 3, 4, 7]),
            ('s', 8, &[1, 3, 4, 7, 8]),
        ]);
        // Many gaps, and a gap with no selected row in the direction of the click.
        run(&[
            ('n', 1, &[1]),
            ('s', 5, &[1, 2, 3, 4, 5]),
            ('c', 2, &[1, 3, 4, 5]),
            ('c', 3, &[1, 4, 5]),
            ('c', 5, &[1, 4]),
            ('s', 7, &[1, 4, 6, 7]),
            ('s', 0, &[0, 1, 4]),
        ]);
        // A Shift-click on the gap selects it. A plain click starts again.
        run(&[
            ('n', 1, &[1]),
            ('s', 3, &[1, 2, 3]),
            ('c', 2, &[1, 3]),
            ('s', 2, &[1, 2, 3]),
            ('n', 6, &[6]),
            ('s', 7, &[6, 7]),
        ]);
    }

    /// After a selection on the canvas, the old anchor is not valid.
    #[test]
    fn a_range_starts_at_the_element_that_the_canvas_selected() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.press(panel.pos("Holes"));
        let mut names = ["Hole A", "Hole B", "Hole C", "Center bore"];
        names.sort_by(|a, b| panel.pos(a).y.total_cmp(&panel.pos(b).y));
        panel.press(panel.pos(names[0]));
        let first = panel.tab.selection.clone();
        panel.press(panel.pos(names[3]));
        // The canvas changes only the selection.
        panel.tab.selection = first;
        panel.click(panel.pos(names[1]), egui::Modifiers::SHIFT);
        assert_eq!(panel.elements(), names[0..=1]);
    }

    #[test]
    fn clipboard_menus_of_containers_have_only_paste_for_the_clipboard() {
        for (project, row) in [
            (sketchanova_doc::Project::sample("Panel"), "Holes"),
            (sketchanova_doc::Project::showcase("Panel"), "Features"),
        ] {
            let mut panel = Panel::new(project);
            panel.secondary(panel.pos(row));
            assert_eq!(panel.labels("Copy").count(), 0);
            assert_eq!(panel.labels("Paste").count(), 1);
        }
    }

    #[test]
    fn the_menu_deletes_the_selection_of_the_row() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let holes = panel.sketch("Holes");
        panel.press(panel.pos("Holes"));
        panel.press(panel.pos("Hole A"));
        panel.click(panel.pos("Hole C"), egui::Modifiers::COMMAND);
        // A selected row keeps the selection.
        panel.secondary(panel.pos("Hole C"));
        assert_eq!(panel.elements(), ["Hole A", "Hole C"]);
        panel.press(panel.pos("Delete 2 Items"));
        assert!(std::mem::take(&mut panel.delete));
        assert_eq!(panel.labels("Delete 2 Items").count(), 0);
        // Rename needs one item (spec 021, FR-010).
        panel.secondary(panel.pos("Hole C"));
        panel.press(panel.pos("Rename"));
        assert!(panel.tab.name_edit.is_none());
        panel.press(egui::pos2(360.0, 480.0));
        // A different row becomes the only selected item.
        panel.secondary(panel.pos("Hole B"));
        assert_eq!(panel.elements(), ["Hole B"]);
        panel.press(panel.pos("Delete"));
        assert!(std::mem::take(&mut panel.delete));
        // The panel only asks for the deletion.
        assert!(!panel.tab.changed());

        // A locked item shows the reason, and a click does nothing.
        panel.press(panel.control("Holes", "·"));
        panel.secondary(panel.pos("Holes"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
        panel.hover(panel.pos("Delete"));
        let why = "\"Holes\" is locked. Unlock it first.";
        assert_eq!(panel.labels(why).count(), 1);
        panel.press(panel.pos("Delete"));
        assert!(!panel.delete);
        // Each click closes the menu.
        panel.secondary(panel.pos("Holes"));
        panel.press(panel.pos("Rename"));
        assert!(panel.tab.name_edit.is_none());
        panel.press(egui::pos2(360.0, 480.0));

        // An active tool keeps the selection and gives its reason.
        panel.blocked = Some(ToolKind::Project);
        panel.secondary(panel.pos("Outline"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
        panel.hover(panel.pos("Delete"));
        assert_eq!(panel.labels("Stop the active tool first.").count(), 1);
        panel.press(panel.pos("Delete"));
        assert!(!panel.delete);
    }

    /// The sequence of each row type and the column of the eyes (spec 020, FR-007 and FR-008).
    #[test]
    fn the_grip_is_first_and_the_eye_is_last() {
        let mut project = sketchanova_doc::Project::showcase("Panel");
        let sketches: Vec<Id> = project.pages[0]
            .sketches()
            .iter()
            .map(|v| v.sketch.id)
            .collect();
        let mut names = Vec::new();
        for id in sketches {
            let sketch = project.pages[0].sketch_mut(id).unwrap();
            for e in &mut sketch.geometry.elements {
                if e.is_composed() && names.is_empty() {
                    e.name = "One profile".into();
                    names = vec![sketch.name.clone(), e.name.clone()];
                }
            }
        }
        let mut panel = Panel::new(project);
        panel.toggle(panel.pos("Centre lines"));
        panel.press(panel.pos(&names[0]));
        let eye_x = panel.role_pos(Role::Show, None).unwrap().x;
        let mut rows = vec![
            ("Reference", true),
            ("Centre lines", true),
            ("Axis X", false),
        ];
        rows.extend(names.iter().map(|name| (name.as_str(), true)));
        for (name, has_lock) in rows {
            let y = Some(panel.pos(name).y);
            let x = |role: Role| panel.role_pos(role, y).map(|pos| pos.x);
            let lock = x(Role::Lock).or(x(Role::Unlock));
            let eye = x(Role::Show).or(x(Role::Hide)).unwrap();
            let grip = x(Role::Grip).unwrap();
            assert_eq!(lock.is_some(), has_lock, "{name}");
            assert!(grip < lock.unwrap_or(f32::MAX), "{name}");
            assert!(lock.unwrap_or(grip) < panel.icon_pos(name).x, "{name}");
            assert!(panel.pos(name).x < eye, "{name}");
            assert_eq!(eye, eye_x, "{name}");
        }
    }

    /// The guide lines of a tree with four levels: a group, a sketch, a profile and its elements
    /// (spec 020, FR-001 to FR-005 and SC-001).
    #[test]
    fn each_open_parent_has_one_guide_line_in_its_class_colour() {
        let mut project = sketchanova_doc::Project::showcase("Panel");
        // Put the sketches of the sample into one group.
        let mut children = std::mem::take(&mut project.pages[0].layers);
        let mut names = None;
        for node in &mut children {
            if let TreeNode::Sketch(sketch) = node
                && names.is_none()
            {
                let sketch_name = sketch.name.clone();
                names = sketch
                    .geometry
                    .elements
                    .iter_mut()
                    .find(|e| e.is_composed())
                    .map(|e| {
                        e.name = "One profile".into();
                        sketch_name
                    });
            }
        }
        let sketch = names.expect("The sample has a sketch with a profile");
        let top = group(&mut project.ids, "Top", children);
        project.pages[0].layers.push(top);

        let mut panel = Panel::new(project);
        panel.press(panel.pos(&sketch));
        panel.press(panel.pos("One profile"));
        panel.hover(AWAY);
        let lines = |panel: &Panel, colour: egui::Color32| -> Vec<egui::Rect> {
            let shapes = panel.output.shapes.iter();
            shapes
                .filter_map(|entry| match &entry.shape {
                    egui::Shape::Rect(r)
                        if r.fill == colour && (r.rect.width() - 2.0).abs() < 0.01 =>
                    {
                        Some(r.rect)
                    }
                    _ => None,
                })
                .collect()
        };
        let boxes: Vec<egui::Rect> = panel
            .output
            .shapes
            .iter()
            .filter_map(|entry| match &entry.shape {
                egui::Shape::Rect(r) if BOX_FILLS.contains(&r.fill) => Some(r.rect),
                _ => None,
            })
            .collect();
        let last = boxes.iter().map(|r| r.bottom()).fold(0.0, f32::max);

        fn open_groups(nodes: &[TreeNode]) -> usize {
            nodes
                .iter()
                .map(|node| match node {
                    TreeNode::Group(g) if !g.children.is_empty() => 1 + open_groups(&g.children),
                    _ => 0,
                })
                .sum()
        }
        let groups = lines(&panel, T.group_icon);
        assert_eq!(
            groups.len(),
            open_groups(&panel.tab.project.pages[0].layers)
        );
        let top = groups
            .iter()
            .max_by(|a, b| a.height().total_cmp(&b.height()))
            .unwrap();
        assert_eq!(top.top(), panel.row_box_rect("Top").bottom());
        assert_eq!(top.bottom(), last);
        let sketches = lines(&panel, T.sketch_icon);
        let profiles = lines(&panel, T.modify_icon);
        assert_eq!((sketches.len(), profiles.len()), (1, 1));
        assert_eq!(sketches[0].top(), panel.row_box_rect(&sketch).bottom());
        assert_eq!(
            profiles[0].top(),
            panel.row_box_rect("One profile").bottom()
        );
        assert_eq!(sketches[0].center().x - top.center().x, DEPTH_STEP);
        assert_eq!(profiles[0].center().x - sketches[0].center().x, DEPTH_STEP);
        assert!(
            top.bottom() >= sketches[0].bottom() && sketches[0].bottom() >= profiles[0].bottom()
        );
        // The line and its glow of 4 points touch no row and no other line.
        for line in groups.iter().chain(&sketches).chain(&profiles) {
            let glow = line.expand2(egui::vec2(4.0, 0.0));
            assert!(glow.width() < DEPTH_STEP);
            for row in &boxes {
                let gap = row.left() >= glow.right()
                    || row.bottom() <= glow.top()
                    || row.top() >= glow.bottom();
                assert!(gap, "{glow} touches {row}");
            }
        }

        // A closed parent has no line, and it hides the lines of its children.
        panel.press(panel.pos("One profile"));
        panel.hover(AWAY);
        assert_eq!(lines(&panel, T.modify_icon).len(), 0);
        assert_eq!(lines(&panel, T.sketch_icon).len(), 1);
        panel.toggle(panel.pos("Top"));
        panel.hover(AWAY);
        assert_eq!(lines(&panel, T.group_icon).len(), 0);
        assert_eq!(lines(&panel, T.sketch_icon).len(), 0);
    }

    #[test]
    fn each_full_step_changes_the_drop_depth_by_one_level() {
        for (start, moved, depth) in [
            (2, 0.0, 2),
            (2, 11.9, 2),
            (2, -11.9, 2),
            (2, 12.0, 3),
            (2, -12.0, 1),
            (2, -500.0, 0),
        ] {
            assert_eq!(drop_depth(start, moved), depth, "{start} {moved}");
        }
    }

    /// A row at the end of a group keeps its depth in a vertical drag. A movement to the left
    /// puts it at the outer level.
    #[test]
    fn a_vertical_drag_keeps_the_depth_and_a_left_drag_leaves_the_group() {
        let mut project = sketchanova_doc::Project::new("Depth");
        let children = ["Low", "High"]
            .map(|name| TreeNode::Sketch(Sketch::new(&mut project.ids, name)))
            .into();
        let node = group(&mut project.ids, "Holder", children);
        project.pages[0].layers.push(node);
        for (left, inset) in [(0.0, 16.0), (DEPTH_STEP + 1.0, 4.0)] {
            let mut panel = Panel::new(project.clone());
            let grip = panel.grab_pos("High");
            let end = egui::pos2(grip.x - left, panel.row_box_rect("Low").bottom() - 1.0);
            panel.drag_start(grip);
            panel.drag_move(end);
            panel.drag_end(end);
            assert!(panel.pos("Low").y < panel.pos("High").y);
            assert_eq!(panel.row_inset("High"), inset);
        }
    }

    /// The four cases of spec 020, FR-013, for each type of parent.
    #[test]
    fn a_click_selects_and_opens_and_a_second_click_closes() {
        let mut project = sketchanova_doc::Project::showcase("Panel");
        let sketch = project.pages[0]
            .sketches()
            .iter()
            .find(|v| v.sketch.geometry.elements.iter().any(|e| e.is_composed()))
            .map(|v| v.sketch.id);
        let sketch = sketch.expect("The sample has a profile");
        let view = project.pages[0].sketch_mut(sketch).unwrap();
        view.name = "Parent sketch".into();
        for e in &mut view.geometry.elements {
            if e.is_composed() {
                e.name = "Parent profile".into();
                break;
            }
        }
        project.pages[0].layers.push(TreeNode::Group(Group {
            id: project.ids.fresh(),
            name: "Parent group".into(),
            visible: true,
            locked: false,
            children: vec![TreeNode::Sketch(Sketch::new(&mut project.ids, "Child"))],
        }));
        let mut panel = Panel::new(project);
        panel.press(panel.pos("Parent sketch"));
        for (name, first_open) in [
            ("Parent group", true),
            ("Parent sketch", true),
            ("Parent profile", false),
        ] {
            let state =
                |panel: &Panel| (panel.box_fill(name) == T.accent_soft, panel.is_open(name));
            // Clear the selection, but keep the open state.
            panel.tab.selected_nodes.clear();
            panel.tab.selection.clear();
            panel.hover(AWAY);
            assert_eq!(state(&panel), (false, first_open), "{name}");
            panel.press(panel.pos(name));
            assert_eq!(state(&panel), (true, true), "{name}: select and open");
            panel.press(panel.pos(name));
            assert_eq!(state(&panel), (true, false), "{name}: close");
            panel.press(panel.pos(name));
            assert_eq!(state(&panel), (true, true), "{name}: open again");
            // Not selected and closed.
            panel.press(panel.pos(name));
            panel.tab.selected_nodes.clear();
            panel.tab.selection.clear();
            panel.press(panel.pos(name));
            assert_eq!(state(&panel), (true, true), "{name}: open from closed");
        }
        assert!(!panel.tab.changed());
    }

    #[test]
    fn a_modifier_click_does_not_open_or_close() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        let open = |panel: &Panel| {
            (
                panel.tab.expanded_sketches.clone(),
                panel.tab.closed_groups.clone(),
            )
        };
        let before = open(&panel);
        for name in ["Centre lines", "Reference", "Reference"] {
            panel.click(panel.pos(name), egui::Modifiers::COMMAND);
            assert_eq!(open(&panel), before, "{name}");
        }
        // A click on one of two selected sketches makes a new selection and does not close it.
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let outline = panel.sketch("Outline");
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        panel.press(panel.pos("Outline"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
        assert_eq!(panel.tab.expanded_sketches, BTreeSet::from([outline]));
    }

    #[test]
    fn the_count_and_the_lower_edge_are_parts_of_the_row_body() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let holes = panel.sketch("Holes");
        for sign in ["+", "−"] {
            assert_eq!(panel.labels(sign).count(), 0);
        }
        panel.press(panel.control("Holes", "4"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
        assert_eq!(panel.labels("Hole A").count(), 1);
        panel.control("Holes", "4");
        let rect = panel.row_box_rect("Holes");
        panel.press(egui::pos2(rect.center().x, rect.bottom() - 1.0));
        assert_eq!(panel.labels("Hole A").count(), 0);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
    }

    #[test]
    fn a_blocked_selection_still_opens_groups_and_sketches() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        let active = panel.tab.active_sketch();
        for (name, child) in [("Centre lines", "Axis X"), ("Reference", "Centre lines")] {
            let before = panel.labels(child).count();
            panel.press(panel.pos(name));
            assert_ne!(panel.labels(child).count(), before, "{name}");
            panel.press(panel.pos(name));
            assert_eq!(panel.labels(child).count(), before, "{name}");
        }
        assert_eq!(panel.tab.active_sketch(), active);
        assert!(panel.tab.selected_nodes.is_empty());
        assert!(!panel.group_selected());
    }

    #[test]
    fn the_keyboard_opens_and_closes_and_the_row_reports_its_state() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.ctx.enable_accesskit();
        let holes = panel.sketch("Holes");
        panel.press(panel.pos("Holes"));
        let node = |panel: &Panel| {
            let update = panel.output.platform_output.accesskit_update.as_ref();
            update
                .unwrap()
                .nodes
                .iter()
                .find(|(_, node)| node.label() == Some("Holes"))
                .map(|(_, node)| node.is_expanded())
                .unwrap()
        };
        assert_eq!(node(&panel), Some(true));
        let id = panel
            .ctx
            .viewport(|v| {
                v.prev_pass
                    .widgets
                    .get_layer(egui::LayerId::background())
                    .find(|w| w.sense.senses_click() && w.rect == panel.row_box_rect("Holes"))
                    .map(|w| w.id)
            })
            .unwrap();
        panel.ctx.memory_mut(|m| m.request_focus(id));
        panel.refresh();
        for pressed in [true, false] {
            panel.frame(
                vec![egui::Event::Key {
                    key: egui::Key::Enter,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                }],
                egui::Modifiers::NONE,
            );
        }
        panel.refresh();
        assert!(!panel.tab.expanded_sketches.contains(&holes));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([holes]));
        assert_eq!(node(&panel), Some(false));
    }

    fn group(ids: &mut Ids, name: &str, children: Vec<TreeNode>) -> TreeNode {
        TreeNode::Group(Group {
            id: ids.fresh(),
            name: name.into(),
            visible: true,
            locked: false,
            children,
        })
    }

    #[test]
    fn rows_use_depth_insets_without_a_strip() {
        let mut project = sketchanova_doc::Project::new("Root");
        let inner = Sketch::new(&mut project.ids, "Inner Sketch");
        let root_group = group(
            &mut project.ids,
            "Root Group",
            vec![TreeNode::Sketch(inner)],
        );
        project.pages[0].layers.push(root_group);
        let panel = Panel::new(project);
        for label in ["Sketch 1", "Root Group"] {
            assert_eq!(panel.row_inset(label), 4.0, "{label}");
        }
        assert_eq!(panel.row_inset("Inner Sketch"), 16.0);
    }

    #[test]
    fn deep_rows_keep_their_controls() {
        let mut project = sketchanova_doc::Project::new("Deep");
        let mut node = TreeNode::Sketch(Sketch::new(&mut project.ids, "Deep Sketch"));
        for i in (0..8).rev() {
            node = group(&mut project.ids, &format!("G{i}"), vec![node]);
        }
        project.pages[0].layers.push(node);
        let mut panel = Panel::new(project);
        panel.width = 240.0;
        panel.refresh();
        assert_eq!(panel.row_inset("Deep Sketch"), 100.0);
        let rect = panel.row_box_rect("Deep Sketch");
        for glyph in ["👁", "·"] {
            let at = panel.control("Deep Sketch", glyph);
            assert!(rect.contains(at), "{glyph} at {at:?} is outside {rect:?}");
        }
        assert!(rect.contains(panel.grab_pos("Deep Sketch")));
    }

    #[test]
    fn preview_bar_aligns_with_the_target_content_edge() {
        let mut project = sketchanova_doc::Project::new("Bar");
        let target = group(&mut project.ids, "Target", Vec::new());
        project.pages[0].layers.push(target);
        let mut panel = Panel::new(project);
        let panel_left = panel.panel_left();
        // Above the root group: depth 0, the bar starts at the root border width.
        panel.drag_start(panel.grab_pos("Sketch 1"));
        let top = egui::pos2(panel_left + 8.0, panel.row_box_rect("Target").top() + 1.0);
        panel.drag_move(top);
        let bar = panel.preview_bar().unwrap();
        assert!((bar.left() - (panel_left + 4.0)).abs() < 0.01);
        // In the middle of the empty group: depth 1.
        let middle = panel.row_box_rect("Target").center();
        panel.drag_move(middle);
        let bar = panel.preview_bar().unwrap();
        assert!((bar.left() - (panel_left + left_inset(1))).abs() < 0.01);
        panel.press_escape();
    }

    const AWAY: egui::Pos2 = egui::pos2(390.0, 590.0);

    fn underlined(panel: &Panel) -> bool {
        panel.output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Text(text)
                if text.galley.job.sections.iter().any(|s| s.format.underline.width > 0.0))
        })
    }

    #[test]
    fn reference_highlight_fills_the_full_box() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.hover(AWAY);
        let before = panel.row_inset("Holes");
        panel.tab.hover_sketch = Some(panel.sketch("Holes"));
        panel.hover(AWAY);
        let rect = panel.row_box_rect("Holes");
        assert_eq!(panel.box_fill("Holes"), T.reference_fill);
        let fills: Vec<_> = panel
            .output
            .shapes
            .iter()
            .filter_map(|e| match &e.shape {
                egui::Shape::Rect(r) if r.fill == T.reference_fill => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(fills, [rect]);
        // The perimeter takes the edge colour. The inset does not change.
        assert_eq!(panel.row_inset("Holes"), before);
        assert!(panel.output.shapes.iter().any(|e| matches!(&e.shape,
            egui::Shape::Rect(r) if r.stroke.color == T.reference_edge && r.rect == rect)));
    }

    #[test]
    fn canvas_hover_highlights_the_reference_sketch_box() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.tab.hover_sketch = Some(panel.sketch("Holes"));
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Holes"), T.reference_fill);
        assert_eq!(panel.box_fill("Outline"), T.panel);
        assert!(!underlined(&panel));
    }

    #[test]
    fn reference_highlight_moves_to_the_collapsed_group() {
        let mut project = sketchanova_doc::Project::new("Group");
        let inner = Sketch::new(&mut project.ids, "Inner Sketch");
        let inner_id = inner.id;
        let node = group(&mut project.ids, "Outer", vec![TreeNode::Sketch(inner)]);
        let TreeNode::Group(g) = &node else {
            unreachable!()
        };
        let group_id = g.id;
        project.pages[0].layers.push(node);
        let mut panel = Panel::new(project);
        panel.tab.closed_groups.insert(group_id);
        panel.tab.hover_sketch = Some(inner_id);
        panel.hover(AWAY);
        assert_eq!(
            panel.icon_tint("Outer"),
            egui::Color32::from_rgb(190, 162, 255)
        );
        assert_eq!(panel.box_fill("Outer"), T.reference_fill);
        assert_eq!(panel.labels("Inner Sketch").count(), 0);
        assert_eq!(panel.boxes_with(T.reference_fill), 1);
        assert!(!underlined(&panel));
        // When the group is open, the sketch row takes it.
        panel.tab.closed_groups.clear();
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Inner Sketch"), T.reference_fill);
        assert_eq!(panel.box_fill("Outer"), T.panel);
    }

    #[test]
    fn projection_source_gets_the_reference_highlight() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let holes = panel.sketch("Holes");
        let geometry = &panel.tab.project.pages[0].sketch(holes).unwrap().geometry;
        let projected = geometry
            .elements
            .iter()
            .find(|e| e.link.is_some())
            .unwrap()
            .id;
        panel.tab.selection = vec![ElementRef {
            sketch: holes,
            element: projected,
        }];
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Outline"), T.reference_fill);
        // The closed sketch of the selected element has the selection look (spec 028).
        assert_eq!(panel.box_fill("Holes"), T.accent_soft);
        assert!(!underlined(&panel));
    }

    #[test]
    fn reference_highlight_is_on_one_box_only() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.reference_fill), 0);
        for name in ["Outline", "Holes", "Construction"] {
            panel.tab.hover_sketch = Some(panel.sketch(name));
            panel.hover(AWAY);
            assert_eq!(panel.boxes_with(T.reference_fill), 1, "{name}");
        }
        // A hidden sketch, and a sketch of a different page, get no highlight.
        let id = panel.sketch("Holes");
        panel.tab.project.pages[0].sketch_mut(id).unwrap().visible = false;
        panel.tab.hover_sketch = Some(id);
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.reference_fill), 0);
        let other = panel.tab.project.pages[1].sketches()[0].sketch.id;
        panel.tab.hover_sketch = Some(other);
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.reference_fill), 0);
    }

    /// Only the nearest visible row of a selected element has the selection look (spec 028).
    #[test]
    fn closed_parent_of_a_selected_element_has_the_selection_look() {
        let mut project = sketchanova_doc::Project::showcase("Panel");
        let has_profile = |s: &Sketch| s.geometry.elements.iter().any(|e| e.is_composed());
        let sketches = project.pages[0].sketches();
        let view = sketches.iter().find(|v| has_profile(v.sketch));
        let id = view.expect("The sample has a profile").sketch.id;
        let sketch = project.pages[0].sketch_mut(id).unwrap();
        sketch.name = "Parent sketch".into();
        let elements = &mut sketch.geometry.elements;
        let profile = elements.iter_mut().find(|e| e.is_composed()).unwrap();
        profile.name = "Parent profile".into();
        let (profile_id, member) = (profile.id, profile.members()[0]);
        let element = elements.iter_mut().find(|e| e.id == member).unwrap();
        element.name = "Member".into();
        let children = std::mem::take(&mut project.pages[0].layers);
        let node = group(&mut project.ids, "Holder", children);
        let TreeNode::Group(holder) = &node else {
            unreachable!()
        };
        let holder = holder.id;
        project.pages[0].layers.push(node);
        let other = Sketch::new(&mut project.ids, "Other");
        let other_id = other.id;
        project.pages[0].layers.push(TreeNode::Sketch(other));

        let mut panel = Panel::new(project);
        panel.ctx.enable_accesskit();
        panel.tab.expanded_sketches.clear();
        panel.tab.closed_groups = BTreeSet::from([holder]);
        panel.tab.selection = vec![ElementRef {
            sketch: id,
            element: member,
        }];
        // The hover on a different sketch keeps its own colour (FR-002).
        panel.tab.hover_sketch = Some(other_id);
        for marked in ["Holder", "Parent sketch", "Parent profile", "Member"] {
            let open = (
                panel.tab.closed_groups.clone(),
                panel.tab.expanded_sketches.clone(),
            );
            panel.hover(AWAY);
            assert_eq!(panel.box_fill(marked), T.accent_soft, "{marked}");
            assert_eq!(panel.boxes_with(T.accent_soft), 1, "{marked}");
            assert_eq!(panel.box_fill("Other"), T.reference_fill, "{marked}");
            // Assistive technology reports only the element as selected (FR-004).
            let update = panel.output.platform_output.accesskit_update.as_ref();
            let nodes = &update.unwrap().nodes;
            let row = nodes.iter().find(|(_, n)| n.label() == Some(marked));
            let selected = row.unwrap().1.toggled() == Some(egui::accesskit::Toggled::True);
            assert_eq!(selected, marked == "Member", "{marked}");
            // The mark selects and opens nothing (FR-003, FR-005).
            assert!(panel.tab.selected_nodes.is_empty());
            assert_eq!(panel.tab.selection.len(), 1);
            assert_eq!(open.0, panel.tab.closed_groups);
            assert_eq!(open.1, panel.tab.expanded_sketches);
            // A click on the marked row only opens it (FR-006).
            if marked != "Member" {
                panel.press(panel.pos(marked));
                assert!(panel.is_open(marked), "{marked}");
                assert_eq!(panel.elements(), ["Member"], "{marked}");
                assert!(panel.tab.selected_nodes.is_empty(), "{marked}");
            }
        }
        // The row does not contain a hidden selection now, so a click selects it as before.
        panel.press(panel.pos("Parent profile"));
        assert_eq!(panel.elements(), ["Parent profile"]);
        assert!(panel.tab.expanded_sketches.contains(&profile_id));
        // A selected sketch marks its closed group.
        panel.tab.selection.clear();
        panel.tab.selected_nodes = BTreeSet::from([id]);
        panel.tab.closed_groups = BTreeSet::from([holder]);
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Holder"), T.accent_soft);
        panel.tab.selected_nodes.clear();
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.accent_soft), 0);
    }

    /// Spec 028, FR-005: the tree scrolls one time to the row of the last click on the canvas.
    #[test]
    fn the_tree_scrolls_one_time_to_the_selected_row() {
        let mut project = sketchanova_doc::Project::sample("Panel");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let geometry = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        for i in 0..60 {
            let [from, to] = [0.0, 9.0].map(|x| sketchanova_geom::Point::new(x, f64::from(i)));
            let line = geometry.add_line(&mut project.ids, from, to);
            line.unwrap();
        }
        let ids: Vec<Id> = geometry.elements.iter().map(|e| e.id).collect();
        let mut panel = Panel::new(project);
        panel.tab.expanded_sketches.insert(sketch);
        panel.hover(AWAY);
        for element in [ids[0], ids[ids.len() - 1]] {
            panel.tab.selection = vec![ElementRef { sketch, element }];
            assert_eq!(panel.boxes_with(T.accent_soft), 0);
            panel.tab.scroll_row = Some(element);
            panel.hover(AWAY);
            let name = panel.elements()[0].clone();
            assert_eq!(panel.box_fill(&name), T.accent_soft);
            let rect = panel.row_box_rect(&name);
            assert!(rect.top() >= 0.0 && rect.bottom() <= 600.0, "{rect:?}");
            assert!(panel.tab.scroll_row.is_none());
            // The user can scroll away.
            panel.tab.selection.clear();
            panel.refresh();
        }
    }

    /// Spec 028, FR-008 to FR-010.
    #[test]
    fn a_closed_lock_is_red_and_flashes_three_times() {
        let mut project = sketchanova_doc::Project::sample("Panel");
        let view = project.pages[0].sketches()[0].sketch;
        let (id, element) = (view.id, view.geometry.elements[0].id);
        let sketch = project.pages[0].sketch_mut(id).unwrap();
        sketch.name = "Inside".into();
        sketch.locked = true;
        let children = std::mem::take(&mut project.pages[0].layers);
        let inner = group(&mut project.ids, "Inner", children);
        let mut outer = group(&mut project.ids, "Outer", vec![inner]);
        let TreeNode::Group(g) = &mut outer else {
            unreachable!()
        };
        g.locked = true;
        let outer_id = g.id;
        let TreeNode::Group(inner) = &g.children[0] else {
            unreachable!()
        };
        let inner_id = inner.id;
        project.pages[0].layers.push(outer);
        let r = ElementRef {
            sketch: id,
            element,
        };
        let rows = |closed: &[Id]| {
            let closed = closed.iter().copied().collect();
            lock_rows(&project.pages[0], r, &closed, &BTreeSet::new())
        };
        assert_eq!(rows(&[]), [outer_id, id]);
        assert_eq!(rows(&[inner_id]), [outer_id, inner_id]);
        assert_eq!(rows(&[outer_id, inner_id]), [outer_id]);

        let mut panel = Panel::new(project.clone());
        panel.tab.closed_groups = BTreeSet::from([inner_id]);
        panel.hover(AWAY);
        let red = |panel: &Panel| {
            let id = Role::Lock.texture(&panel.ctx).unwrap().id();
            let shapes = panel.output.shapes.iter();
            shapes
                .filter(|s| {
                    matches!(&s.shape, egui::Shape::Mesh(m)
                        if m.texture_id == id && m.vertices[0].color == T.locked)
                })
                .count()
        };
        assert_eq!(red(&panel), 1);
        let fields = |panel: &Panel| {
            let shapes = panel.output.shapes.iter();
            shapes
                .filter(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == T.locked))
                .count()
        };
        let now = panel.ctx.input(|i| i.time);
        panel.tab.lock_flash = Some((rows(&[inner_id]), now));
        let (mut flashes, mut before) = (0, 0);
        for _ in 0..40 {
            panel.frame_dt(vec![], egui::Modifiers::NONE, 0.05);
            let shown = fields(&panel);
            assert!(shown == 0 || shown == 2);
            flashes += usize::from(shown > before);
            before = shown;
        }
        assert_eq!((flashes, before), (3, 0));
        assert!(panel.tab.lock_flash.is_none());
        // The tree and the project stay as they are.
        assert_eq!(panel.tab.closed_groups, BTreeSet::from([inner_id]));
        assert!(panel.tab.expanded_sketches.is_empty());
        assert_eq!(panel.tab.project, project);
    }

    /// Spec 028, FR-012: the nearest visible row of the element under the canvas pointer.
    #[test]
    fn canvas_hover_highlights_the_element_or_its_closed_parent() {
        let mut project = sketchanova_doc::Project::showcase("Panel");
        let has_profile = |s: &Sketch| s.geometry.elements.iter().any(|e| e.is_composed());
        let sketches = project.pages[0].sketches();
        let view = sketches.iter().find(|v| has_profile(v.sketch));
        let id = view.unwrap().sketch.id;
        let sketch = project.pages[0].sketch_mut(id).unwrap();
        sketch.name = "Parent sketch".into();
        let elements = &mut sketch.geometry.elements;
        let profile = elements.iter_mut().find(|e| e.is_composed()).unwrap();
        profile.name = "Parent profile".into();
        let (profile_id, member) = (profile.id, profile.members()[0]);
        let element = elements.iter_mut().find(|e| e.id == member).unwrap();
        element.name = "Member".into();
        let children = std::mem::take(&mut project.pages[0].layers);
        let node = group(&mut project.ids, "Holder", children);
        let TreeNode::Group(holder) = &node else {
            unreachable!()
        };
        let holder = holder.id;
        project.pages[0].layers.push(node);
        let mut panel = Panel::new(project);
        for active in [true, false] {
            let page = panel.tab.project.pages[0].id;
            let views = panel.tab.project.pages[0].sketches();
            let other = views.iter().find(|v| v.sketch.id != id).unwrap().sketch.id;
            let sketch = if active { id } else { other };
            panel.tab.active_sketches.insert(page, sketch);
            panel.tab.expanded_sketches.clear();
            panel.tab.closed_groups = BTreeSet::from([holder]);
            panel.tab.hover_element = Some(ElementRef {
                sketch: id,
                element: member,
            });
            // The canvas gives also the sketch if it is inactive.
            panel.tab.hover_sketch = (!active).then_some(id);
            for row in ["Holder", "Parent sketch", "Parent profile", "Member"] {
                panel.hover(AWAY);
                assert_eq!(panel.box_fill(row), T.reference_fill, "{row}");
                assert_eq!(panel.boxes_with(T.reference_fill), 1, "{row}");
                match row {
                    "Holder" => panel.tab.closed_groups.clear(),
                    "Parent sketch" => set_member(&mut panel.tab.expanded_sketches, id, true),
                    _ => set_member(&mut panel.tab.expanded_sketches, profile_id, true),
                }
            }
        }
        panel.tab.hover_element = None;
        panel.tab.hover_sketch = None;
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.reference_fill), 0);
        panel.tab.selection = vec![ElementRef {
            sketch: id,
            element: profile_id,
        }];
        panel.tab.constraint_hover = vec![sketchanova_sketch::Ref::Element(member)];
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Member"), T.reference_fill);
    }

    #[test]
    fn row_hover_highlights_group_sketch_and_geometry_rows() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        panel.toggle(panel.pos("Centre lines"));
        panel.tab.selected_nodes.clear();
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.row_hover_fill), 0);
        for name in ["Reference", "Centre lines", "Axis X"] {
            panel.hover(panel.pos(name));
            assert_eq!(panel.box_fill(name), T.row_hover_fill, "{name}");
            assert_eq!(panel.boxes_with(T.row_hover_fill), 1, "{name}");
        }
        panel.hover(AWAY);
        assert_eq!(panel.boxes_with(T.row_hover_fill), 0);
    }

    #[test]
    fn row_hover_wins_over_reference() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.tab.hover_sketch = Some(panel.sketch("Holes"));
        panel.hover(AWAY);
        assert_eq!(panel.box_fill("Holes"), T.reference_fill);
        panel.hover(panel.pos("Holes"));
        assert_eq!(panel.box_fill("Holes"), T.row_hover_fill);
        assert_eq!(panel.boxes_with(T.reference_fill), 0);
    }

    #[test]
    fn no_row_hover_during_a_drag() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.drag_start(panel.grab_pos("Holes"));
        assert!(panel.tab.tree_drag.is_some());
        panel.drag_move(panel.row_box_rect("Outline").center());
        assert_eq!(panel.boxes_with(T.row_hover_fill), 0);
        panel.press_escape();
    }

    #[test]
    fn selection_look_shows_inside_a_highlighted_box() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        crate::theme::apply(&panel.ctx, &T);
        panel.refresh();
        let outline = panel.sketch("Outline");
        panel.press(panel.icon_pos("Outline"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
        panel.tab.hover_sketch = Some(outline);
        for (hover, edge) in [
            (AWAY, T.reference_edge),
            (panel.pos("Outline"), T.row_hover_edge),
        ] {
            panel.hover(hover);
            // The selection fill stays. The highlight shows at the perimeter.
            assert_eq!(panel.box_fill("Outline"), T.accent_soft);
            let rect = panel.row_box_rect("Outline");
            assert!(
                panel
                    .output
                    .shapes
                    .iter()
                    .any(|entry| matches!(&entry.shape,
                egui::Shape::Rect(r) if r.stroke.color == edge && r.rect == rect))
            );
            let pos = panel.pos("Outline");
            assert!(panel.output.shapes.iter().any(|entry| {
                matches!(&entry.shape, egui::Shape::Rect(rect)
                    if rect.rect.contains(pos) && rect.fill == T.accent_soft)
            }));
            panel.check_active("Outline", T.selection_edge);
        }
    }

    /// Press at `from` and release at `to` with the primary button.
    fn press_release(panel: &mut Panel, from: egui::Pos2, to: egui::Pos2) {
        let modifiers = egui::Modifiers::NONE;
        panel.frame(vec![egui::Event::PointerMoved(from)], modifiers);
        let button = |pos, pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers,
        };
        panel.frame(vec![button(from, true)], modifiers);
        panel.frame(vec![egui::Event::PointerMoved(to)], modifiers);
        panel.frame(vec![button(to, false)], modifiers);
        panel.refresh();
    }

    #[test]
    fn the_whole_row_box_selects_and_the_indentation_does_not() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let outline = panel.sketch("Outline");
        let holes = panel.sketch("Holes");
        let rect = panel.row_box_rect("Holes");
        let points = [
            panel.icon_pos("Holes"),
            panel.pos("Holes"),
            panel.control("Holes", "4"),
            egui::pos2(rect.right() - 1.0, rect.center().y),
            egui::pos2(rect.center().x, rect.top() + 1.0),
            egui::pos2(rect.center().x, rect.bottom() - 1.0),
        ];
        for point in points {
            panel.press(panel.pos("Outline"));
            assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
            panel.press(point);
            assert_eq!(
                panel.tab.selected_nodes,
                BTreeSet::from([holes]),
                "{point:?}"
            );
            assert_eq!(panel.tab.active_sketch(), Some(holes));
        }
        panel.press(panel.pos("Outline"));
        panel.press(egui::pos2(rect.left() - 1., rect.center().y));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline]));
        // The indentation is outside the hit area. A deep row has a wide indentation.
        let mut deep = Panel::new(sketchanova_doc::Project::showcase("Deep"));
        let y = deep.row_box_rect("Centre lines").center().y;
        deep.press(egui::pos2(deep.panel_left() + 1.0, y));
        assert!(deep.tab.selected_nodes.is_empty());
        deep.press(deep.pos("Centre lines"));
        assert_eq!(deep.tab.selected_nodes.len(), 1);
        // One selection fill covers the box.
        panel.press(panel.pos("Holes"));
        assert_eq!(panel.box_fill("Holes"), T.accent_soft);
        assert_eq!(panel.boxes_with(T.accent_soft), 1);
    }

    #[test]
    fn a_group_body_selects_only_the_group() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        panel.press(panel.pos("Centre lines"));
        let active = panel.tab.active_sketch();
        let sketches = panel.tab.selected_nodes.clone();
        assert_eq!(sketches.len(), 1);
        let rect = panel.row_box_rect("Reference");
        panel.press(egui::pos2(rect.right() - 1.0, rect.center().y));
        let group = *panel.tab.selected_nodes.first().unwrap();
        assert_eq!(panel.tab.selected_nodes.len(), 1);
        assert!(panel.tab.selection.is_empty());
        assert_eq!(panel.tab.active_sketch(), active);
        assert_eq!(panel.box_fill("Reference"), T.accent_soft);
        assert_eq!(panel.boxes_with(T.accent_soft), 1);
        // The menu keeps the selection and does not close the group (spec 021, FR-009).
        panel.secondary(panel.pos("Reference"));
        assert!(panel.tab.tree_menu.is_some());
        assert!(!panel.tab.closed_groups.contains(&group));
        panel.press(egui::pos2(360.0, 480.0));
        // A sketch click replaces the group selection.
        panel.press(panel.pos("Centre lines"));
        assert!(!panel.group_selected());
        assert_eq!(panel.tab.selected_nodes.len(), 1);
        // A group click replaces the sketches and keeps the active sketch.
        let before = panel.tab.active_sketch();
        panel.press(panel.pos("Reference"));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([group]));
        assert_eq!(panel.tab.active_sketch(), before);
        // A second click closes the group and keeps its selection.
        panel.press(panel.pos("Reference"));
        assert!(panel.tab.closed_groups.contains(&group));
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([group]));
        // A page change and a group removal clear the group.
        panel.tab.show_page(0);
        assert!(!panel.group_selected());
        let gone = panel.tab.project.ids.fresh();
        panel.tab.selected_nodes.insert(gone);
        panel.refresh();
        assert!(!panel.group_selected());
    }

    #[test]
    fn controls_never_make_row_selection() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        panel.press(panel.control("Outline", "👁"));
        panel.press(panel.control("Outline", "·"));
        assert!(panel.tab.selected_nodes.is_empty());
        assert!(!panel.group_selected());
        // A disabled control keeps its hit area.
        panel.blocked = Some(ToolKind::Project);
        panel.refresh();
        panel.press(panel.control("Holes", "·"));
        assert!(panel.tab.selected_nodes.is_empty());
        assert!(panel.tab.expanded_sketches.is_empty());
        panel.blocked = None;
        panel.refresh();
        // A press on a control and a release on the body, and the reverse, do nothing.
        let eye = panel.control("Holes", "👁");
        let body = panel.pos("Holes");
        press_release(&mut panel, eye, body);
        assert!(panel.tab.selected_nodes.is_empty());
        let eye = panel.control("Holes", "👁");
        press_release(&mut panel, body, eye);
        assert!(panel.tab.selected_nodes.is_empty());
        // The body still works.
        panel.press(body);
        assert_eq!(panel.tab.selected_nodes.len(), 1);
    }

    #[test]
    fn a_stationary_grip_keeps_the_selection_and_a_move_clears_it() {
        let mut panel = Panel::new(sketchanova_doc::Project::sample("Panel"));
        let outline = panel.sketch("Outline");
        let holes = panel.sketch("Holes");
        panel.press(panel.pos("Outline"));
        panel.click(panel.pos("Holes"), egui::Modifiers::COMMAND);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline, holes]));
        let grip = panel.grab_pos("Holes");
        press_release(&mut panel, grip, grip);
        assert_eq!(panel.tab.selected_nodes, BTreeSet::from([outline, holes]));
        assert!(panel.tab.tree_drag.is_none());
        panel.drag_start(grip);
        panel.drag_move(panel.row_box_rect("Outline").center());
        assert!(panel.tab.selected_nodes.is_empty());
        panel.press_escape();
    }

    #[test]
    fn a_closed_group_marks_the_selection_of_a_child_but_is_not_selected() {
        let mut panel = Panel::new(sketchanova_doc::Project::showcase("Panel"));
        panel.press(panel.pos("Centre lines"));
        assert_eq!(panel.boxes_with(T.accent_soft), 1);
        let TreeNode::Group(group) = panel.tab.project.pages[0]
            .layers
            .iter()
            .find(|n| matches!(n, TreeNode::Group(g) if g.name == "Reference"))
            .unwrap()
        else {
            unreachable!()
        };
        let group = group.id;
        panel.tab.closed_groups.insert(group);
        panel.refresh();
        assert_eq!(panel.box_fill("Reference"), T.accent_soft);
        assert_eq!(panel.boxes_with(T.accent_soft), 1);
        assert!(!panel.group_selected());
        panel.tab.closed_groups.remove(&group);
        panel.refresh();
        assert_eq!(panel.box_fill("Reference"), T.panel);
        assert_eq!(panel.boxes_with(T.accent_soft), 1);
    }

    #[test]
    fn tree_counts_keep_the_warning_and_the_construction_icon_independent() {
        let n = ConstraintCounts {
            satisfied: 1,
            not_satisfied: 1,
            no_effect: 1,
        };
        assert_eq!(
            constraint_tip(n, false).as_deref(),
            Some("Constraints 3 · Not satisfied 1 · Satisfied 1 · No effect yet 1")
        );
        assert_eq!(constraint_tip(ConstraintCounts::default(), true), None);
        let mut project = sketchanova_doc::Project::new("Rows");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let g = &mut project.pages[0].sketch_mut(sketch).unwrap().geometry;
        for (i, name) in ["Plain", "Guide", "Axis", "Edge"].into_iter().enumerate() {
            let at = |x| sketchanova_geom::Point::new(x, i as f64);
            let id = g.add_line(&mut project.ids, at(0.), at(10.)).unwrap();
            let e = g.element_mut(id).unwrap();
            e.name = name.into();
            e.style.construction = i == 1 || i == 2;
            if i >= 2 {
                let kind = if i == 2 {
                    sketchanova_sketch::ConstraintKind::Horizontal
                } else {
                    sketchanova_sketch::ConstraintKind::Vertical
                };
                g.add_constraint(&mut project.ids, kind, vec![Ref::Element(id)])
                    .unwrap();
            }
        }
        let mut panel = Panel::new(project);
        if !panel.is_open("Sketch 1") {
            panel.toggle(panel.pos("Sketch 1"));
        }
        panel.press(panel.pos("Axis"));
        panel.refresh();
        for (name, expected) in [
            ("Plain", None),
            ("Guide", None),
            ("Axis", Some(T.constraint)),
            ("Edge", Some(T.danger)),
        ] {
            let icon = panel.image(name).calc_bounds();
            let bar = panel.output.shapes.iter().find_map(|s| match &s.shape {
                egui::Shape::Rect(r)
                    if r.rect.size() == egui::vec2(3., 14.)
                        && (r.rect.center().y - icon.center().y).abs() < 1. =>
                {
                    Some(r.fill)
                }
                _ => None,
            });
            assert_eq!(bar, expected, "{name}");
        }
        assert_eq!(
            panel.image("Guide").texture_id,
            panel.image("Axis").texture_id
        );
        assert_ne!(
            panel.image("Plain").texture_id,
            panel.image("Axis").texture_id
        );
        panel.ctx.all_styles_mut(|style| {
            style.interaction.tooltip_delay = 0.0;
            style.interaction.show_tooltips_only_when_still = false;
        });
        panel.hover(panel.icon_pos("Axis"));
        assert_eq!(panel.labels("Constraints 1 · Satisfied 1").count(), 1);
        let normal_bars = |p: &Panel| {
            p.output
                .shapes
                .iter()
                .filter(|s| {
                    let egui::Shape::Rect(r) = &s.shape else {
                        return false;
                    };
                    r.rect.size() == egui::vec2(3., 14.) && r.fill == T.constraint
                })
                .count()
        };
        let geometry = &mut panel.tab.project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry;
        geometry.elements[2].visible = false;
        geometry.elements[2].locked = true;
        panel.width = 260.;
        panel.refresh();
        assert_eq!(normal_bars(&panel), 1);
        assert!(panel.tab.record().is_ok());
        panel.tab.project.pages[0]
            .sketch_mut(sketch)
            .unwrap()
            .geometry
            .constraints
            .remove(0);
        assert!(panel.tab.record().is_ok());
        panel.refresh();
        assert_eq!(normal_bars(&panel), 0);
        panel.tab.step(false).unwrap();
        panel.refresh();
        assert_eq!(normal_bars(&panel), 1);
        panel.tab.step(true).unwrap();
        panel.refresh();
        assert_eq!(normal_bars(&panel), 0);
    }

    /// Spec 031, FR-012: the symbol of the shape, in the colour of its type.
    #[test]
    fn the_icon_colour_shows_a_profile() {
        let mut project = sketchanova_doc::Project::new("Types");
        let sketch = project.pages[0].sketches()[0].sketch.id;
        let sketchanova_doc::Project { pages, ids, .. } = &mut project;
        let g = &mut pages[0].sketch_mut(sketch).unwrap().geometry;
        let at = |x: f64| sketchanova_geom::Point::new(x, 0.0);
        let line = g.add_line(ids, at(0.0), at(9.0)).unwrap();
        let [disc, helper, outer, hole] =
            [5.0, 6.0, 8.0, 7.0].map(|r| g.add_circle(ids, at(50.0), r).unwrap());
        for (id, name) in [(line, "Edge"), (disc, "Disc"), (helper, "Helper")] {
            g.element_mut(id).unwrap().name = name.into();
        }
        g.element_mut(helper).unwrap().style.construction = true;
        let (ring, _) = g.create_profile(ids, &[outer, hole]).unwrap();
        g.element_mut(ring).unwrap().name = "Ring".into();
        let mut panel = Panel::new(project);
        if !panel.is_open("Sketch 1") {
            panel.toggle(panel.pos("Sketch 1"));
        }
        for (name, role, colour) in [
            ("Edge", Role::Line, T.geometry_icon),
            ("Disc", Role::Circle, T.modify_icon),
            ("Helper", Role::Circle, T.geometry_icon),
            ("Ring", Role::Profile, T.modify_icon),
        ] {
            assert_eq!(panel.icon_tint(name), colour, "{name}");
            let texture = role
                .tree_texture(&panel.ctx, name == "Helper")
                .unwrap()
                .id();
            assert_eq!(panel.image(name).texture_id, texture, "{name}");
            // Each profile has a lock (FR-018).
            let y = Some(panel.pos(name).y);
            let lock = panel.role_pos(Role::Unlock, y);
            assert_eq!(lock.is_some(), colour == T.modify_icon, "{name}");
        }
        let y = Some(panel.pos("Disc").y);
        panel.press(panel.role_pos(Role::Unlock, y).unwrap());
        let locked = |panel: &Panel| {
            let views = panel.tab.project.pages[0].sketches();
            views[0].sketch.geometry.element(disc).unwrap().locked
        };
        assert!(locked(&panel));
        panel.press(panel.role_pos(Role::Lock, y).unwrap());
        assert!(!locked(&panel));
    }
}
