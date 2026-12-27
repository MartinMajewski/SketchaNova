//! The page tabs on the top edge of the layer panel (spec 025). They show that the layer tree
//! belongs to one page. Two buttons scroll them if they do not fit (spec 027).
use crate::controls::{NameEdit, menu_buttons, name_field, rename_entry};
use crate::layers::Item;
use crate::scene_tree_icons::{Role, TARGET, icon_button};
use crate::theme::{DARK as T, decorate, display, menu_space};
use crate::{Guarded, Tab, ToolKind, cards, delete_page_lock, lock_reason};
use egui::{CornerRadius, Rect, RichText, Sense, Shape, Stroke, StrokeKind, UiBuilder, pos2, vec2};
use sketchanova_doc::{Id, Page};

const HEIGHT: f32 = 34.0;
/// The largest width of a tab (FR-008).
const MAX_WIDTH: f32 = 160.0;
const PADDING: f32 = 8.0;
const GAP: f32 = 2.0;
const RADIUS: u8 = 8;
/// The height of the page list before it scrolls.
const LIST_HEIGHT: f32 = 320.0;
/// A held scroll button makes its second step after this time, and then one for each `REPEAT`.
const HOLD: f64 = 0.4;
const REPEAT: f64 = 0.2;
/// The longest scroll animation of egui.
const ANIMATION: f64 = 0.3;

/// The state of the scroll buttons between two frames (spec 027).
#[derive(Clone, Copy, Default, PartialEq)]
struct Scroll {
    /// The nearest tab on the left and on the right that is not fully visible.
    hidden: [Option<usize>; 2],
    /// The scroll position of the tabs.
    offset: f32,
    /// The tab that the next frame scrolls into view.
    reveal: Option<usize>,
    /// The tab of the last step, its side, and the end of its animation.
    last: Option<(usize, usize, f64)>,
    /// The time of the next step of a held button.
    repeat: f64,
}

/// A button that scrolls the tabs to one `side`: 0 is left and 1 is right.
fn scroll_button(
    ui: &mut egui::Ui,
    side: usize,
    count: usize,
    scroll: &mut Scroll,
) -> egui::Response {
    let (role, name) = [
        (Role::ScrollBack, "Scroll back"),
        (Role::ScrollForward, "Scroll forward"),
    ][side];
    let hidden = scroll.hidden[side];
    let response = ui
        .scope(|ui| {
            // A button with the focus keeps it at its end. It is only dimmed there, so that one
            // more Enter does not go to the selected page.
            let id = ui.next_auto_id();
            let keep = hidden.is_none() && ui.memory(|m| m.has_focus(id));
            if keep {
                ui.multiply_opacity(ui.visuals().disabled_alpha());
            } else if hidden.is_none() {
                ui.disable();
            }
            let response = icon_button(ui, role, T.text, name);
            if keep {
                ui.ctx()
                    .accesskit_node_builder(response.id, |node| node.set_disabled());
            }
            response
        })
        .inner
        .on_hover_text(name)
        .on_disabled_hover_text(name);
    let (now, pressed, down, released) = ui.input(|i| {
        let p = &i.pointer;
        (
            i.time,
            p.primary_pressed(),
            p.primary_down(),
            p.any_released(),
        )
    });
    let step = if down && response.is_pointer_button_down_on() {
        let step = pressed || now >= scroll.repeat;
        if step {
            scroll.repeat = now + if pressed { HOLD } else { REPEAT };
        }
        let wait = (scroll.repeat - now).max(0.0);
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_secs_f64(wait));
        step
    } else {
        // The press made the step of the pointer. This is a key or a screen reader.
        response.clicked() && !released
    };
    let Some(hidden) = hidden.filter(|_| step) else {
        return response;
    };
    // During the animation of the last step, continue from its tab.
    let tab = match scroll.last {
        Some((tab, s, end)) if s == side && now < end => match side {
            0 => hidden.min(tab.saturating_sub(1)),
            _ => hidden.max(tab + 1).min(count.saturating_sub(1)),
        },
        _ => hidden,
    };
    scroll.reveal = Some(tab);
    scroll.last = Some((tab, side, now + ANIMATION));
    ui.ctx().request_repaint();
    response
}

/// The nearest tab on the left and on the right that is not fully visible, at the scroll position
/// `offset`. A deletion of pages can make the stored position too large.
fn hidden_tabs(widths: &[f32], offset: f32, view: f32) -> [Option<usize>; 2] {
    let content = widths.iter().map(|w| w + GAP).sum::<f32>() - GAP;
    let offset = offset.min((content - view).max(0.0));
    let mut hidden = [None; 2];
    let mut left = 0.0;
    for (i, width) in widths.iter().enumerate() {
        if left < offset - 0.5 {
            hidden[0] = Some(i);
        }
        if left + width > offset + view + 0.5 {
            hidden[1].get_or_insert(i);
        }
        left += width + GAP;
    }
    hidden
}

/// A change of the pages. The caller makes it after all cards, so one frame shows one page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PageAction {
    Show(usize),
    Select(usize),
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
    keys: bool,
    question: bool,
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
            let (action, active) = tabs(ui, row, tab, tool, keys, question);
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
    tab: &mut Tab,
    tool: Option<ToolKind>,
    keys: bool,
    question: bool,
) -> (Option<PageAction>, Option<f32>) {
    let mut action = None;
    let mut active_left = None;
    let count = tab.project.pages.len();
    let other = lock_reason(tool, false, Guarded::OtherPage);
    let rename_lock = lock_reason(tool, false, Guarded::PageChange);
    // A press and not a click, because a drag also ends the selection of a page (FR-016).
    let press = ui.input(|i| {
        i.pointer
            .interact_pos()
            .filter(|_| !question && i.pointer.any_pressed())
    });
    let pressed_in = |rect: Rect| press.is_some_and(|p| rect.contains(p));
    let mut keep_selection = false;
    let mut edit = tab.name_edit.take();
    let text = |i: usize, width: f32| {
        let colour = if i == tab.page { T.text } else { T.text_dim };
        egui::WidgetText::from(RichText::new(title(tab, i)).color(colour)).into_galley(
            ui,
            Some(egui::TextWrapMode::Truncate),
            width - PADDING - TARGET,
            display(12.),
        )
    };
    // The exact widths give the space for the other buttons in the same frame.
    let button = TARGET;
    // A tab with the text field for a new name has the full width.
    let edited = edit.as_ref().filter(|e| e.in_tree);
    let edited = edited
        .filter(|e| e.item == Item::Node(e.page))
        .map(|e| e.page);
    let edited = tab.project.pages.iter().position(|p| Some(p.id) == edited);
    let width = |i: usize, name: &egui::Galley, most: f32| match edited == Some(i) {
        true => most.min(MAX_WIDTH),
        false => tab_width(name),
    };
    let widths = (0..count).map(|i| width(i, &text(i, MAX_WIDTH), MAX_WIDTH) + GAP);
    let total: f32 = widths.sum();
    let fixed = 2.0 * button + GAP;
    let available = row.width() - fixed;
    let overflow = total > available;
    let scroll_space = if overflow { button + GAP } else { 0.0 };
    let space = available - 2.0 * scroll_space;
    let names: Vec<_> = (0..count)
        .map(|i| {
            let name = text(i, space.min(MAX_WIDTH));
            (width(i, &name, space), name)
        })
        .collect();

    // The tab scrolls into view after a change of the project, the page or a width (FR-007).
    let key = egui::Id::unique("page_tabs_shown");
    // A longer name also moves the menu button.
    let width = names.get(tab.page).map_or(0.0, |n| n.0);
    let shown = (tab.uid, tab.page_id(), space.to_bits(), width.to_bits());
    let scroll = ui.data(|d| d.get_temp::<(u64, Option<Id>, u32, u32)>(key)) != Some(shown);
    ui.data_mut(|d| d.insert_temp(key, shown));

    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let scroll_key = egui::Id::unique("page_tabs_scroll").with(tab.uid);
    let before: Scroll = ui.data(|d| d.get_temp(scroll_key)).unwrap_or_default();
    let mut state = before;
    let widths: Vec<f32> = names.iter().map(|n| n.0).collect();
    let mut start = row.min;
    let view = total.min(space);
    if overflow {
        // The pages can be different from the last frame.
        state.hidden = hidden_tabs(&widths, state.offset, view);
        let place = row.with_max_x(row.left() + button);
        ui.scope_builder(UiBuilder::new().max_rect(place).layout(layout), |ui| {
            let response = scroll_button(ui, 0, count, &mut state);
            keep_selection |= pressed_in(response.rect);
        });
        start.x += scroll_space;
    }
    let reveal = state.reveal.take();
    let view = Rect::from_min_size(start, vec2(view, HEIGHT));
    let mut offset = 0.0;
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
                offset = ui.clip_rect().left() - ui.max_rect().left();
                for (i, (width, galley)) in names.into_iter().enumerate() {
                    let active = i == tab.page;
                    let Some(page) = tab.project.pages.get(i) else {
                        continue;
                    };
                    let id = egui::Id::unique(("page_tab", tab.uid, page.id));
                    let selected = active && tab.selected_page == Some(page.id);
                    let lock = other.filter(|_| !active);
                    let elided = galley.elided;
                    let (rect, response) = ui
                        .add_enabled_ui(lock.is_none(), |ui| {
                            page_tab(ui, id, galley, width, active, selected)
                        })
                        .inner;
                    let name = title(tab, i);
                    response.widget_info(|| {
                        let enabled = lock.is_none();
                        egui::WidgetInfo::selected(egui::Role::Button, enabled, selected, &name)
                    });
                    if active {
                        active_left = Some(rect.left().max(view.left()));
                    }
                    // A scroll button has priority in the frame of a change of the page.
                    let show = active && scroll && reveal.is_none();
                    if response.gained_focus() || show || reveal == Some(i) {
                        ui.scroll_to_rect(rect, None);
                    }
                    let mut choice = None;
                    if response.clicked()
                        && (keys || response.clicked_by(egui::PointerButton::Primary))
                    {
                        if !selected {
                            action = Some(PageAction::Select(i));
                        } else if keys && rename_lock.is_none() {
                            choice = Some(MenuChoice::Rename);
                        }
                    }
                    // Before the menu button, because the last part gives the position of the next tab.
                    if edited == Some(i)
                        && let Some(page) = tab.project.pages.get_mut(i)
                    {
                        if edit.as_ref().is_some_and(|e| e.start) {
                            ui.scroll_to_rect(rect, None);
                        }
                        let (id, field) = (page.id, response.rect.shrink(4.0));
                        ui.scope_builder(UiBuilder::new().max_rect(field).layout(layout), |ui| {
                            name_field(ui, &mut page.name, id, Item::Node(id), true, &mut edit)
                        });
                    }
                    keep_selection |= selected && pressed_in(rect.intersect(ui.clip_rect()));
                    if let Some(shown) =
                        egui::Popup::context_menu(&response).show(|ui| page_menu(ui, count, tool))
                    {
                        keep_selection |= selected && pressed_in(shown.response.rect);
                        choice = choice.or(shown.inner);
                    }
                    let place = rect.with_min_x(rect.right() - TARGET);
                    let builder = UiBuilder::new().id_salt(id).max_rect(place).layout(layout);
                    let label = format!("Page menu \"{name}\"");
                    let menu = ui
                        .scope_builder(builder, |ui| {
                            icon_button(ui, Role::Caret, T.text_dim, &label)
                        })
                        .inner;
                    if menu.gained_focus() {
                        ui.scroll_to_rect(rect, None);
                    }
                    if let Some(shown) =
                        egui::Popup::menu(&menu).show(|ui| page_menu(ui, count, tool))
                    {
                        keep_selection |= selected && pressed_in(shown.response.rect);
                        choice = choice.or(shown.inner);
                    }
                    menu.on_hover_text("Page menu");
                    let Some(page) = tab.project.pages.get(i) else {
                        continue;
                    };
                    match choice {
                        Some(MenuChoice::Rename) => {
                            edit = Some(rename(page));
                        }
                        Some(MenuChoice::Delete) => action = Some(PageAction::Delete(i)),
                        None => {}
                    }
                    if edited == Some(i) {
                        continue;
                    }
                    let response = response.on_disabled_hover_text(lock.unwrap_or_default());
                    if elided {
                        response.on_hover_text(name);
                    }
                }
            });
    });

    // The tabs that are not fully visible, for the scroll buttons of the next frame.
    state.offset = offset;
    state.hidden = match overflow {
        true => hidden_tabs(&widths, offset, view.width()),
        false => [None; 2],
    };

    let right = row.with_min_x(row.right() - fixed - scroll_space);
    ui.scope_builder(UiBuilder::new().max_rect(right).layout(layout), |ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        if overflow {
            let response = scroll_button(ui, 1, count, &mut state);
            keep_selection |= pressed_in(response.rect);
        }
        let list = icon_button(ui, Role::List, T.text, "Page list");
        egui::Popup::menu(&list).show(|ui| {
            menu_space(ui);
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
    if state.hidden != before.hidden {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(scroll_key, state));
    if press.is_some() && !keep_selection && tab.selected_page.take().is_some() {
        ui.ctx().request_repaint();
    }
    tab.name_edit = edit;
    (action, active_left)
}

/// Starts a name edit in the page tab.
pub(crate) fn rename(page: &Page) -> NameEdit {
    NameEdit {
        page: page.id,
        item: Item::Node(page.id),
        before: page.name.clone(),
        in_tree: true,
        start: true,
        seen: true,
    }
}

#[derive(Clone, Copy)]
enum MenuChoice {
    Rename,
    Delete,
}

/// The menu of a page tab (FR-005a).
fn page_menu(ui: &mut egui::Ui, count: usize, tool: Option<ToolKind>) -> Option<MenuChoice> {
    menu_buttons(ui);
    let mut choice = None;
    if rename_entry(
        ui,
        Some("Enter"),
        lock_reason(tool, false, Guarded::PageChange),
    ) {
        choice = Some(MenuChoice::Rename);
    }
    let shortcut = crate::canvas::command_key(ui, egui::Key::Backspace);
    if crate::delete_entry(ui, "Delete", Some(&shortcut), delete_page_lock(count, tool)) {
        choice = Some(MenuChoice::Delete);
    }
    if choice.is_some() {
        ui.close();
    }
    choice
}

/// The part with the name is never too small for a click.
fn tab_width(name: &egui::Galley) -> f32 {
    (PADDING + name.size().x.ceil()).max(TARGET) + TARGET
}

/// Returns the full tab, and the response of its part without the menu button.
fn page_tab(
    ui: &mut egui::Ui,
    id: egui::Id,
    galley: std::sync::Arc<egui::Galley>,
    width: f32,
    active: bool,
    selected: bool,
) -> (Rect, egui::Response) {
    let (_, rect) = ui.allocate_space(vec2(width, HEIGHT));
    let name = rect.with_max_x(rect.right() - TARGET);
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
        // A selected tab has the ice blue line at all three sides (spec 027, FR-015).
        let (edge, face) = match selected {
            true => (T.selection_edge, T.accent_soft),
            false => (T.border, T.card),
        };
        painter.rect_filled(rect, round, edge);
        let line = Rect::from_min_size(rect.min, vec2(rect.width(), f32::from(RADIUS)));
        let top = painter.with_clip_rect(line.intersect(ui.clip_rect()));
        top.rect_filled(rect, round, T.selection_edge);
        let fill = Rect::from_min_max(rect.min + vec2(1.0, 2.0), rect.max + vec2(-1.0, 1.0));
        painter.rect_filled(fill, round, face);
    } else if response.hovered() {
        painter.rect_filled(rect.shrink2(vec2(0.0, 3.0)), 6, T.row_hover_fill);
    }
    if selected {
        // The clip removes the lower edge of the glow, so the tab stays open to the card. The glow
        // starts on the second row of the upper line, so there is no second line.
        let frame = Rect::from_min_max(rect.min + vec2(0.0, 1.0), rect.max + vec2(0.0, HEIGHT));
        // As low as the fill, which covers the card border by one point.
        painter
            .with_clip_rect(rect.with_max_y(rect.bottom() + 1.0))
            .extend(crate::theme::glow_rounded(frame, f32::from(RADIUS)));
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
