//! Directory scanning module

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Represents a node in the file tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileNode {
    /// Node name (file or folder name)
    pub name: String,
    /// Relative path from root
    pub path: PathBuf,
    /// Whether this is a directory
    pub is_dir: bool,
    /// Size in bytes (only for files)
    pub size: Option<u64>,
    /// Children (only for directories)
    #[serde(default)]
    pub children: Vec<FileNode>,
}

impl FileNode {
    /// Create a new file node
    pub fn new(name: String, path: PathBuf, is_dir: bool) -> Self {
        Self {
            name,
            path,
            is_dir,
            size: None,
            children: Vec::new(),
        }
    }

    /// Create a file node with size
    pub fn with_size(mut self, size: u64) -> Self {
        self.size = Some(size);
        self
    }

    /// Add a child node
    pub fn add_child(&mut self, child: FileNode) {
        if self.is_dir {
            self.children.push(child);
            self.children.sort_by(|a, b| match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            });
        }
    }
}

/// Scan a directory and build the file tree
pub fn scan_directory(root: &Path) -> Result<FileNode, String> {
    if !root.exists() {
        return Err(format!("Path does not exist: {:?}", root));
    }

    if !root.is_dir() {
        return Err(format!("Path is not a directory: {:?}", root));
    }

    let root_name = root
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "root".to_string());

    let mut root_node = FileNode::new(root_name, PathBuf::from("/"), true);

    for entry in WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        let path = entry.path();
        let relative_path = path.strip_prefix(root).unwrap();

        // Skip the root itself
        if relative_path.as_os_str().is_empty() {
            continue;
        }

        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string());

        let is_dir = path.is_dir();
        let size = if is_dir {
            None
        } else {
            entry.metadata().ok().map(|m| m.len())
        };

        let mut node = FileNode::new(name, relative_path.to_path_buf(), is_dir);
        if let Some(s) = size {
            node = node.with_size(s);
        }

        // Add to parent
        if let Some(parent_relative) = relative_path.parent() {
            add_node_to_tree(&mut root_node, parent_relative, node);
        } else {
            root_node.add_child(node);
        }
    }

    Ok(root_node)
}

/// Add a node to the tree at the specified path
fn add_node_to_tree(root: &mut FileNode, relative_path: &Path, node: FileNode) {
    if relative_path.as_os_str().is_empty() {
        root.add_child(node);
        return;
    }

    let components: Vec<_> = relative_path.components().collect();

    // If there's only one component, it's the target node itself (not a parent)
    // We need to find/create this directory first, then add the node to it
    if components.len() == 1 {
        let dir_name = components[0].as_os_str().to_string_lossy().to_string();

        // Find or create the directory
        if let Some(idx) = root
            .children
            .iter()
            .position(|c| c.name == dir_name && c.is_dir)
        {
            root.children[idx].add_child(node);
        } else {
            let new_dir = FileNode::new(dir_name.clone(), root.path.join(&dir_name), true);
            root.children.push(new_dir);
            root.children.last_mut().unwrap().add_child(node);
        }
        return;
    }

    // Multiple components: navigate to parent and add
    let parent_components = &components[..components.len() - 1];
    find_or_create_parent(root, parent_components).add_child(node);
}

/// Find or create parent directory in the tree
fn find_or_create_parent<'a>(
    current: &'a mut FileNode,
    components: &[std::path::Component],
) -> &'a mut FileNode {
    if components.is_empty() {
        return current;
    }

    let component = &components[0];
    let dir_name = component.as_os_str().to_string_lossy().to_string();

    // Check if this directory already exists
    if let Some(idx) = current.children.iter().position(|c| c.name == dir_name) {
        // Recurse into the found child
        find_or_create_parent(&mut current.children[idx], &components[1..])
    } else {
        // Create new directory
        let new_dir = FileNode::new(dir_name.clone(), current.path.join(component), true);
        current.children.push(new_dir);
        // Find the index of the newly added child
        let idx = current.children.len() - 1;
        find_or_create_parent(&mut current.children[idx], &components[1..])
    }
}

/// Scan a single file
#[allow(dead_code)]
pub fn scan_file(path: &Path) -> Result<FileNode, String> {
    if !path.exists() {
        return Err(format!("File does not exist: {:?}", path));
    }

    if !path.is_file() {
        return Err(format!("Path is not a file: {:?}", path));
    }

    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "unknown".to_string());

    let size = std::fs::metadata(path).ok().map(|m| m.len());

    let mut node = FileNode::new(name, PathBuf::from("/"), false);
    if let Some(s) = size {
        node = node.with_size(s);
    }

    Ok(node)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn test_scan_directory() {
        let temp_dir = std::env::temp_dir().join("diffspace_test");
        fs::create_dir_all(temp_dir.join("subdir")).ok();
        fs::write(temp_dir.join("file1.txt"), "test").ok();
        fs::write(temp_dir.join("subdir").join("file2.txt"), "test").ok();

        let result = scan_directory(&temp_dir);
        assert!(result.is_ok());

        // Cleanup
        fs::remove_dir_all(temp_dir).ok();
    }
}
