//! Space management module

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Error, Debug)]
#[allow(dead_code)]
pub enum SpaceError {
    #[error("Path does not exist: {0}")]
    PathNotFound(PathBuf),

    #[error("Path is not accessible: {0}")]
    NotAccessible(PathBuf),

    #[error("Path is not a file or directory: {0}")]
    InvalidPath(PathBuf),

    #[error("Binary file detected: {0}")]
    BinaryFile(PathBuf),
}

/// Type of space
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpaceType {
    /// Folder-based space
    Folder,
    /// File-based space
    File,
}

/// Represents a space (root node for comparison)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Space {
    /// Unique ID for the space
    pub id: String,
    /// Display name of the space
    pub name: String,
    /// Type of space (folder or file)
    pub space_type: SpaceType,
    /// Absolute path to the root
    pub root_path: PathBuf,
    /// Whether the space is valid
    pub is_valid: bool,
    /// Error message if invalid
    pub error: Option<String>,
}

impl Space {
    /// Create a new space from a path
    pub fn new(path: impl Into<PathBuf>) -> Result<Self, SpaceError> {
        let path = path.into();

        // Check if path exists
        if !path.exists() {
            return Err(SpaceError::PathNotFound(path));
        }

        // Check accessibility
        let metadata =
            std::fs::metadata(&path).map_err(|_| SpaceError::NotAccessible(path.clone()))?;

        let space_type = if metadata.is_dir() {
            SpaceType::Folder
        } else if metadata.is_file() {
            SpaceType::File
        } else {
            return Err(SpaceError::InvalidPath(path));
        };

        // Generate name
        let name = match space_type {
            SpaceType::Folder => path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Unnamed".to_string()),
            SpaceType::File => {
                let file_stem = path
                    .file_stem()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| "Unnamed".to_string());
                format!("{}Space", file_stem)
            }
        };

        let id = uuid_v4();

        Ok(Self {
            id,
            name,
            space_type,
            root_path: path,
            is_valid: true,
            error: None,
        })
    }

    /// Get relative path from root
    #[allow(dead_code)]
    pub fn relative_path(&self, path: &Path) -> Option<PathBuf> {
        path.strip_prefix(&self.root_path)
            .ok()
            .map(|p| p.to_path_buf())
    }
}

/// Generate a simple UUID v4 (for demo purposes)
fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};

    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    format!(
        "{:08x}-{:04x}-4{:03x}-{:04x}-{:012x}",
        (timestamp & 0xffffffff) as u32,
        ((timestamp >> 32) & 0xffff) as u16,
        ((timestamp >> 48) & 0xfff) as u16,
        rand_u16(),
        (timestamp >> 64) as u64
    )
}

fn rand_u16() -> u16 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};

    RandomState::new().build_hasher().finish() as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_space_creation() {
        let temp_dir = std::env::temp_dir();
        let space = Space::new(&temp_dir).unwrap();
        assert_eq!(space.space_type, SpaceType::Folder);
        assert!(space.is_valid);
    }
}
