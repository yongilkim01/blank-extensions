//! The look of blank (VS Code's `window.activeColorTheme`). blank keeps a copy beside the extension, so a read is cheap.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::{Error, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ColorScheme {
    Dark,
    Light,
}

/// Whether blank looks light or dark now. [`Extension::color_scheme_changed`](crate::Extension::color_scheme_changed) tells of a change.
pub fn color_scheme() -> Result<ColorScheme> {
    let mut answer = crate::abi::call("theming.colorScheme", &json!({}))?;
    serde_json::from_value(answer.get_mut("colorScheme").map_or_default(Value::take)).map_err(|error| Error::new(format!("the colour scheme: {error}")))
}
