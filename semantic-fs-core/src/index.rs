use walkdir::{WalkDir};
use std::io;
use std::fmt;
use file_id::FileId;
use std::path::{Path, PathBuf};
use std::fs::Metadata;
use file_id::FileId::{Inode, LowRes, HighRes};

#[derive(Debug)]
pub enum IndexError {
    Walkdir(walkdir::Error),
    Io(io::Error),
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
        IndexError::Walkdir(e)
    }
}

impl From<io::Error> for IndexError {
    fn from(e: io::Error) -> Self {
        IndexError::Io(e)
    }
}

#[derive(Debug)]
pub struct FileIndex {
    pub id: FileId,
    pub path: PathBuf,
    pub metadata: Metadata,
}

impl FileIndex {
    fn new(id: FileId, path: PathBuf, metadata: Metadata) -> FileIndex {
        FileIndex {
            id,
            path,
            metadata,
        }
    }

    pub fn id_to_string(&self) -> String {
        match &self.id {
            Inode { device_id, inode_number } => {
                format!("{}::{}", device_id, inode_number)
            }
            LowRes {volume_serial_number, file_index} => {
                format!("{}::{}", volume_serial_number, file_index)
            }
            HighRes {volume_serial_number, file_id} => {
                format!("{}::{}", volume_serial_number, file_id)
            }
        }
    }
}

fn index_dir(path: &Path) -> Result<Vec<FileIndex>, IndexError> {
    let mut files = Vec::new();
    for file in WalkDir::new(path).follow_links(true){
        let file = file?;
        let path = file.path();
        let id = file_id::get_file_id(&path);
        let metadata = file.metadata();
        files.push(FileIndex::new(id?, path.to_path_buf(), metadata?));
    }
    Ok(files)
}
