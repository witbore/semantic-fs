use file_id::FileId;
use file_id::FileId::{HighRes, Inode, LowRes};
use jwalk::WalkDir;
use std::fmt;
use std::fs::Metadata;
use std::io;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Debug, Clone)]
pub enum IndexError {
    Walkdir(Arc<jwalk::Error>),
    Io(Arc<io::Error>),
}

impl fmt::Display for IndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IndexError::Walkdir(e) => write!(f, "Walkdir error: {}", e),
            IndexError::Io(e) => write!(f, "IO error: {}", e),
        }
    }
}

impl std::error::Error for IndexError {}

impl From<jwalk::Error> for IndexError {
    fn from(e: jwalk::Error) -> Self {
        IndexError::Walkdir(e.into())
    }
}

impl From<io::Error> for IndexError {
    fn from(e: io::Error) -> Self {
        IndexError::Io(e.into())
    }
}

#[derive(Debug, Clone)]
pub struct FileIndex {
    pub id: FileId,
    pub path: PathBuf,
    pub name: String,
    pub metadata: Metadata,
}

impl FileIndex {
    fn new(id: FileId, name: String, path: PathBuf, metadata: Metadata) -> FileIndex {
        FileIndex {
            id,
            name,
            path,
            metadata,
        }
    }

    pub fn id_to_string(&self) -> String {
        match &self.id {
            Inode {
                device_id,
                inode_number,
            } => {
                format!("{}::{}", device_id, inode_number)
            }
            LowRes {
                volume_serial_number,
                file_index,
            } => {
                format!("{}::{}", volume_serial_number, file_index)
            }
            HighRes {
                volume_serial_number,
                file_id,
            } => {
                format!("{}::{}", volume_serial_number, file_id)
            }
        }
    }
}

fn default_path() -> PathBuf {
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

#[derive(Debug, Clone)]
pub struct IndexingSettings {
    pub path: PathBuf,
    pub skip_hidden: bool,
    pub follow_links: bool,
    pub min_depth: u32,
    pub max_depth: u32,
}

impl Default for IndexingSettings {
    fn default() -> Self {
        IndexingSettings {
            path: default_path(),
            skip_hidden: true,
            follow_links: false,
            min_depth: 0,
            max_depth: 1,
        }
    }
}

pub fn index_dir(settings: IndexingSettings) -> Receiver<FileIndex> {
    fn _index_walk(tx: Sender<FileIndex>, settings: IndexingSettings) {
        for file in WalkDir::new(&settings.path)
            .skip_hidden(settings.skip_hidden)
            .follow_links(settings.follow_links)
            .min_depth(settings.min_depth as usize)
            .max_depth(settings.max_depth as usize)
            .into_iter()
            .filter_map(Result::ok)
        {
            let id = match file_id::get_file_id(file.path) {
                Ok(id) => id,
                Err(_) => break,
            };

            let metadata = match file.metadata() {
                Ok(md) => md,
                Err(_) => break,
            };

            if tx
                .send(FileIndex::new(
                    id,
                    file.file_name().to_string_lossy().into_owned(),
                    file.path(),
                    metadata,
                ))
                .is_err()
            {
                break;
            }
        }
    }

    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        _index_walk(tx, settings);
    });
    rx
}
