//! Explicit preference save coordinator. No daemon or transport access.

use crate::model::ThemeChoice;
use easy_tailscale_configuration::{Error, Preferences, Store, Theme};
use iced::Task;

#[derive(Clone)]
pub(crate) struct Settings {
    store: Option<Store>,
    pub saved: Preferences,
    pub saving: bool,
    pub status: &'static str,
}

impl Settings {
    pub fn load() -> Self {
        match Store::from_env().and_then(|store| store.load().map(|value| (store, value))) {
            Ok((store, saved)) => Self {
                store: Some(store),
                saved,
                saving: false,
                status: "Preferences ready",
            },
            Err(_) => Self {
                store: None,
                saved: Preferences::default(),
                saving: false,
                status: "Preferences unavailable — using safe defaults",
            },
        }
    }

    pub fn can_save(&self, current: Preferences) -> bool {
        self.store.is_some() && !self.saving && current != self.saved
    }

    pub fn save(&mut self, current: Preferences) -> Task<(Preferences, Result<(), Error>)> {
        if !self.can_save(current) {
            return Task::none();
        }
        let Some(store) = self.store.clone() else {
            return Task::none();
        };
        let previous = self.saved;
        self.saving = true;
        self.status = "Saving preferences…";
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        if std::thread::Builder::new()
            .name("save-preferences".into())
            .spawn(move || {
                let _ = tx.send(store.save(previous, current));
            })
            .is_err()
        {
            return Task::done((current, Err(Error::Unavailable)));
        }
        Task::perform(
            async move { rx.await.unwrap_or(Err(Error::Unavailable)) },
            move |result| (current, result),
        )
    }

    pub fn complete(&mut self, saved: Preferences, result: Result<(), Error>) {
        self.saving = false;
        self.status = match result {
            Ok(()) => {
                self.saved = saved;
                "Preferences saved"
            }
            Err(Error::Changed | Error::Invalid | Error::UnsupportedVersion) => {
                self.store = None;
                "Preferences changed or invalid — reopen to reload"
            }
            Err(_) => "Could not save preferences",
        };
    }
}

pub(crate) fn theme_choice(theme: Theme) -> ThemeChoice {
    match theme {
        Theme::System => ThemeChoice::System,
        Theme::Light => ThemeChoice::Light,
        Theme::Dark => ThemeChoice::Dark,
    }
}

pub(crate) fn persisted_theme(choice: ThemeChoice) -> Theme {
    match choice {
        ThemeChoice::System => Theme::System,
        ThemeChoice::Light => Theme::Light,
        ThemeChoice::Dark => Theme::Dark,
    }
}
