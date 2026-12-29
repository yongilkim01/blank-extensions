//! The files of the computer as texts (VS Code's `workspace.openTextDocument`).

use serde_json::{Value, json};

use crate::error::{Error, Result};

/// The text of the file at an absolute path, as blank's editor reads it: in the encoding its bytes show, without a byte order mark,
/// and with every line break an LF. An error for a file that is not there, is no text, or is longer than 5 MiB, and for one that is
/// not read within 30 seconds.
pub fn read_text(path: &str) -> Result<String> {
    match crate::abi::call("documents.readText", &json!({ "path": path }))?.get_mut("text").map(Value::take) {
        Some(Value::String(text)) => Ok(text),
        other => Err(Error::new(format!("the text of {path}: {other:?}"))),
    }
}
