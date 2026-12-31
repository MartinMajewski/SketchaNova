//! The sequence of the input (spec 022, research R9). egui gives all events of a frame together.
//! A text, a key and a click in one frame would thus lose their sequence, and two actions could
//! become one step. This queue gives each action its own frame.
use egui::{Event, Key, RawInput};
use std::collections::VecDeque;

/// An event and the time of its arrival. A late frame must not make a long click of a short one.
type Timed = (Option<f64>, Event);

#[derive(Default)]
pub struct InputQueue {
    waiting: VecDeque<Timed>,
    /// The events of the last frame, until the user interface reads them.
    given: Vec<Timed>,
    /// End the edit only when the window reads the frame.
    finish: Option<egui::Id>,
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
    /// Takes the new events and leaves the events of the next frame in `raw`.
    pub fn divide(&mut self, raw: &mut RawInput) {
        // A hidden window has no user interface. eframe then gives the same events again, before
        // the new ones.
        let again = self.given.len().min(raw.events.len());
        raw.events.drain(..again);
        for event in self.given.drain(..).rev() {
            self.waiting.push_front(event);
        }
        for event in raw.events.drain(..) {
            // A held key must stop when the user releases it, also if the frames are slow.
            if !self.repeats(&event) {
                self.waiting.push_back((raw.time, event));
            }
        }
        self.given = self.next_frame();
        raw.events = self.given.iter().map(|(_, event)| event.clone()).collect();
        if let Some((time, _)) = self.given.last() {
            raw.time = *time;
        }
    }

    /// Leave the action in the queue. The field reads its text on loss of focus.
    pub fn finish_number(&mut self, raw: &mut RawInput, field: &egui::Response) {
        let leave = raw.events.iter().any(|event| match event {
            Event::PointerButton {
                pos, pressed: true, ..
            } => !field.rect.contains(*pos),
            Event::Key {
                key,
                modifiers,
                pressed: true,
                ..
            } => modifiers.command && crate::menu_bar::ends_edit(*key, *modifiers),
            _ => false,
        });
        if leave {
            for event in self.given.drain(..).rev() {
                self.waiting.push_front(event);
            }
            raw.events.clear();
            self.finish = Some(field.id);
        }
    }

    /// The user interface read the events of this frame.
    pub fn read(&mut self, ctx: &egui::Context) {
        if let Some(id) = self.finish.take() {
            ctx.memory_mut(|m| m.surrender_focus(id));
        }
        self.given.clear();
    }

    /// The press that ends the edit can also start a project step.
    pub fn press_waits(&self) -> bool {
        self.waiting
            .iter()
            .find(|(_, e)| is_action(e))
            .is_some_and(|(_, e)| matches!(e, Event::PointerButton { pressed: true, .. }))
    }

    pub fn is_empty(&self) -> bool {
        self.waiting.is_empty()
    }

    /// True for a repeated action key if the same key waits already.
    fn repeats(&self, event: &Event) -> bool {
        let Event::Key {
            key, repeat: true, ..
        } = event
        else {
            return false;
        };
        let same = |e: &Event| matches!(e, Event::Key { key: k, pressed: true, .. } if k == key);
        is_action(event) && self.waiting.iter().any(|(_, e)| same(e))
    }

    /// One action with the pointer movement before it, or all events before the next action.
    fn next_frame(&mut self) -> Vec<Timed> {
        let mut out: Vec<Timed> = Vec::new();
        while let Some((_, event)) = self.waiting.front() {
            let action = is_action(event);
            let moves = |e: &Event| matches!(e, Event::PointerMoved(_) | Event::MouseMoved(_));
            // A zoom belongs to the pointer position before the next movement.
            let zoomed = |(_, e): &Timed| matches!(e, Event::Zoom(_) | Event::MouseWheel { .. });
            if (action && out.iter().any(|(_, e)| !moves(e)))
                || (moves(event) && out.iter().any(zoomed))
            {
                break;
            }
            out.extend(self.waiting.pop_front());
            if action {
                break;
            }
        }
        out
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
            queue.divide(&mut raw);
            // All events arrived at the same time.
            assert_eq!((&raw.events, raw.time), (&frame, Some(1.0)));
            // A hidden window does not read the events: the same frame comes again.
            if i % 2 == 0 {
                queue.divide(&mut raw);
                assert_eq!(raw.events, frame);
            }
            queue.read(&egui::Context::default());
            raw = RawInput {
                time: Some(2.0),
                ..Default::default()
            };
        }
        assert!(queue.is_empty());
        queue.divide(&mut raw);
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
        queue.divide(&mut raw);
        assert_eq!(raw.events, [key(false)]);
        assert!(queue.is_empty());
        // Two presses of the user are two actions.
        queue.read(&egui::Context::default());
        raw.events = vec![key(false), key(false)];
        queue.divide(&mut raw);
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
        queue.divide(&mut raw);
        assert_eq!(raw.events, [moved, Event::Zoom(1.5)]);
    }
}
