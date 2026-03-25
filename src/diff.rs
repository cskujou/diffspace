//! Text diff module

use serde::{Deserialize, Serialize};
use similar::{ChangeTag, TextDiff};

/// Type of change in a diff line
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChangeType {
    /// Added line
    Added,
    /// Removed line
    Removed,
    /// Unchanged line
    Unchanged,
}

/// A single line in the diff
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffLine {
    /// Line number in the original text (A)
    pub line_a: Option<u32>,
    /// Line number in the modified text (B)
    pub line_b: Option<u32>,
    /// Type of change
    pub change_type: ChangeType,
    /// Content of the line
    pub content: String,
}

/// A group of consecutive diff lines
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffHunk {
    /// Start line in original (A)
    pub start_a: u32,
    /// End line in original (A)
    pub end_a: u32,
    /// Start line in modified (B)
    pub start_b: u32,
    /// End line in modified (B)
    pub end_b: u32,
    /// Lines in this hunk
    pub lines: Vec<DiffLine>,
}

/// Complete diff result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffResult {
    /// All hunks in the diff
    pub hunks: Vec<DiffHunk>,
    /// Statistics
    pub stats: DiffStats,
}

/// Statistics about the diff
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DiffStats {
    /// Number of additions
    pub additions: u32,
    /// Number of deletions
    pub deletions: u32,
    /// Number of unchanged lines
    pub unchanged: u32,
}

/// Compute line-by-line diff between two texts
pub fn compute_line_diff(text_a: &str, text_b: &str) -> DiffResult {
    let diff = TextDiff::from_lines(text_a, text_b);

    let mut hunks: Vec<DiffHunk> = Vec::new();
    let mut current_hunk: Option<DiffHunk> = None;
    let mut stats = DiffStats::default();

    let mut line_a: u32 = 1;
    let mut line_b: u32 = 1;

    for change in diff.iter_all_changes() {
        let change_type = match change.tag() {
            ChangeTag::Delete => {
                stats.deletions += 1;
                ChangeType::Removed
            }
            ChangeTag::Insert => {
                stats.additions += 1;
                ChangeType::Added
            }
            ChangeTag::Equal => {
                stats.unchanged += 1;
                ChangeType::Unchanged
            }
        };

        let content = change.value().to_string();
        let line = DiffLine {
            line_a: if change_type != ChangeType::Added {
                Some(line_a)
            } else {
                None
            },
            line_b: if change_type != ChangeType::Removed {
                Some(line_b)
            } else {
                None
            },
            change_type,
            content,
        };

        // Start new hunk if needed
        if current_hunk.is_none() {
            current_hunk = Some(DiffHunk {
                start_a: line_a,
                end_a: line_a,
                start_b: line_b,
                end_b: line_b,
                lines: Vec::new(),
            });
        }

        let hunk = current_hunk.as_mut().unwrap();

        // Check if we should close current hunk
        if line.change_type == ChangeType::Unchanged && !hunk.lines.is_empty() {
            // Check if previous lines were all changes
            let all_changes = hunk
                .lines
                .iter()
                .all(|l| l.change_type != ChangeType::Unchanged);
            if all_changes {
                // Close hunk after some context
                if hunk.lines.len() >= 2 {
                    hunks.push(hunk.clone());
                    current_hunk = None;
                }
            }
        }

        if let Some(ref mut h) = current_hunk {
            h.end_a = line_a;
            h.end_b = line_b;
            h.lines.push(line);
        }

        if change_type != ChangeType::Removed {
            line_b += 1;
        }
        if change_type != ChangeType::Added {
            line_a += 1;
        }
    }

    // Add remaining hunk
    if let Some(hunk) = current_hunk {
        if !hunk.lines.is_empty() {
            hunks.push(hunk);
        }
    }

    DiffResult { hunks, stats }
}

/// Compute inline diff (word-level within lines)
#[allow(dead_code)]
pub fn compute_inline_diff(text_a: &str, text_b: &str) -> DiffResult {
    let diff = TextDiff::from_words(text_a, text_b);

    let mut hunks: Vec<DiffHunk> = Vec::new();
    let mut current_hunk: Option<DiffHunk> = None;
    let mut stats = DiffStats::default();

    let mut line_a: u32 = 1;
    let mut line_b: u32 = 1;

    for change in diff.iter_all_changes() {
        let change_type = match change.tag() {
            ChangeTag::Delete => {
                stats.deletions += 1;
                ChangeType::Removed
            }
            ChangeTag::Insert => {
                stats.additions += 1;
                ChangeType::Added
            }
            ChangeTag::Equal => {
                stats.unchanged += 1;
                ChangeType::Unchanged
            }
        };

        let content = change.value().to_string();

        // Group changes into hunks
        if current_hunk.is_none() && change_type != ChangeType::Unchanged {
            current_hunk = Some(DiffHunk {
                start_a: line_a,
                end_a: line_a,
                start_b: line_b,
                end_b: line_b,
                lines: Vec::new(),
            });
        }

        if let Some(ref mut h) = current_hunk {
            h.lines.push(DiffLine {
                line_a: Some(line_a),
                line_b: Some(line_b),
                change_type,
                content,
            });
            h.end_a = line_a;
            h.end_b = line_b;
        }

        if change_type == ChangeType::Unchanged {
            if let Some(hunk) = current_hunk.take() {
                if !hunk.lines.is_empty() {
                    hunks.push(hunk);
                }
            }
        }

        line_a += 1;
        line_b += 1;
    }

    if let Some(hunk) = current_hunk {
        if !hunk.lines.is_empty() {
            hunks.push(hunk);
        }
    }

    DiffResult { hunks, stats }
}

/// Generate unified diff format string
#[allow(dead_code)]
pub fn generate_unified_diff(text_a: &str, text_b: &str, context: usize) -> String {
    let diff = TextDiff::from_lines(text_a, text_b);
    diff.unified_diff()
        .context_radius(context)
        .header("a", "b")
        .to_string()
}

/// Generate side-by-side diff data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SideBySideLine {
    pub line_a: Option<u32>,
    pub line_b: Option<u32>,
    pub content_a: String,
    pub content_b: String,
    pub change_type: ChangeType,
}

#[allow(dead_code)]
pub fn generate_side_by_side(text_a: &str, text_b: &str) -> Vec<SideBySideLine> {
    let diff = TextDiff::from_lines(text_a, text_b);
    let mut result = Vec::new();

    let mut line_a: u32 = 1;
    let mut line_b: u32 = 1;

    for change in diff.iter_all_changes() {
        let content = change.value().to_string();
        let change_type = match change.tag() {
            ChangeTag::Delete => ChangeType::Removed,
            ChangeTag::Insert => ChangeType::Added,
            ChangeTag::Equal => ChangeType::Unchanged,
        };

        let (la, lb, ca, cb) = match change.tag() {
            ChangeTag::Delete => (Some(line_a), None, content.clone(), String::new()),
            ChangeTag::Insert => (None, Some(line_b), String::new(), content.clone()),
            ChangeTag::Equal => {
                let la = line_a;
                let lb = line_b;
                line_a += 1;
                line_b += 1;
                (Some(la), Some(lb), content.clone(), content)
            }
        };

        result.push(SideBySideLine {
            line_a: la,
            line_b: lb,
            content_a: ca,
            content_b: cb,
            change_type,
        });

        if change.tag() != ChangeTag::Delete {
            line_b += 1;
        }
        if change.tag() != ChangeTag::Insert {
            line_a += 1;
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_line_diff() {
        let text_a = "line 1\nline 2\nline 3\n";
        let text_b = "line 1\nline 2 modified\nline 4\n";

        let result = compute_line_diff(text_a, text_b);
        assert!(!result.hunks.is_empty());
    }
}
