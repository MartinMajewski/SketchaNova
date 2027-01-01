//! The sequence of the input (spec 022, research R9). egui gives all events of a frame together.
//! A text, a key and a click in one frame would thus lose their sequence, and two actions could
//! become one step. This queue gives each action its own frame.
use crate::menu_bar::MenuAction;
use egui::{Event, Key, RawInput};
use std::collections::VecDeque;

enum Item {
    Window(Option<f64>, Event),
    Menu(MenuAction),
    Close,
}

#[derive(Default)]
pub struct InputQueue {
    waiting: VecDeque<Item>,
    // Keep the frame until the window reads it. A hidden window repeats its events.
    given: usize,
    finish: Option<egui::Id>,
    blocked: bool,
    external: bool,
    // The clipboard reply completes the Paste command before the next action.
    paste_requested: bool,
}

#[derive(Default)]
pub struct Frame {
    pub finishing: bool,
    pub close: bool,
    pub menu: Option<MenuAction>,
}

/// An event that can start or end an action. Text has no own frame, so fast typing has no delay.
fn is_action(event: &Event) -> bool {
    match event {
        Event::PointerButton { .. }
        | Event::Copy
        | Event::Cut
        | Event::Paste(_)
        | Event::MiddleClickPaste { .. } => true,
        Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } => {
            modifiers.command
                || modifiers.ctrl
                || matches!(
                    key,
                    Key::Enter
                        | Key::Tab
                        | Key::Escape
                        | Key::Delete
                        | Key::Backspace
                        | Key::ArrowUp
                        | Key::ArrowDown
                )
        }
        _ => false,
    }
}

impl InputQueue {
    /// Append the window events, menu commands and close request in that order.
    /// Keep the items until the interface reads the frame.
    pub fn divide(
        &mut self,
        raw: &mut RawInput,
        commands: impl IntoIterator<Item = MenuAction>,
        busy: bool,
        field: Option<&egui::Response>,
    ) {
        raw.events.drain(..self.given.min(raw.events.len()));
        self.given = 0;
        self.external = false;
        let reply = |e: &Event| matches!(e, Event::Paste(_));
        if std::mem::take(&mut self.paste_requested)
            && let Some(i) = raw.events.iter().position(reply)
        {
            self.waiting
                .push_front(Item::Window(raw.time, raw.events.remove(i)));
        }
        for event in raw.events.drain(..) {
            if !self.repeats(&event) {
                self.waiting.push_back(Item::Window(raw.time, event));
            }
        }
        self.waiting.extend(commands.into_iter().map(Item::Menu));
        if raw.viewport().close_requested()
            && !self.waiting.iter().any(|e| matches!(e, Item::Close))
        {
            self.waiting.push_back(Item::Close);
        }
        self.prepare(raw, busy, field);
    }

    fn prepare(&mut self, raw: &mut RawInput, busy: bool, field: Option<&egui::Response>) {
        self.blocked = false;
        // A release can end the drag. Keep the menu command ahead of all later commands.
        if busy && matches!(self.waiting.front(), Some(Item::Menu(_))) {
            let Some(i) = self.waiting.iter().position(|e| {
                matches!(
                    e,
                    Item::Close
                        | Item::Window(
                            _,
                            Event::PointerButton { pressed: false, .. }
                                | Event::PointerMoved(_)
                                | Event::MouseMoved(_)
                                | Event::PointerGone
                        )
                )
            }) else {
                self.blocked = true;
                return;
            };
            if let Some(item) = self.waiting.remove(i) {
                self.waiting.push_front(item);
            }
        }
        self.window_events(raw);
        self.given = raw.events.len();
        self.external = self.given == 0 && !self.waiting.is_empty();
        if let Some(field) = field
            && self.ends_edit(raw, field)
        {
            self.external = false;
            raw.events.clear();
            self.given = 0;
            self.finish = Some(field.id);
        }
    }

    fn window_events(&self, raw: &mut RawInput) {
        let moves = |e: &Event| matches!(e, Event::PointerMoved(_) | Event::MouseMoved(_));
        for item in &self.waiting {
            let Item::Window(time, event) = item else {
                break;
            };
            let action = is_action(event);
            if (action && raw.events.iter().any(|e| !moves(e)))
                || (moves(event)
                    && raw
                        .events
                        .iter()
                        .any(|e| matches!(e, Event::Zoom(_) | Event::MouseWheel { .. })))
            {
                break;
            }
            raw.events.push(event.clone());
            raw.time = *time;
            if action {
                break;
            }
        }
    }

    fn ends_edit(&self, raw: &RawInput, field: &egui::Response) -> bool {
        match self.waiting.front() {
            Some(Item::Close) => true,
            Some(Item::Menu(a)) => !a.edits_text(),
            _ => raw.events.iter().any(|e| match e {
                Event::PointerButton {
                    pos, pressed: true, ..
                } => !field.interact_rect.contains(*pos),
                Event::Key {
                    key,
                    modifiers,
                    pressed: true,
                    ..
                } => modifiers.command && crate::menu_bar::ends_edit(*key, *modifiers),
                _ => false,
            }),
        }
    }

    pub fn read(&mut self, ctx: &egui::Context) -> Frame {
        let mut frame = Frame::default();
        if let Some(id) = self.finish.take() {
            ctx.memory_mut(|m| m.surrender_focus(id));
            frame.finishing = true;
        } else if self.given > 0 {
            self.waiting.drain(..self.given);
            self.given = 0;
        } else if std::mem::take(&mut self.external) {
            match self.waiting.pop_front() {
                Some(Item::Close) => frame.close = true,
                Some(Item::Menu(action)) => frame.menu = Some(action),
                _ => {}
            }
        }
        frame
    }

    pub fn request_paste(&mut self) {
        self.paste_requested = true;
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.len() == self.given
    }

    pub fn needs_frame(&self) -> bool {
        !self.blocked && !self.is_empty()
    }

    #[cfg(target_os = "macos")]
    pub fn has_menu(&self) -> bool {
        self.waiting.iter().any(|e| matches!(e, Item::Menu(_)))
    }

    fn repeats(&self, event: &Event) -> bool {
        let Event::Key {
            key, repeat: true, ..
        } = event
        else {
            return false;
        };
        is_action(event) && self.waiting.iter().any(|e| {
            matches!(e, Item::Window(_, Event::Key { key: k, pressed: true, .. }) if k == key)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Modifiers, PointerButton, Pos2};

    #[test]
    fn each_action_has_its_own_frame_and_the_sequence_stays() {
        let key = |key, pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let button = |pressed| Event::PointerButton {
            pos: Pos2::ZERO,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let text = |t: &str| Event::Text(t.to_owned());
        let moved = Event::PointerMoved(Pos2::ZERO);
        let frames = [
            vec![key(Key::A, true), text("a"), key(Key::A, false), text("b")],
            vec![key(Key::Enter, true)],
            vec![key(Key::Enter, false)],
            vec![key(Key::Tab, true)],
            vec![text("c"), moved.clone()],
            vec![button(true)],
            vec![moved, button(false)],
            vec![Event::Paste("d".into())],
        ];
        let mut queue = InputQueue::default();
        let mut raw = RawInput {
            events: frames.concat(),
            time: Some(1.0),
            ..Default::default()
        };
        for (i, frame) in frames.into_iter().enumerate() {
            queue.divide(&mut raw, [], false, None);
            // All events arrived at the same time.
            assert_eq!((&raw.events, raw.time), (&frame, Some(1.0)));
            // A hidden window does not read the events: the same frame comes again.
            if i % 2 == 0 {
                queue.divide(&mut raw, [], false, None);
                assert_eq!(raw.events, frame);
            }
            queue.read(&egui::Context::default());
            raw = RawInput {
                time: Some(2.0),
                ..Default::default()
            };
        }
        assert!(queue.is_empty());
        queue.divide(&mut raw, [], false, None);
        assert_eq!((raw.events.len(), raw.time), (0, Some(2.0)));
    }

    #[test]
    fn a_held_key_does_not_fill_the_queue() {
        let key = |repeat| Event::Key {
            key: Key::Z,
            physical_key: None,
            pressed: true,
            repeat,
            modifiers: Modifiers::COMMAND,
        };
        let mut queue = InputQueue::default();
        let mut raw = RawInput {
            events: vec![key(false), key(true), key(true)],
            ..Default::default()
        };
        queue.divide(&mut raw, [], false, None);
        assert_eq!(raw.events, [key(false)]);
        assert!(queue.is_empty());
        // Two presses of the user are two actions.
        queue.read(&egui::Context::default());
        raw.events = vec![key(false), key(false)];
        queue.divide(&mut raw, [], false, None);
        assert!(!queue.is_empty());
    }

    #[test]
    fn a_zoom_stays_at_its_pointer_position() {
        let mut queue = InputQueue::default();
        let moved = Event::PointerMoved(Pos2::ZERO);
        let mut raw = RawInput {
            events: vec![moved.clone(), Event::Zoom(1.5), moved.clone()],
            ..Default::default()
        };
        queue.divide(&mut raw, [], false, None);
        assert_eq!(raw.events, [moved, Event::Zoom(1.5)]);
    }
}
