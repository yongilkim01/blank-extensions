//! blank's window, and what the system opens beside it.

use serde_json::{Value, json};

use crate::error::Result;

/// Brings blank's main window to the front, out of the task bar when it is minimized. Windows can refuse to put it before the
/// window the person works in.
pub fn focus() -> Result<()> {
    crate::abi::call("window.focus", &Value::Null).map(|_| ())
}

/// Opens a web page in the person's browser (VS Code's `env.openExternal`), and says whether the system took it. An error for
/// anything but an `https` address.
pub fn open_external(url: &str) -> Result<bool> {
    crate::abi::call("window.openExternal", &json!({ "url": url })).map(|opened| opened == true)
}

/// Shows a file or folder in the File Explorer, selected in the folder that holds it. It is not opened. An error when nothing is at
/// the absolute path.
pub fn reveal_path(path: &str) -> Result<()> {
    crate::abi::call("window.revealPath", &json!({ "path": path })).map(|_| ())
}
