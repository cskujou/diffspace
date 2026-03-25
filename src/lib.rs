//! Diffspace - A local text and directory comparison tool with web UI

pub mod commands;
mod comparator;
mod diff;
mod file_reader;
pub mod logger;
mod scanner;
pub mod server;
pub mod space;

pub use comparator::{DiffNode, DiffType};
pub use diff::DiffResult;
pub use file_reader::FileContent;
pub use scanner::FileNode;
