//! The page tabs on the top edge of the layer panel (spec 025). They show that the layer tree
//! belongs to one page.
use crate::scene_tree_icons::{Role, TARGET, icon_button};
use crate::theme::{DARK as T, decorate, display};
use crate::{Guarded, Tab, ToolKind, cards, delete_page_lock, lock_reason};
use egui::{CornerRadius, Rect, RichText, Sense, Shape, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use sketchanova_doc::Id;

const HEIGHT: f32 = 34.0;
/// The largest width of a tab (FR-008).
const MAX_WIDTH: f32 = 160.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 2.0;
const RADIUS: u8 = 8;
/// The height of the page list before it scrolls.
const LIST_HEIGHT: f32 = 320.0;

/// A change of the pages. The caller makes it after all cards, so one frame shows one page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PageAction {
    Show(usize),
    Add,
    Delete(usize),
}

/// The layer card with the page tabs above it, in the space `outer`. Returns the rectangle of the
/// card without the tabs. All parts are in one area, so the active tab always covers the border.
pub fn card(
    ctx: &egui::Context,
    outer: Rect,
    tab: &mut Tab,
    tool: Option<ToolKind>,
    add: impl FnOnce(&mut egui::Ui, &mut Tab),
) -> (Rect, Option<PageAction>) {
    let margin = f32::from(cards::CARD_MARGIN);
    let row = Rect::from_min_size(outer.min, vec2(outer.width(), HEIGHT));
    let inner = Rect::from_min_max(pos2(outer.left(), row.bottom()), outer.max).shrink(margin);
    let area = egui::Area::new(egui::Id::unique("layers"))
        .fixed_pos(outer.min)
        .constrain(false)
        .show(ctx, |ui| {
            // The frame is below the tabs, but its size and its corner come later.
            let background = ui.painter().add(Shape::Noop);
            let (action, active) = tabs(ui, row, tab, tool);
            let content = ui.scope_builder(UiBuilder::new().max_rect(inner), |ui| {
                ui.set_width(inner.width());
                ui.set_max_height(inner.height());
                add(ui, tab);
            });
            let rect = content.response.rect.expand(margin);
            let mut frame = cards::card_frame();
            if active.is_some_and(|x| x < rect.left() + f32::from(T.card_radius)) {
                frame.corner_radius.nw = 0;
            }
            ui.painter()
                .set(background, frame.paint(content.response.rect));
            (rect, action)
        });
    area.inner
}

/// The name on a tab and in the list. A page without a name needs a text to click.
pub fn title(tab: &Tab, i: usize) -> String {
    let name = tab.project.pages.get(i).map_or("", |p| p.name.trim());
    if name.is_empty() {
        format!("Page {}", i + 1)
    } else {
        name.to_owned()
    }
}

/// Returns also the left edge of the active tab.
fn tabs(
    ui: &mut egui::Ui,
    row: Rect,
    tab: &Tab,
    tool: Option<ToolKind>,
) -> (Option<PageAction>, Option<f32>) {
    let mut action = None;
    let mut active_left = None;
    let count = tab.project.pages.len();
    let other = lock_reason(tool, false, Guarded::OtherPage);
    // The X has the right end of a tab. The last page has no X.
    let end = if count > 1 { TARGET } else { PADDING };
    let text = |i: usize, width: f32| {
        let colour = if i == tab.page { T.text } else { T.text_dim };
        egui::WidgetText::from(RichText::new(title(tab, i)).color(colour)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            width - PADDING - end,
            display(12.),
        )
    };
    // The exact widths give the space for the page list button in the same frame.
    let button = TARGET;
    let total: f32 = (0..count)
        .map(|i| tab_width(&text(i, MAX_WIDTH), end) + GAP)
        .sum();
    let overflow = total > row.width() - button;
    let space = row.width() - button - if overflow { button + GAP } else { 0.0 };
    let names: Vec<_> = (0..count).map(|i| text(i, space.min(MAX_WIDTH))).collect();

    // The tab scrolls into view after a change of the project, the page or a width (FR-007).
    let key = egui::Id::unique("page_tabs_shown");
    // A longer name also moves the X.
    let width = names.get(tab.page).map_or(0.0, |g| tab_width(g, end));
    let shown = (tab.uid, tab.page_id(), space.to_bits(), width.to_bits());
    let scroll = ui.data(|d| d.get_temp::<(u64, Option<Id>, u32, u32)>(key)) != Some(shown);
    ui.data_mut(|d| d.insert_temp(key, shown));

    let view = Rect::from_min_size(row.min, vec2(total.min(space), HEIGHT));
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.scope_builder(UiBuilder::new().max_rect(view).layout(layout), |ui| {
        // The usual wheel also moves the tabs.
        ui.style_mut().always_scroll_the_only_direction = true;
        ui.spacing_mut().item_spacing.x = GAP;
        egui::ScrollArea::horizontal()
            .id_salt(tab.uid)
            .auto_shrink([false, true])
            .max_width(view.width())
            .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
            .show(ui, |ui| {
                for (i, galley) in names.into_iter().enumerate() {
                    let active = i == tab.page;
                    let lock = other.filter(|_| !active);
                    let elided = galley.elided;
                    let (rect, response) = ui
                        .add_enabled_ui(lock.is_none(), |ui| page_tab(ui, galley, active, end))
                        .inner;
                    let name = title(tab, i);
                    response.widget_info(|| {
                        let enabled = lock.is_none();
                        egui::WidgetInfo::selected(egui::Role::Button, enabled, active, &name)
                    });
                    if active {
                        active_left = Some(rect.left().max(view.left()));
                    }
                    if response.gained_focus() || (active && scroll) {
                        ui.scroll_to_rect(rect, None);
                    }
                    if response.clicked() && !active {
                        action = Some(PageAction::Show(i));
                    }
                    let lock_delete = delete_page_lock(count, tool);
                    response.context_menu(|ui| {
                        if crate::delete_entry(ui, "Delete This Page", None, lock_delete) {
                            action = Some(PageAction::Delete(i));
                            ui.close();
                        }
                    });
                    if count > 1 {
                        let place = rect.with_min_x(rect.right() - end);
                        let label = format!("Delete page \"{name}\"");
                        let builder = UiBuilder::new().max_rect(place).layout(layout);
                        let close = ui.scope_builder(builder, |ui| {
                            ui.add_enabled_ui(lock_delete.is_none(), |ui| {
                                icon_button(ui, Role::Close, T.text_dim, &label)
                            })
                            .inner
                            .on_hover_text("Delete page")
                            .on_disabled_hover_text(lock_delete.unwrap_or_default())
                        });
                        if close.inner.gained_focus() {
                            ui.scroll_to_rect(rect, None);
                        }
                        if close.inner.clicked() {
                            action = Some(PageAction::Delete(i));
                        }
                    }
                    let response = response.on_disabled_hover_text(lock.unwrap_or_default());
                    if elided {
                        response.on_hover_text(name);
                    }
                }
            });
    });

    let right = Rect::from_min_max(pos2(view.right(), row.top()), row.max);
    ui.scope_builder(UiBuilder::new().max_rect(right).layout(layout), |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        if overflow {
            let list = icon_button(ui, Role::Caret, T.text, "Page list");
            egui::Popup::menu(&list).show(|ui| {
                egui::ScrollArea::vertical()
                    .max_height(LIST_HEIGHT)
                    .show(ui, |ui| {
                        for i in 0..count {
                            let active = i == tab.page;
                            let mark = if active {
                                Role::Current.atom(ui, None)
                            } else {
                                let size = egui::Vec2::splat(crate::scene_tree_icons::SIZE);
                                egui::Atom::paint(size, |_: &egui::Ui, _| {})
                            };
                            let entry = egui::Button::selectable(active, (mark, title(tab, i)));
                            let lock = other.filter(|_| !active);
                            let response = ui
                                .add_enabled(lock.is_none(), entry)
                                .on_disabled_hover_text(lock.unwrap_or_default());
                            decorate(ui, &response, active);
                            if response.clicked() {
                                action = (!active).then_some(PageAction::Show(i));
                                ui.close();
                            }
                        }
                    });
            });
            list.on_hover_text("Page list");
        }
        let lock = lock_reason(tool, false, Guarded::PageChange);
        let add = ui
            .add_enabled_ui(lock.is_none(), |ui| {
                icon_button(ui, Role::Add, T.text, "Add page")
            })
            .inner
            .on_hover_text("Add page")
            .on_disabled_hover_text(lock.unwrap_or_default());
        if add.clicked() {
            action = Some(PageAction::Add);
        }
    });
    (action, active_left)
}

/// The part with the name is never too small for a click.
fn tab_width(name: &egui::Galley, end: f32) -> f32 {
    (PADDING + name.size().x.ceil()).max(TARGET) + end
}

/// Returns the full tab, and the response of its part without the X. The X thus never gives its
/// click to the tab, also if it is disabled.
fn page_tab(
    ui: &mut egui::Ui,
    galley: std::sync::Arc<egui::Galley>,
    active: bool,
    end: f32,
) -> (Rect, egui::Response) {
    let size = vec2(tab_width(&galley, end), HEIGHT);
    let (id, rect) = ui.allocate_space(size);
    let close = if end < TARGET { 0.0 } else { end };
    let name = rect.with_max_x(rect.right() - close);
    let response = ui.interact(name, id, Sense::click());
    let painter = ui.painter();
    let round = CornerRadius {
        nw: RADIUS,
        ne: RADIUS,
        sw: 0,
        se: 0,
    };
    if active {
        // The border at three sides, the line at the top, and the fill down over the card border.
        painter.rect_filled(rect, round, T.border);
        let line = Rect::from_min_size(rect.min, vec2(rect.width(), f32::from(RADIUS)));
        let top = painter.with_clip_rect(line.intersect(ui.clip_rect()));
        top.rect_filled(rect, round, T.selection_edge);
        let fill = Rect::from_min_max(rect.min + vec2(1.0, 2.0), rect.max + vec2(-1.0, 1.0));
        painter.rect_filled(fill, round, T.card);
    } else if response.hovered() {
        painter.rect_filled(rect.shrink2(vec2(0.0, 3.0)), 6, T.row_hover_fill);
    }
    if response.has_focus() {
        painter.rect_stroke(
            name.shrink(4.0),
            3,
            Stroke::new(1.0, T.text),
            StrokeKind::Inside,
        );
    }
    let at = pos2(
        rect.left() + PADDING,
        rect.center().y - galley.size().y / 2.0,
    );
    painter.galley(at, galley, T.text);
    (rect, response)
}
