use file_id::FileId;
use file_id::FileId::{HighRes, Inode, LowRes};
use jwalk::WalkDir;
use std::fmt;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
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
    pub metadata: Metadata,
}

impl FileIndex {
    fn new(id: FileId, path: PathBuf, metadata: Metadata) -> FileIndex {
        FileIndex { id, path, metadata }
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

pub fn index_dir(path: &Path) -> Receiver<FileIndex> {
    fn index_walk_dir(tx: Sender<FileIndex>, path: PathBuf) {
        for file in WalkDir::new(&path)
            .skip_hidden(true)
            .follow_links(false)
            .min_depth(0)
            .max_depth(3)
            .into_iter()
            .filter_map(Result::ok)
        {
            let p = file.path();

            let id = match file_id::get_file_id(&p) {
                Ok(id) => id,
                Err(_) => break,
            };

            let metadata = match file.metadata() {
                Ok(md) => md,
                Err(_) => break,
            };

            if tx
                .send(FileIndex::new(id, p.to_path_buf(), metadata))
                .is_err()
            {
                break;
            }
        }
    }

    let owned_path = path.to_path_buf();
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        index_walk_dir(tx, owned_path);
    });
    rx
}
