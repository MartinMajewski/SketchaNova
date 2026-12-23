//! The sequence of the input (spec 022, research R9). egui gives all events of a frame together.
//! A text, a key and a click in one frame would thus lose their sequence, and two actions could
//! become one step. This queue gives each action its own frame.
use egui::{Event, Key};
use std::collections::VecDeque;

#[derive(Default)]
pub struct InputQueue(VecDeque<Event>);

/// An event that can start or end an action. Text has no own frame, so fast typing has no delay.
fn is_action(event: &Event) -> bool {
    match event {
        Event::PointerButton { .. } | Event::Copy | Event::Cut | Event::Paste(_) => true,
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
                    Key::Enter | Key::Tab | Key::Escape | Key::Delete | Key::Backspace
                )
        }
        _ => false,
    }
}

impl InputQueue {
    pub fn extend(&mut self, events: impl IntoIterator<Item = Event>) {
        self.0.extend(events);
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The events of the next frame: one action with the pointer movement before it, or all
    /// events before the next action.
    pub fn next_frame(&mut self) -> Vec<Event> {
        let mut out = Vec::new();
        while let Some(event) = self.0.front() {
            let action = is_action(event);
            let other = |e: &Event| !matches!(e, Event::PointerMoved(_) | Event::MouseMoved(_));
            if action && out.iter().any(other) {
                break;
            }
            out.extend(self.0.pop_front());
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
        queue.extend(frames.concat());
        for frame in frames {
            assert_eq!(queue.next_frame(), frame);
        }
        assert!(queue.is_empty() && queue.next_frame().is_empty());
    }
}
