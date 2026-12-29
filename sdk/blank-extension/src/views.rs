//! The views an extension puts in the sidebar (VS Code's `TreeDataProvider`). `package.json` names them, under `viewsContainers` and
//! `views`. [`Extension::view_items`](crate::Extension::view_items) gives what they show, and
//! [`Extension::item_selected`](crate::Extension::item_selected) is told what the person pressed.

use serde::Serialize;
use serde_json::json;

use crate::error::Result;

/// One row of a view. The rows stand in the order they are given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Item {
    /// No other item of the view may have it, at any level. blank keeps what is unfolded and selected by it.
    pub id: String,
    pub label: String,
    /// Shown weaker beside the label.
    pub description: Option<String>,
    /// Shown when the pointer rests on the row, and read out by a screen reader.
    pub tooltip: Option<String>,
    /// A picture's path inside the extension's folder.
    pub icon: Option<String>,
    pub collapsible: Collapsible,
}

impl Item {
    /// An item with nothing but its label.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self { id: id.into(), label: label.into(), ..Self::default() }
    }
}

/// Whether an item has items below it, and how it stands until the person folds it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Collapsible {
    #[default]
    None,
    Collapsed,
    Expanded,
}

/// Says that the items of a view are others now. blank asks for them again, at each level that is unfolded, when it shows the view.
/// Changes that come quickly are told as one, five times a second at most. An error when `package.json` names no such view. Called while
/// `view_items` gives the items of the same view, it does nothing and is recorded as an error of the extension: blank would ask without
/// an end.
pub fn refresh(view: &str) -> Result<()> {
    crate::abi::call("views.refresh", &json!({ "viewId": view })).map(|_| ())
}
