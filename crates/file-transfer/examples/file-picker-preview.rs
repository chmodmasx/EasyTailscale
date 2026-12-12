//! Explicit native selection only. No file is opened, read, or transferred.
use easy_tailscale_system_integration::file_picker::{Kind, Selection, choose};
use iced::widget::{button, column, container, text};
use iced::{Element, Fill, Task, Theme};
use std::{fmt, path::PathBuf, sync::Arc};

#[derive(Clone)]
struct ResultValue(Arc<Selection>);

impl fmt::Debug for ResultValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RedactedSelection")
    }
}

#[derive(Clone, Debug)]
enum Message {
    Choose(Kind),
    Completed(u64, ResultValue),
    Clear,
}

#[derive(Default)]
struct Preview {
    generation: u64,
    pending: Option<(u64, Kind)>,
    file: Option<PathBuf>,
    directory: Option<PathBuf>,
    status: &'static str,
}

impl Preview {
    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Choose(kind) if self.pending.is_none() => {
                let Some(id) = self.generation.checked_add(1) else {
                    return Task::none();
                };
                self.generation = id;
                self.pending = Some((id, kind));
                self.status = "Waiting for the native chooser…";
                return Task::perform(
                    async move { ResultValue(Arc::new(choose(kind).await)) },
                    move |result| Message::Completed(id, result),
                );
            }
            Message::Completed(id, result) => {
                let Some((active, kind)) = self.pending else {
                    return Task::none();
                };
                if id != active {
                    return Task::none();
                }
                self.pending = None;
                self.status = match result.0.as_ref() {
                    Selection::Selected(path) => {
                        match kind {
                            Kind::File => self.file = Some(path.clone()),
                            Kind::Directory => self.directory = Some(path.clone()),
                        }
                        "Selection recorded locally; no file operation."
                    }
                    Selection::Cancelled => "Selection cancelled.",
                    Selection::Unavailable => "Native file chooser unavailable.",
                    Selection::Invalid => "Invalid selection rejected.",
                    Selection::Unconfirmed => "Selection could not be confirmed.",
                };
            }
            Message::Clear if self.pending.is_none() => {
                self.file = None;
                self.directory = None;
                self.status = "";
            }
            _ => {}
        }
        Task::none()
    }

    fn view(&self) -> Element<'_, Message> {
        let idle = self.pending.is_none();
        container(
            column![
                text("Native file and folder selection").size(26),
                text("Internal preview — no file contents, no transfer."),
                button("Choose file").on_press_maybe(idle.then_some(Message::Choose(Kind::File))),
                text(if self.file.is_some() {
                    "File selected"
                } else {
                    "No file selected"
                }),
                button("Choose destination folder")
                    .on_press_maybe(idle.then_some(Message::Choose(Kind::Directory))),
                text(if self.directory.is_some() {
                    "Folder selected"
                } else {
                    "No folder selected"
                }),
                button("Clear selections").on_press_maybe(idle.then_some(Message::Clear)),
                text(self.status),
            ]
            .spacing(14),
        )
        .padding(28)
        .width(Fill)
        .height(Fill)
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(Preview::default, Preview::update, Preview::view)
        .title("EasyTailscale — Native file picker")
        .theme(Theme::Dark)
        .window_size((800.0, 560.0))
        .run()
}
