use file_id::FileId;
use file_id::FileId::{HighRes, Inode, LowRes};
use std::fmt;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use walkdir::WalkDir;

#[derive(Debug, Clone)]
pub enum IndexError {
    Walkdir(Arc<walkdir::Error>),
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

impl From<walkdir::Error> for IndexError {
    fn from(e: walkdir::Error) -> Self {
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

pub fn index_dir(path: &Path) -> Result<Vec<FileIndex>, IndexError> {
    let mut files = Vec::new();
    for file in WalkDir::new(path)
        .follow_links(false)
        .min_depth(1)
        .max_depth(3)
    {
        let file = match file {
            Ok(f) => f,
            Err(_) => continue,
        };

        if !file.file_type().is_file() {
            continue;
        }

        let path = file.path();
        let id = file_id::get_file_id(path)?;
        let metadata = file.metadata()?;
        files.push(FileIndex::new(id, path.to_path_buf(), metadata));
    }
    println!("Index: {}", files.len());
    Ok(files)
}
