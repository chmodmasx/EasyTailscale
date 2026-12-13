//! Sidebar keyboard navigation only; never activates daemon mutations.
use crate::model::{Message, Page, ThemeChoice};
use iced::keyboard::{Event, Key, key::Named};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Page(Page),
    Theme(ThemeChoice),
}

const PREVIEW: &[Target] = &[
    Target::Page(Page::Devices),
    Target::Page(Page::Enrollment),
    Target::Theme(ThemeChoice::System),
    Target::Theme(ThemeChoice::Light),
    Target::Theme(ThemeChoice::Dark),
];
const LIVE: &[Target] = &[
    Target::Page(Page::Devices),
    Target::Page(Page::Diagnostics),
    Target::Page(Page::Transfers),
    Target::Theme(ThemeChoice::System),
    Target::Theme(ThemeChoice::Light),
    Target::Theme(ThemeChoice::Dark),
];

fn order(preview: bool) -> &'static [Target] {
    if preview { PREVIEW } else { LIVE }
}

#[derive(Default)]
pub struct Focus(Option<Target>);

impl Focus {
    pub fn step(&mut self, preview: bool, backward: bool) {
        let items = order(preview);
        let index = items.iter().position(|item| Some(*item) == self.0);
        let next = match (index, backward) {
            (Some(index), false) => (index + 1) % items.len(),
            (Some(index), true) => (index + items.len() - 1) % items.len(),
            (None, false) => 0,
            (None, true) => items.len() - 1,
        };
        self.0 = Some(items[next]);
    }

    pub fn clear(&mut self) {
        self.0 = None;
    }

    pub fn is(&self, target: Target) -> bool {
        self.0 == Some(target)
    }

    pub fn action(&self, preview: bool) -> Option<Message> {
        let target = self.0.filter(|target| order(preview).contains(target))?;
        Some(match target {
            Target::Page(page) => Message::Navigate(page),
            Target::Theme(choice) => Message::Theme(choice),
        })
    }
}

pub fn keyboard_message(event: Event) -> Option<Message> {
    let Event::KeyPressed {
        key: Key::Named(key),
        modifiers,
        repeat: false,
        ..
    } = event
    else {
        return None;
    };
    if modifiers.control() || modifiers.alt() || modifiers.logo() {
        return None;
    }
    match key {
        Named::Tab => Some(Message::FocusStep(modifiers.shift())),
        Named::Enter | Named::Space if !modifiers.shift() => Some(Message::FocusActivate),
        Named::Escape => Some(Message::FocusClear),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_focus_reaches_read_only_diagnostics() {
        let mut focus = Focus::default();
        focus.step(false, false);
        focus.step(false, false);
        assert!(matches!(
            focus.action(false),
            Some(Message::Navigate(Page::Diagnostics))
        ));
        assert!(focus.action(true).is_none());
    }

    #[test]
    fn live_focus_reaches_transfers_but_preview_does_not() {
        let mut focus = Focus::default();
        for _ in 0..3 {
            focus.step(false, false);
        }
        assert!(matches!(
            focus.action(false),
            Some(Message::Navigate(Page::Transfers))
        ));
        assert!(focus.action(true).is_none());
    }

    #[test]
    fn preview_focus_reaches_enrollment_and_live_focus_never_does() {
        let mut focus = Focus::default();
        assert!(focus.action(true).is_none());
        focus.step(true, false);
        assert!(matches!(
            focus.action(true),
            Some(Message::Navigate(Page::Devices))
        ));
        focus.step(true, false);
        assert!(matches!(
            focus.action(true),
            Some(Message::Navigate(Page::Enrollment))
        ));
        assert!(focus.action(false).is_none());
        focus.step(false, true);
        assert!(matches!(
            focus.action(false),
            Some(Message::Theme(ThemeChoice::Dark))
        ));
        focus.clear();
        assert!(focus.action(false).is_none());
    }
}
