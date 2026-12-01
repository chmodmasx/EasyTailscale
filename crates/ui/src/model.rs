//! Local demo presentation state. No operational networking.
use iced::{theme::Mode, widget::qr_code};

pub const SAMPLE: &str = "https://example.invalid/easy-tailscale-smoke";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeChoice {
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Devices,
    Enrollment,
}

#[derive(Clone, Debug)]
pub enum Message {
    Theme(ThemeChoice),
    SystemTheme(Mode),
    Navigate(Page),
    Connected(bool),
}

pub struct Demo {
    pub preview: bool,
    pub choice: ThemeChoice,
    pub system_dark: bool,
    pub page: Page,
    pub connected: bool,
    pub data: qr_code::Data,
}

impl Demo {
    pub fn new(preview: bool) -> Self {
        if !preview {
            let mut state = Self::with_choice(ThemeChoice::System, Page::Devices);
            state.preview = false;
            state.connected = false;
            return state;
        }
        let choice = match std::env::var("EASYTAILSCALE_SMOKE_THEME").as_deref() {
            Ok("light") => ThemeChoice::Light,
            Ok("dark") => ThemeChoice::Dark,
            _ => ThemeChoice::System,
        };
        Self::with_choice(
            choice,
            if std::env::var("EASYTAILSCALE_SMOKE_PAGE").as_deref() == Ok("qr") {
                Page::Enrollment
            } else {
                Page::Devices
            },
        )
    }

    fn with_choice(choice: ThemeChoice, page: Page) -> Self {
        Self {
            preview: true,
            choice,
            system_dark: false,
            page,
            connected: true,
            data: qr_code::Data::new(SAMPLE).expect("fixed synthetic QR"),
        }
    }

    pub fn dark(&self) -> bool {
        match self.choice {
            ThemeChoice::System => self.system_dark,
            ThemeChoice::Light => false,
            ThemeChoice::Dark => true,
        }
    }

    pub fn update(&mut self, message: Message) {
        match message {
            Message::Theme(choice) => self.choice = choice,
            Message::SystemTheme(mode) => {
                self.system_dark = matches!(mode, Mode::Dark);
            }
            Message::Navigate(page) if self.preview || page == Page::Devices => self.page = page,
            Message::Connected(value) if self.preview => self.connected = value,
            Message::Navigate(_) | Message::Connected(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normal_launch_does_not_invent_connection_or_allow_demo_actions() {
        let mut state = Demo::new(false);
        assert!(!state.preview);
        assert!(!state.connected);
        assert_eq!(state.page, Page::Devices);
        state.update(Message::Connected(true));
        state.update(Message::Navigate(Page::Enrollment));
        assert!(!state.connected);
        assert_eq!(state.page, Page::Devices);
    }

    #[test]
    fn system_theme_changes_are_followed() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        state.update(Message::SystemTheme(Mode::Dark));
        assert!(state.dark());
        state.update(Message::SystemTheme(Mode::Light));
        assert!(!state.dark());
    }

    #[test]
    fn explicit_theme_overrides_system_until_reset() {
        let mut state = Demo::with_choice(ThemeChoice::Light, Page::Devices);
        state.update(Message::SystemTheme(Mode::Dark));
        assert!(!state.dark());
        state.update(Message::Theme(ThemeChoice::System));
        assert!(state.dark());
    }

    #[test]
    fn navigation_and_theme_do_not_change_connection() {
        let mut state = Demo::with_choice(ThemeChoice::System, Page::Devices);
        state.update(Message::Connected(false));
        state.update(Message::Navigate(Page::Enrollment));
        state.update(Message::Theme(ThemeChoice::Dark));
        assert_eq!(state.page, Page::Enrollment);
        assert!(!state.connected);
    }
}
