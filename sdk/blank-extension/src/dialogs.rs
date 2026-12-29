//! The system's file dialogs, over blank's window (VS Code's `window.showOpenDialog` and `showSaveDialog`). Each returns the absolute
//! path the person picked, or none when they cancelled. The extension does nothing else until then.

use serde_json::{Value, json};

use crate::error::Result;

/// The files a dialog offers under one name: `("Pictures", &["png", "jpg"])`, the extensions without the dot.
pub type Filter<'a> = (&'a str, &'a [&'a str]);

/// Asks for a folder. The dialog first shows `start` when it is a folder.
pub fn show_open_folder_dialog(start: Option<&str>) -> Result<Option<String>> {
    show(&json!({ "kind": "openFolder", "start": start }))
}

/// Asks for a file that is there, of one of `filters`, or any file when there are none. An empty `title` is the system's own.
pub fn show_open_file_dialog(title: &str, filters: &[Filter]) -> Result<Option<String>> {
    let filters: Vec<Value> = filters.iter().map(|(name, extensions)| json!({ "name": name, "extensions": extensions })).collect();
    show(&json!({ "kind": "openFile", "title": title, "filters": filters }))
}

/// Asks where to save a file of `extension` (without the dot), which the dialog calls `filter_name`, first named `file_name`. The
/// person was asked before a file that is there is picked. Nothing is written.
pub fn show_save_dialog(file_name: &str, filter_name: &str, extension: &str) -> Result<Option<String>> {
    show(&json!({ "kind": "saveFile", "fileName": file_name, "filterName": filter_name, "extension": extension }))
}

fn show(request: &Value) -> Result<Option<String>> {
    let reply = crate::abi::call("dialogs.show", request)?;
    Ok(reply["path"].as_str().map(str::to_owned))
}
