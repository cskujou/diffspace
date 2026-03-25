//! File content reading module

use encoding_rs::Encoding;
use serde::{Deserialize, Serialize};
use std::path::Path;

/// Error type for file reading
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileReadError {
    pub message: String,
    pub is_binary: bool,
}

/// File content with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileContent {
    /// File content as text
    pub content: String,
    /// Detected encoding
    pub encoding: String,
    /// Whether the file is binary
    pub is_binary: bool,
    /// File size in bytes
    pub size: u64,
    /// Whether content was truncated
    pub truncated: bool,
}

/// Maximum file size to read (10MB)
const MAX_FILE_SIZE: u64 = 10 * 1024 * 1024;

/// Read file content with encoding detection
pub fn read_file_text(relative_path: &Path, _filename: &str) -> Result<String, FileReadError> {
    // For now, read directly using the relative path as absolute path
    // In production, this would need the root path passed in
    read_file_content(relative_path).map(|c| c.content)
}

/// Read file content with full metadata
pub fn read_file_content(path: &Path) -> Result<FileContent, FileReadError> {
    // Check file size
    let metadata = std::fs::metadata(path).map_err(|e| FileReadError {
        message: format!("Cannot read file metadata: {}", e),
        is_binary: false,
    })?;

    let size = metadata.len();

    if size > MAX_FILE_SIZE {
        return Err(FileReadError {
            message: format!("File too large: {} bytes (max: {})", size, MAX_FILE_SIZE),
            is_binary: false,
        });
    }

    // Read bytes
    let bytes = std::fs::read(path).map_err(|e| FileReadError {
        message: format!("Cannot read file: {}", e),
        is_binary: false,
    })?;

    // Check if binary
    if is_binary(&bytes) {
        return Err(FileReadError {
            message: "Binary file detected".to_string(),
            is_binary: true,
        });
    }

    // Detect encoding and decode
    let (content, encoding) = decode_text(&bytes);

    let truncated = content.len() > MAX_FILE_SIZE as usize;

    Ok(FileContent {
        content,
        encoding,
        is_binary: false,
        size,
        truncated,
    })
}

/// Check if file content appears to be binary
fn is_binary(bytes: &[u8]) -> bool {
    // Check first 8000 bytes for null bytes or high proportion of non-printable chars
    let check_len = bytes.len().min(8000);
    let mut non_printable = 0;

    for &byte in &bytes[..check_len] {
        if byte == 0 {
            return true;
        }
        if byte < 32 && byte != b'\t' && byte != b'\n' && byte != b'\r' {
            non_printable += 1;
        }
    }

    // If more than 30% non-printable, consider binary
    non_printable > check_len / 3
}

/// Detect encoding and decode text
fn decode_text(bytes: &[u8]) -> (String, String) {
    // Try UTF-8 first
    if let Ok(content) = std::str::from_utf8(bytes) {
        return (content.to_string(), "UTF-8".to_string());
    }

    // Try UTF-8 with BOM
    if bytes.len() >= 3 && bytes[0] == 0xEF && bytes[1] == 0xBB && bytes[2] == 0xBF {
        if let Ok(content) = std::str::from_utf8(&bytes[3..]) {
            return (content.to_string(), "UTF-8 BOM".to_string());
        }
    }

    // Try other common encodings
    let encodings: &[(&str, &'static Encoding)] = &[
        ("GBK", encoding_rs::GBK),
        ("GB18030", encoding_rs::GB18030),
        ("UTF-16LE", encoding_rs::UTF_16LE),
        ("UTF-16BE", encoding_rs::UTF_16BE),
        ("Windows-1252", encoding_rs::WINDOWS_1252),
        ("ISO-8859-2", encoding_rs::ISO_8859_2),
    ];

    for (name, encoding) in encodings {
        let (decoded, _, had_errors) = encoding.decode(bytes);
        if !had_errors {
            return (decoded.into_owned(), name.to_string());
        }
    }

    // Fallback: replace invalid chars
    let (decoded, _, _) = encoding_rs::UTF_8.decode(bytes);
    (decoded.into_owned(), "UTF-8 (lossy)".to_string())
}

/// Get common text file extensions
#[allow(dead_code)]
pub fn is_text_extension(ext: &str) -> bool {
    let text_extensions = [
        "txt",
        "md",
        "json",
        "yaml",
        "yml",
        "toml",
        "ini",
        "cfg",
        "conf",
        "py",
        "rs",
        "go",
        "java",
        "c",
        "cpp",
        "h",
        "hpp",
        "cs",
        "js",
        "ts",
        "jsx",
        "tsx",
        "vue",
        "svelte",
        "html",
        "htm",
        "css",
        "scss",
        "sass",
        "less",
        "xml",
        "svg",
        "sql",
        "sh",
        "bash",
        "zsh",
        "ps1",
        "bat",
        "cmd",
        "rb",
        "php",
        "pl",
        "lua",
        "r",
        "scala",
        "swift",
        "kt",
        "kts",
        "gradle",
        "properties",
        "env",
        "gitignore",
        "dockerfile",
        "makefile",
        "cmake",
        "graphql",
        "proto",
        "txt",
        "log",
    ];

    text_extensions.contains(&ext.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_is_text_extension() {
        assert!(is_text_extension("py"));
        assert!(is_text_extension("RS"));
        assert!(!is_text_extension("exe"));
    }
}
