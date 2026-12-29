//! The clipboard of the computer (VS Code's `env.clipboard`).

use serde_json::{Value, json};

use crate::error::{Error, Result};

/// The text on the clipboard, empty when there is none. An error for a text longer than 5 MiB.
pub fn read_text() -> Result<String> {
    match crate::abi::call("clipboard.readText", &Value::Null)? {
        Value::String(text) => Ok(text),
        other => Err(Error::new(format!("the text of the clipboard: {other}"))),
    }
}

/// Puts a text on the clipboard, in place of what it holds. An error when another program keeps the clipboard to itself.
pub fn write_text(text: &str) -> Result<()> {
    let taken = crate::abi::call("clipboard.writeText", &json!({ "text": text }))?;
    if taken == true { Ok(()) } else { Err(Error::new("the clipboard did not take the text")) }
}
