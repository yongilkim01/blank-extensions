//! The contract with `extension-host.exe`, which only `export!` and the modules of this crate use.
//!
//! A text crosses as UTF-8 JSON in the extension's memory. Its place is one `u64`, the start in the high half and the length in the low
//! half. The host asks `blank_alloc` for each text it writes, and the side that is handed a text owns it. `activate` and `blank_event`
//! return 0 for "done, with nothing to say", or the place of a reply `{"ok", "result" | "error"}`, the shape `blank_call` replies with. The host has read a
//! returned reply before it calls the extension again.

#![allow(clippy::cast_possible_truncation)]

use std::cell::{Cell, UnsafeCell};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::Extension;
use crate::error::{Error, Result};
use crate::files::FileChange;
use crate::theming::ColorScheme;

const DONE: u64 = 0;

/// The one extension of the library, made by its first `activate`.
pub struct Slot<E>(UnsafeCell<Option<E>>);

// SAFETY: the host runs an extension on one thread, and wasm32-unknown-unknown has no others.
unsafe impl<E> Sync for Slot<E> {}

impl<E: Extension> Slot<E> {
    #[must_use]
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(UnsafeCell::new(None))
    }

    fn with<R>(&self, run: impl FnOnce(&mut E) -> R) -> R {
        // SAFETY: the host never calls the extension while a call runs, and it drops the stack of a call that trapped.
        let extension = unsafe { &mut *self.0.get() };
        run(extension.get_or_insert_default())
    }
}

pub fn activate<E: Extension>(slot: &Slot<E>) -> u64 {
    std::panic::set_hook(Box::new(|panic| {
        let _ = call("extension.panicked", &json!({ "message": panic.to_string() }));
    }));
    answer(slot.with(E::activate))
}

pub fn deactivate<E: Extension>(slot: &Slot<E>) {
    slot.with(E::deactivate);
}

#[derive(Deserialize)]
#[serde(tag = "event", content = "params")]
enum Event {
    #[serde(rename = "configuration.changed")]
    Configuration { keys: Vec<String> },
    #[serde(rename = "files.changed")]
    Files { changes: Vec<FileChange> },
    #[serde(rename = "theming.changed", rename_all = "camelCase")]
    ColorScheme { color_scheme: ColorScheme },
    #[serde(rename = "views.items")]
    ViewItems { view: String, parent: Option<String> },
    #[serde(rename = "views.selected")]
    ItemSelected { view: String, item: String },
}

pub fn event<E: Extension>(slot: &Slot<E>, start: u32, length: u32) -> u64 {
    match serde_json::from_slice(&take(start, length)) {
        Ok(Event::Configuration { keys }) => answer(slot.with(|extension| extension.configuration_changed(&keys))),
        Ok(Event::Files { changes }) => answer(slot.with(|extension| extension.files_changed(&changes))),
        Ok(Event::ColorScheme { color_scheme }) => answer(slot.with(|extension| extension.color_scheme_changed(color_scheme))),
        Ok(Event::ViewItems { view, parent }) => answer(slot.with(|extension| extension.view_items(&view, parent.as_deref())).map(|items| json!({ "items": items }))),
        Ok(Event::ItemSelected { view, item }) => answer(slot.with(|extension| extension.item_selected(&view, &item))),
        Err(_) => DONE,
    }
}

#[must_use]
pub fn alloc(length: u32) -> u32 {
    let memory = vec![0_u8; length as usize].into_boxed_slice();
    Box::into_raw(memory).cast::<u8>().expose_provenance() as u32
}

/// The text the host wrote into memory it got from `alloc(length)`.
fn take(start: u32, length: u32) -> Box<[u8]> {
    let memory = std::ptr::slice_from_raw_parts_mut(std::ptr::with_exposed_provenance_mut::<u8>(start as usize), length as usize);
    // SAFETY: the host hands back, once, the place and the length of memory `alloc` gave it.
    unsafe { Box::from_raw(memory) }
}

/// What a call of the extension returns to the host: nothing for `()`, else the result or the error as a reply.
pub fn answer(outcome: Result<impl Serialize>) -> u64 {
    thread_local!(static ANSWER: Cell<Vec<u8>> = const { Cell::new(Vec::new()) });
    let written = outcome.and_then(|result| serde_json::to_value(result).map_err(|error| Error::new(format!("the result does not serialize: {error}"))));
    let reply = match written {
        Ok(Value::Null) => return DONE,
        Ok(result) => json!({ "ok": true, "result": result }),
        Err(error) => json!({ "ok": false, "error": { "code": error.code, "message": error.message } }),
    };
    let text = reply.to_string().into_bytes();
    let place = place_of(&text);
    ANSWER.set(text);
    place
}

fn place_of(text: &[u8]) -> u64 {
    ((text.as_ptr().addr() as u64) << 32) | text.len() as u64
}

#[derive(Deserialize)]
struct Reply {
    ok: bool,
    #[serde(default)]
    result: Value,
    #[serde(default)]
    error: Error,
}

/// Asks blank for `method`, one row of the host's table of methods, and waits for the answer.
pub(crate) fn call(method: &str, params: &Value) -> Result<Value> {
    let request = json!({ "method": method, "params": params }).to_string();
    let place = place_of(request.as_bytes());
    // SAFETY: the host only reads the request, which lives until the call returns.
    let answered = unsafe { blank_call((place >> 32) as u32, request.len() as u32) };
    let reply: Reply = serde_json::from_slice(&take((answered >> 32) as u32, answered as u32)).map_err(|error| Error::new(format!("blank's answer to {method}: {error}")))?;
    if reply.ok { Ok(reply.result) } else { Err(reply.error) }
}

#[link(wasm_import_module = "blank")]
unsafe extern "C" {
    fn blank_call(start: u32, length: u32) -> u64;
}
