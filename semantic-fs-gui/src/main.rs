mod theme;
use crate::theme::{app_container_style, button_style, scrollable_style, text_input_style};
use iced::widget::{Button, Column, button, column, container, row, scrollable, text, text_input};
use iced::{Element, Fill, Length, Task};
use semantic_fs_core::index::{FileIndex, IndexError, index_dir};
use std::path::PathBuf;

#[derive(Debug, Clone)]
enum Messages {
    Loaded(Result<Vec<FileIndex>, IndexError>),
    InputChanged(String),
    PickFolder,
    PickedFolder(Option<std::path::PathBuf>),
    SubmitInput,
    OpenFile(String),
}

#[derive(Debug)]
struct App {
    query: String,
    root: PathBuf,
    files: Vec<FileIndex>,
    is_loading: bool,
}

fn default_root() -> PathBuf {
    if let Some(path) = std::env::var_os("HOME") {
        PathBuf::from(path)
    } else if let Some(path) = std::env::var_os("USERPROFILE") {
        PathBuf::from(path)
    } else {
        #[cfg(target_os = "windows")]
        {
            PathBuf::from("C:\\")
        }
        #[cfg(target_os = "linux")]
        {
            PathBuf::from("/")
        }
    }
}

impl Default for App {
    fn default() -> Self {
        Self {
            query: String::new(),
            root: default_root(),
            files: Vec::new(),
            is_loading: true,
        }
    }
}

impl App {
    fn new() -> (Self, Task<Messages>) {
        (
            Self::default(),
            Task::perform(async { index_dir(&default_root()) }, Messages::Loaded),
        )
    }

    fn title(&self) -> String {
        let status = if self.is_loading {
            "Preparing"
        } else {
            "Ready"
        };
        format!("Search: {}", status)
    }

    fn update(&mut self, message: Messages) -> Task<Messages> {
        if self.is_loading {
            match message {
                Messages::Loaded(Ok(index)) => {
                    self.files = index;
                    self.is_loading = false;
                }
                Messages::Loaded(Err(e)) => {
                    println!("Error: {}", e);
                }
                _ => {}
            }
            Task::none()
        } else {
            match message {
                Messages::InputChanged(value) => {
                    self.query = value;
                    Task::none()
                }
                Messages::PickFolder => Task::perform(
                    async { rfd::FileDialog::new().pick_folder() },
                    Messages::PickedFolder,
                ),
                Messages::PickedFolder(path) => {
                    if let Some(root) = path {
                        self.root = root.clone();
                        self.is_loading = true;
                        Task::perform(async move { index_dir(&root.clone()) }, Messages::Loaded)
                    } else {
                        Task::perform(async { index_dir(&default_root()) }, Messages::Loaded)
                    }
                }
                Messages::SubmitInput => {
                    todo!();
                }
                Messages::OpenFile(_path) => {
                    todo!();
                }
                Messages::Loaded(_) => Task::none(),
            }
        }
    }

    fn view(&self) -> Element<'_, Messages> {
        let text_field = text_input("Enter file name...", &self.query)
            .on_input(Messages::InputChanged)
            .padding(10)
            .style(text_input_style);

        let search_button = button("Search")
            .on_press(Messages::SubmitInput)
            .padding(10)
            .style(button_style);

        let folder_picker = button("Pick folder")
            .on_press(Messages::PickFolder)
            .padding(10)
            .style(button_style);

        let top_section = column![
            text(format!("Selected folder: {}", self.root.display())).size(20),
            row![text_field, search_button, folder_picker].spacing(10)
        ];

        let mut col = Column::new();

        let file_cards: Vec<FileCard> = self.files.iter().cloned().map(FileCard::new).collect();

        for card in &file_cards {
            col = col.push(card.view()).spacing(20);
        }

        let scrollable_cards = scrollable(col).height(Length::Fill).style(scrollable_style);

        container(column![top_section, scrollable_cards].spacing(20))
            .padding(20)
            .style(app_container_style)
            .into()
    }
}

#[derive(Debug, Default)]
struct FileCard {
    path: String,
    name: String,
    metadata: String,
}

impl FileCard {
    fn new(index: FileIndex) -> Self {
        let mut card = FileCard::default();

        card.path = index.path.to_string_lossy().into_owned();

        if let Some(name) = index.path.file_name() {
            card.name = name.to_string_lossy().into_owned();
        }

        card.metadata = format!("{:?}", index.metadata);

        card
    }
    fn view(&self) -> Element<'static, Messages> {
        Button::new(
            column![
                text(self.name.clone()),
                text(self.path.clone()),
                text(self.metadata.clone()),
            ]
            .width(Fill)
            .spacing(20),
        )
        .style(button_style)
        .on_press(Messages::OpenFile(self.path.clone()))
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::title, App::update, App::view).run_with(App::new)
}
