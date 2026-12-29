//! The settings (VS Code's `workspace.getConfiguration`). blank keeps a copy beside the extension, so a read is cheap.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::error::{Error, Result};

/// The value of a setting by its whole key, `hello.text`: the person's, or the default `contributes.configuration` declares. None when
/// there is neither, and an error when the value is not a `T`.
pub fn get<T: DeserializeOwned>(key: &str) -> Result<Option<T>> {
    let value = crate::abi::call("configuration.get", &json!({ "key": key }))?;
    serde_json::from_value(value).map_err(|error| Error::new(format!("the setting {key}: {error}")))
}

/// Gives a setting that this extension's `package.json` declares a value (VS Code's `WorkspaceConfiguration.update`): it is written to
/// the person's settings, and [`get`] reads it once this returns. `None` takes the person's value away, so that the default counts
/// again. [`Extension::configuration_changed`](crate::Extension::configuration_changed) is told of the change as of any other. An error
/// for a setting of another extension, for a value that the setting's `type`, `enum`, `minimum` or `maximum` rules out, and while
/// blank has no window that could write it.
pub fn update(key: &str, value: impl Serialize) -> Result<()> {
    let value = serde_json::to_value(value).map_err(|error| Error::new(format!("the value of {key}: {error}")))?;
    crate::abi::call("configuration.update", &json!({ "key": key, "value": value })).map(|_| ())
}
