mod theme;
use crate::theme::{app_container_style, button_style, scrollable_style, text_input_style};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::{
    Button, Column, Row, button, checkbox, column, container, horizontal_space, row, scrollable,
    text, text_input,
};
use iced::{Element, Length, Task};
use semantic_fs_core::index::{FileIndex, IndexingSettings, index_dir};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
enum Messages {
    Loaded(Arc<Mutex<Receiver<FileIndex>>>),
    OpenFile(String),
    Menu(MenuMessages),
}

#[derive(Debug, Default, Clone)]
struct App {
    menu: Menu,
    cards: Vec<FileCard>,
    settings: IndexingSettings,
    show_metadata: bool,
}

impl App {
    fn new() -> (Self, Task<Messages>) {
        let app = Self::default();
        let settings = app.settings.clone();

        let task = Task::perform(
            async move { Arc::new(Mutex::new(index_dir(settings))) },
            Messages::Loaded,
        );

        (app, task)
    }

    fn title(&self) -> String {
        "Search application".into()
    }

    fn update(&mut self, message: Messages) -> Task<Messages> {
        match message {
            Messages::OpenFile(path) => {
                let _ = opener::open(path);
                Task::none()
            }
            Messages::Loaded(rx) => {
                self.cards.clear();
                if let Ok(rx) = rx.lock() {
                    for entity in &*rx {
                        self.cards.push(FileCard::new(entity));
                    }
                }
                Task::none()
            }
            Messages::Menu(mm) => {
                let task = self.menu.update(mm.clone());

                match mm {
                    MenuMessages::PickedFolder(path) => {
                        if let Some(path) = path {
                            self.settings.path = path.clone();
                            let settings = self.settings.clone();
                            Task::perform(
                                async move { Arc::new(Mutex::new(index_dir(settings))) },
                                Messages::Loaded,
                            )
                        } else {
                            let settings = self.settings.clone();
                            Task::perform(
                                async move { Arc::new(Mutex::new(index_dir(settings))) },
                                Messages::Loaded,
                            )
                        }
                    }
                    MenuMessages::ShowMetadataToggled(_) => {
                        self.show_metadata = self.menu.show_metadata;
                        self.cards
                            .iter_mut()
                            .for_each(|card| card.switch_metadata(self.show_metadata));
                        Task::none()
                    }
                    MenuMessages::FollowLinksToggled(_) => {
                        self.settings.follow_links = self.menu.follow_links;
                        let settings = self.settings.clone();
                        Task::perform(
                            async move { Arc::new(Mutex::new(index_dir(settings))) },
                            Messages::Loaded,
                        )
                    }
                    MenuMessages::SearchDepthChanged(_) => {
                        self.settings.max_depth = self.menu.search_depth;
                        let settings = self.settings.clone();
                        Task::perform(
                            async move { Arc::new(Mutex::new(index_dir(settings))) },
                            Messages::Loaded,
                        )
                    }
                    MenuMessages::InputChanged(_) => Task::none(),
                    MenuMessages::PickFolder => task.map(Messages::Menu),
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Messages> {
        let mut col = Column::new();

        let menu: Element<MenuMessages> = self.menu.view();
        let mapped_menu = menu.map(Messages::Menu);

        for card in self.cards.iter() {
            col = col.push(card.view()).spacing(20);
        }

        let scrollable_cards = scrollable(col).height(Length::Fill).style(scrollable_style);

        let top_text = text(format!("Selected folder: {}", self.settings.path.display())).size(20);

        container(column![top_text, mapped_menu, scrollable_cards].spacing(20))
            .padding(20)
            .style(app_container_style)
            .into()
    }
}

#[derive(Debug, Clone)]
enum MenuMessages {
    FollowLinksToggled(bool),
    ShowMetadataToggled(bool),
    SearchDepthChanged(u32),
    InputChanged(String),
    PickFolder,
    PickedFolder(Option<std::path::PathBuf>),
}

#[derive(Debug, Clone)]
struct Menu {
    query: String,
    show_metadata: bool,
    follow_links: bool,
    search_depth: u32,
}

impl Default for Menu {
    fn default() -> Self {
        Menu {
            query: String::new(),
            show_metadata: true,
            follow_links: false,
            search_depth: 3,
        }
    }
}

impl Menu {
    fn update(&mut self, mm: MenuMessages) -> Task<MenuMessages> {
        match mm {
            MenuMessages::InputChanged(value) => {
                self.query = value;
                Task::none()
            }
            MenuMessages::PickFolder => Task::perform(
                async { rfd::FileDialog::new().pick_folder() },
                MenuMessages::PickedFolder,
            ),
            MenuMessages::PickedFolder(_) => Task::none(),
            MenuMessages::FollowLinksToggled(val) => {
                self.follow_links = val;
                Task::none()
            }
            MenuMessages::SearchDepthChanged(depth) => {
                self.search_depth = depth;
                Task::none()
            }
            MenuMessages::ShowMetadataToggled(val) => {
                self.show_metadata = val;
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, MenuMessages> {
        let text_field = text_input("Enter file name...", &self.query)
            .on_input(MenuMessages::InputChanged)
            .padding(10)
            .style(text_input_style);

        let folder_picker = button("Pick folder")
            .on_press(MenuMessages::PickFolder)
            .padding(10)
            .style(button_style);

        let show_metadata = checkbox("Show metadata", self.show_metadata)
            .on_toggle(MenuMessages::ShowMetadataToggled);

        let follow_links =
            checkbox("Follow links", self.follow_links).on_toggle(MenuMessages::FollowLinksToggled);

        let spacing = horizontal_space().width(Length::Fill);

        let plus = button(
            text("+")
                .size(20)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .padding(10)
        .width(25)
        .on_press(MenuMessages::SearchDepthChanged(
            self.search_depth.saturating_add(1),
        ))
        .style(button_style);

        let minus = button(
            text("-")
                .size(20)
                .align_x(Horizontal::Center)
                .align_y(Vertical::Center),
        )
        .padding(10)
        .width(25)
        .on_press(MenuMessages::SearchDepthChanged(
            self.search_depth.saturating_sub(1),
        ))
        .style(button_style);

        let text = text(self.search_depth.to_string())
            .size(20)
            .width(30)
            .align_x(Horizontal::Center);

        let counter = row![plus, text, minus].align_y(Vertical::Center);

        column![
            row![text_field, folder_picker].spacing(10),
            row![show_metadata, follow_links, spacing, counter].spacing(10)
        ]
        .spacing(10)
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
    show_metadata: bool,
}

impl FileCard {
    fn new(index: FileIndex) -> Self {
        let mut card = FileCard {
            name: index.name,
            path: index.path.to_string_lossy().into_owned(),
            metadata: FileMetadataKV::from_std(&index.metadata),
            show_metadata: true,
        };

        if let Some(name) = index.path.file_name() {
            card.name = name.to_string_lossy().into_owned();
        }

        card
    }
    fn view(&self) -> Element<'static, Messages> {
        let header = Row::new()
            .spacing(12)
            .width(Length::Fill)
            .padding(10)
            .align_y(Vertical::Center)
            .push(text(self.name.clone() + " |").size(20))
            .push(text(self.path.clone()).size(16));

        if !self.show_metadata {
            return Button::new(header)
                .style(button_style)
                .on_press(Messages::OpenFile(self.path.clone()))
                .into();
        }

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

        Button::new(Column::new().spacing(12).push(header).push(table))
            .style(button_style)
            .on_press(Messages::OpenFile(self.path.clone()))
            .into()
    }

    fn switch_metadata(&mut self, show: bool) {
        self.show_metadata = show;
        self.view();
    }
}

fn main() -> iced::Result {
    iced::application(App::title, App::update, App::view).run_with(App::new)
}
