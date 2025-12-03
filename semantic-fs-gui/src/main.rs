mod theme;
use crate::theme::{app_container_style, button_style, scrollable_style, text_input_style};
use iced::widget::{
    Button, Column, Row, button, column, container, row, scrollable, text, text_input,
};
use iced::{Element, Length, Task};
use semantic_fs_core::index::{FileIndex, index_dir};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
enum Messages {
    Loaded(Arc<Mutex<Receiver<FileIndex>>>),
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
            Task::perform(
                async { Arc::new(Mutex::new(index_dir(&default_root()))) },
                Messages::Loaded,
            ),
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
            if let Messages::Loaded(rx) = message
                && let Ok(rx) = rx.lock()
            {
                self.is_loading = false;
                for entity in &*rx {
                    self.files.push(entity);
                }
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
                        self.files.clear();
                        self.is_loading = true;
                        Task::perform(
                            async move { Arc::new(Mutex::new(index_dir(&root.clone()))) },
                            Messages::Loaded,
                        )
                    } else {
                        Task::perform(
                            async move { Arc::new(Mutex::new(index_dir(&default_root()))) },
                            Messages::Loaded,
                        )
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

#[derive(Debug, Clone, Default)]
struct FileMetadataKV {
    entries: Vec<(String, String)>,
}

impl FileMetadataKV {
    fn from_std(meta: &std::fs::Metadata) -> Self {
        let mut entries = Vec::new();

        entries.push(("File size".into(), meta.len().to_string()));
        entries.push(("Readonly".into(), meta.permissions().readonly().to_string()));

        let ftype = meta.file_type();
        entries.push(("Is file".into(), ftype.is_file().to_string()));
        entries.push(("Is dir".into(), ftype.is_dir().to_string()));
        entries.push(("Is symlink".into(), ftype.is_symlink().to_string()));

        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            entries.push(("UID".into(), meta.uid().to_string()));
            entries.push(("GID".into(), meta.gid().to_string()));
            entries.push(("Mode".into(), format!("{:o}", meta.mode())));
            entries.push(("Inode".into(), meta.ino().to_string()));
            entries.push(("Modified".into(), meta.mtime().to_string()));
        }

        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            entries.push(("File attributes".into(), meta.file_attributes().to_string()));
            entries.push(("Created".into(), meta.creation_time().to_string()));
            entries.push(("Accessed".into(), meta.last_access_time().to_string()));
            entries.push(("Modified".into(), meta.last_write_time().to_string()));
        }

        Self { entries }
    }
}

#[derive(Debug, Default, Clone)]
struct FileCard {
    path: String,
    name: String,
    metadata: FileMetadataKV,
}

impl FileCard {
    fn new(index: FileIndex) -> Self {
        let mut card = FileCard {
            path: index.path.to_string_lossy().into_owned(),
            ..Default::default()
        };

        if let Some(name) = index.path.file_name() {
            card.name = name.to_string_lossy().into_owned();
        }

        card.metadata = FileMetadataKV::from_std(&index.metadata);

        card
    }
    fn view(&self) -> Element<'static, Messages> {
        let entries = &self.metadata.entries;
        let mid = entries.len().div_ceil(2);
        let (left_entries, right_entries) = entries.split_at(mid);

        let mut left_col = Column::new().spacing(4);
        for (k, v) in left_entries {
            left_col = left_col.push(
                Row::new()
                    .spacing(8)
                    .push(text(k.clone()).size(16))
                    .push(text(v.clone()).size(16)),
            );
        }

        let mut right_col = Column::new().spacing(4);
        for (k, v) in right_entries {
            right_col = right_col.push(
                Row::new()
                    .spacing(8)
                    .push(text(k.clone()).size(16))
                    .push(text(v.clone()).size(16)),
            );
        }

        let table = Row::new()
            .spacing(40)
            .push(left_col.width(Length::FillPortion(1)))
            .push(right_col.width(Length::FillPortion(1)));

        Button::new(
            Column::new()
                .spacing(12)
                .push(text(self.name.clone()).size(20))
                .push(text(self.path.clone()).size(16))
                .push(table)
                .width(Length::Fill),
        )
        .style(button_style)
        .on_press(Messages::OpenFile(self.path.clone()))
        .into()
    }
}

fn main() -> iced::Result {
    iced::application(App::title, App::update, App::view).run_with(App::new)
}
