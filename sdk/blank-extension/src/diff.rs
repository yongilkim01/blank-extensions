//! The difference between two texts, by the diff that blank's own compare window shows. VS Code has no such call for extensions.

use serde::Deserialize;
use serde_json::json;

use crate::error::{Error, Result};

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineDiff {
    /// The places that differ, from the top down.
    pub changes: Vec<LineChange>,
    pub added_lines: u32,
    pub removed_lines: u32,
    /// The texts took longer than five seconds, so the changes are right but cover more lines than they have to.
    pub hit_timeout: bool,
}

/// The lines `original` became the lines `modified`. One of the two is empty where lines were only added or removed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct LineChange {
    pub original: LineRange,
    pub modified: LineRange,
}

/// Lines counted from 1. `end_exclusive` is the line after the last one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LineRange {
    pub start: u32,
    pub end_exclusive: u32,
}

/// The lines that differ between two texts, and how many were added and removed. White space counts. The kind of a line break does
/// not, nor whether the last line has one. The two texts together may be 8 MiB of JSON.
pub fn line_changes(original: &str, modified: &str) -> Result<LineDiff> {
    let diff = crate::abi::call("diff.compute", &json!({ "original": original, "modified": modified }))?;
    serde_json::from_value(diff).map_err(|error| Error::new(format!("the diff: {error}")))
}
