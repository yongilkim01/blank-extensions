//! Messages in blank's bottom right corner, under the extension's name (VS Code's `window.show…Message`).

use serde_json::json;

use crate::error::Result;

/// Shows a message. Without `buttons` it returns once the message is shown. With them it returns when the person has pressed one, or
/// none when the message was closed, and the extension does nothing else until then.
pub fn show_information_message(text: &str, buttons: &[&str]) -> Result<Option<String>> {
    show("info", text, buttons)
}

/// `show_information_message` for something the person should look at.
pub fn show_warning_message(text: &str, buttons: &[&str]) -> Result<Option<String>> {
    show("warning", text, buttons)
}

/// `show_information_message` for something that failed.
pub fn show_error_message(text: &str, buttons: &[&str]) -> Result<Option<String>> {
    show("error", text, buttons)
}

fn show(severity: &str, text: &str, buttons: &[&str]) -> Result<Option<String>> {
    let reply = crate::abi::call("messages.show", &json!({ "severity": severity, "text": text, "buttons": buttons }))?;
    let pressed = reply["button"].as_u64().and_then(|at| usize::try_from(at).ok()).and_then(|at| buttons.get(at));
    Ok(pressed.map(|button| (*button).to_owned()))
}
