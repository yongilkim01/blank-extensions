//! What is in the folders of the computer (VS Code's `workspace.fs.readDirectory`), and what changes in them (VS Code's
//! `workspace.createFileSystemWatcher`).

use serde::Deserialize;
use serde_json::json;

use crate::error::{Error, Result};

/// A file or folder right inside a folder.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectoryEntry {
    pub name: String,
    pub is_folder: bool,
    /// A link to a file or folder that is elsewhere. Following one to a folder can lead back to where you came from.
    pub is_symbolic_link: bool,
}

/// What is right inside the folder at an absolute path, the folders first. An error when there is no such folder, when it cannot be
/// read, and when it holds more than 10,000 files and folders.
pub fn read_directory(folder: &str) -> Result<Vec<DirectoryEntry>> {
    let mut reply = crate::abi::call("files.readDirectory", &json!({ "path": folder }))?;
    serde_json::from_value(reply["entries"].take()).map_err(|error| Error::new(format!("the entries of {folder}: {error}")))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileChangeKind {
    Created,
    /// Its size or the time it was written is another.
    Changed,
    Deleted,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FileChange {
    pub kind: FileChangeKind,
    /// The absolute path, with the folder as it was given to [`watch`].
    pub path: String,
}

/// Watches the folder at an absolute path until [`unwatch`] or until the extension is let go.
/// [`Extension::files_changed`](crate::Extension::files_changed) is told of each change after this returns. An error when there is no
/// such folder. Watching a folder again starts its watch anew.
///
/// Only the files and folders right inside the folder count, not those deeper: see [`watch_recursive`]. Changes that come quickly are gathered, so a file that was written ten times has changed once, one that came and went is not told of, and a renamed one
/// is deleted and created. A folder on another computer is looked at every two seconds. A watch ends without a word when
/// its folder itself is deleted.
pub fn watch(folder: &str) -> Result<()> {
    crate::abi::call("files.watch", &json!({ "folder": folder })).map(|_| ())
}

/// Watches the folder as [`watch`] does, with everything under it, at any depth. Nothing named as one of `without` is watched, nor what
/// is in it, whatever the case of its letters: name the folders that hold what a program makes, such as `node_modules`, `target` and
/// `.git`, which change often and hold very many files.
///
/// An error when the folder holds more than 50,000 files and folders, those `without` leaves out not counted. A link to a folder is
/// not followed. A folder that was moved out or deleted is told of with all that was in it. A folder on another computer is looked at
/// every ten seconds. A folder has one watch: the last of [`watch`] and this one.
pub fn watch_recursive(folder: &str, without: &[&str]) -> Result<()> {
    crate::abi::call("files.watch", &json!({ "folder": folder, "treeWithout": without })).map(|_| ())
}

/// Ends the watch of a folder. A change from before can still be told after this returns.
pub fn unwatch(folder: &str) -> Result<()> {
    crate::abi::call("files.unwatch", &json!({ "folder": folder })).map(|_| ())
}
