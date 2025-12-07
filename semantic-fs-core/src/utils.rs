use std::env::var_os;
use std::path::PathBuf;

pub fn default_path() -> PathBuf {
    if let Some(path) = var_os("HOME") {
        PathBuf::from(path)
    } else if let Some(path) = var_os("USERPROFILE") {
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
