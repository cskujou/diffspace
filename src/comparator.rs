//! Directory comparison module

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

/// Type of difference
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiffType {
    /// File only exists in one space
    OnlyInOne,
    /// File exists in both but content differs
    ContentDiff,
    /// Files are identical
    Identical,
}

/// Represents a comparison node in the tree
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffNode {
    /// Node name
    pub name: String,
    /// Relative path from root
    pub path: PathBuf,
    /// Whether this is a directory
    pub is_dir: bool,
    /// Difference type (only for files)
    pub diff_type: Option<DiffType>,
    /// Children (only for directories)
    #[serde(default)]
    pub children: Vec<DiffNode>,
    /// Difference counts for this directory
    #[serde(default)]
    pub counts: DiffCounts,
}

/// Counts of different types of differences
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiffCounts {
    /// Number of files that differ in content
    pub content_diff: u32,
    /// Number of files only in space A
    pub only_in_a: u32,
    /// Number of files only in space B
    pub only_in_b: u32,
}

impl DiffCounts {
    /// Total differences
    pub fn total(&self) -> u32 {
        self.content_diff + self.only_in_a + self.only_in_b
    }

    /// Files only in current space (for space A: only_in_a, for space B: only_in_b)
    pub fn extra(&self, is_space_a: bool) -> u32 {
        if is_space_a {
            self.only_in_a
        } else {
            self.only_in_b
        }
    }

    /// Files missing from current space
    pub fn missing(&self, is_space_a: bool) -> u32 {
        if is_space_a {
            self.only_in_b
        } else {
            self.only_in_a
        }
    }
}

/// Compare two file trees
pub fn compare_trees(
    tree_a: &crate::scanner::FileNode,
    tree_b: &crate::scanner::FileNode,
) -> DiffNode {
    let mut files_a: HashMap<PathBuf, &crate::scanner::FileNode> = HashMap::new();
    let mut files_b: HashMap<PathBuf, &crate::scanner::FileNode> = HashMap::new();

    collect_files(tree_a, &mut files_a);
    collect_files(tree_b, &mut files_b);

    let mut root = DiffNode {
        name: "/".to_string(),
        path: PathBuf::from("/"),
        is_dir: true,
        diff_type: None,
        children: Vec::new(),
        counts: DiffCounts::default(),
    };

    // Get all unique paths (deduplicate first!)
    let mut all_paths: Vec<PathBuf> = files_a.keys().chain(files_b.keys()).cloned().collect();
    all_paths.sort();
    all_paths.dedup(); // Remove duplicates!

    // Build diff tree
    build_diff_tree(&mut root, &files_a, &files_b, &all_paths);

    root
}

/// Collect all file paths from a tree (including from directories)
fn collect_files<'a>(
    node: &'a crate::scanner::FileNode,
    files: &mut HashMap<PathBuf, &'a crate::scanner::FileNode>,
) {
    // Add files from current level
    if !node.is_dir {
        files.insert(node.path.clone(), node);
    }

    // Recurse into all children (including directories, to get their files)
    for child in &node.children {
        collect_files(child, files);
    }
}

/// Build diff tree from file maps
fn build_diff_tree(
    root: &mut DiffNode,
    files_a: &HashMap<PathBuf, &crate::scanner::FileNode>,
    files_b: &HashMap<PathBuf, &crate::scanner::FileNode>,
    paths: &[PathBuf],
) {
    let mut dirs: HashMap<PathBuf, Vec<PathBuf>> = HashMap::new();

    // Collect paths that are not at root level into directory map
    for path in paths {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                // Not root level - add to directory map
                dirs.entry(parent.to_path_buf())
                    .or_default()
                    .push(path.clone());
            }
        }
    }

    // Add root level files
    let root_files: Vec<_> = paths
        .iter()
        .filter(|p| p.parent().map(|p| p.as_os_str().is_empty()).unwrap_or(true))
        .collect();

    for path in root_files {
        let in_a = files_a.get(path);
        let in_b = files_b.get(path);

        let diff_type = match (in_a, in_b) {
            (Some(_), Some(_)) => Some(DiffType::Identical),
            (Some(_), None) => Some(DiffType::OnlyInOne),
            (None, Some(_)) => Some(DiffType::OnlyInOne),
            (None, None) => None,
        };

        let node = DiffNode {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default(),
            path: path.clone(),
            is_dir: false,
            diff_type,
            children: Vec::new(),
            counts: DiffCounts::default(),
        };

        root.children.push(node);

        // Update counts
        match (in_a, in_b) {
            (Some(_), None) => root.counts.only_in_a += 1,
            (None, Some(_)) => root.counts.only_in_b += 1,
            _ => {}
        }
    }

    // Add directories
    let mut sorted_dirs: Vec<_> = dirs.keys().collect();
    sorted_dirs.sort();

    for dir_path in sorted_dirs {
        let dir_name = dir_path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();

        let mut dir_node = DiffNode {
            name: dir_name,
            path: dir_path.clone(),
            is_dir: true,
            diff_type: None,
            children: Vec::new(),
            counts: DiffCounts::default(),
        };

        // Get files in this directory
        if let Some(files) = dirs.get(dir_path) {
            for file_path in files {
                let in_a = files_a.get(file_path);
                let in_b = files_b.get(file_path);

                let diff_type = match (in_a, in_b) {
                    (Some(_), Some(_)) => Some(DiffType::Identical),
                    (Some(_), None) => Some(DiffType::OnlyInOne),
                    (None, Some(_)) => Some(DiffType::OnlyInOne),
                    (None, None) => None,
                };

                let file_node = DiffNode {
                    name: file_path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default(),
                    path: file_path.clone(),
                    is_dir: false,
                    diff_type,
                    children: Vec::new(),
                    counts: DiffCounts::default(),
                };

                dir_node.children.push(file_node);

                // Update counts
                match (in_a, in_b) {
                    (Some(_), None) => dir_node.counts.only_in_a += 1,
                    (None, Some(_)) => dir_node.counts.only_in_b += 1,
                    _ => {}
                }
            }
        }

        root.children.push(dir_node);
    }

    // Sort children (directories first, then alphabetically)
    root.children.sort_by(|a, b| match (a.is_dir, b.is_dir) {
        (true, false) => std::cmp::Ordering::Less,
        (false, true) => std::cmp::Ordering::Greater,
        _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
    });
}

/// Update diff types with actual content comparison
pub fn update_content_diff(
    diff_tree: &mut DiffNode,
    files_a: &HashMap<PathBuf, crate::scanner::FileNode>,
    files_b: &HashMap<PathBuf, crate::scanner::FileNode>,
) {
    update_node_content_diff(diff_tree, files_a, files_b);
}

fn update_node_content_diff(
    node: &mut DiffNode,
    files_a: &HashMap<PathBuf, crate::scanner::FileNode>,
    files_b: &HashMap<PathBuf, crate::scanner::FileNode>,
) {
    // First update all children
    for child in &mut node.children {
        update_node_content_diff(child, files_a, files_b);
    }

    // Then update this node if it's a file
    if !node.is_dir {
        let in_a = files_a.get(&node.path);
        let in_b = files_b.get(&node.path);

        if let (Some(file_a), Some(file_b)) = (in_a, in_b) {
            // Both exist, check content
            if let (Ok(content_a), Ok(content_b)) = (
                crate::file_reader::read_file_text(&file_a.path, &file_a.name),
                crate::file_reader::read_file_text(&file_b.path, &file_b.name),
            ) {
                if content_a != content_b {
                    node.diff_type = Some(DiffType::ContentDiff);
                    node.counts.content_diff = 1;
                }
            }
        }
    }

    // Aggregate counts from children
    for child in &node.children {
        node.counts.content_diff += child.counts.content_diff;
        node.counts.only_in_a += child.counts.only_in_a;
        node.counts.only_in_b += child.counts.only_in_b;
    }
}
