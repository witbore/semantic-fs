use crate::index::FileIndex;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::Metadata;
use std::time::SystemTime;

#[derive(Serialize, Debug, Deserialize, Clone)]
pub struct AnnotatedFile {
    pub id: String,
    pub path: String,
    pub annotation: Value,
}

impl AnnotatedFile {
    pub fn new(id: String, path: String, annotation: Value) -> AnnotatedFile {
        AnnotatedFile {
            id,
            path,
            annotation,
        }
    }

    pub fn parse_file_index(file: FileIndex) -> Option<AnnotatedFile> {
        let id = file.id_to_string();
        let path = String::from(file.path.to_str()?);
        let annotation = metadata_to_annotation(file.metadata);
        Some(AnnotatedFile {
            id,
            path,
            annotation,
        })
    }

    pub fn merge_annotations(&mut self, suppliment: Value) {
        merge_json(&mut self.annotation, &suppliment)
    }
}

pub fn merge_json(target: &mut Value, update: &Value) {
    match (target, update) {
        (Value::Object(target_map), Value::Object(update_map)) => {
            for (key, update_val) in update_map {
                match target_map.get_mut(key) {
                    Some(existing_val) => merge_json(existing_val, update_val),
                    None => {
                        target_map.insert(key.clone(), update_val.clone());
                    }
                }
            }
        }
        (target_val, update_val) => {
            *target_val = update_val.clone();
        }
    }
}

fn metadata_to_annotation(metadata: Metadata) -> Value {
    let file_type = if metadata.is_dir() {
        "directory"
    } else if metadata.is_file() {
        "file"
    } else if metadata.is_symlink() {
        "symlink"
    } else {
        "unknown"
    };

    fn format_time(time: std::io::Result<SystemTime>) -> Option<String> {
        time.ok().map(|t| DateTime::<Utc>::from(t).to_rfc3339())
    }

    json!({
        "file_type": file_type,
        "len": metadata.len(),
        "permissions": format!("{:?}", metadata.permissions()),
        "modified": format_time(metadata.modified()),
        "created": format_time(metadata.created()),
        "accessed": format_time(metadata.accessed()),
    })
}
