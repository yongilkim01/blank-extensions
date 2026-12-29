//! What an extension of blank is written against. An extension is a type that implements [`Extension`], named once in [`export!`], and
//! built as a `cdylib` for `wasm32-unknown-unknown`. Each area of blank it can use is a module here, named as in VS Code.
//!
//! ```ignore
//! use blank_extension::{Extension, Result, configuration, messages};
//!
//! #[derive(Default)]
//! struct Hello;
//!
//! impl Extension for Hello {
//!     fn activate(&mut self) -> Result<()> {
//!         let text: Option<String> = configuration::get("hello.text")?;
//!         messages::show_information_message(text.as_deref().unwrap_or("Hello"), &[])?;
//!         Ok(())
//!     }
//! }
//!
//! blank_extension::export!(Hello);
//! ```

#![allow(clippy::missing_errors_doc)]

#[doc(hidden)]
pub mod abi;
pub mod clipboard;
pub mod configuration;
pub mod dialogs;
pub mod diff;
pub mod documents;
mod error;
pub mod files;
pub mod messages;
pub mod theming;
pub mod views;
pub mod window;

pub use error::{Error, Result};

/// An extension. blank makes one with `Default` and calls it on one thread, one call at a time. A panic and a returned error are
/// recorded as errors of the extension. The extension runs on after one, unless it came from `activate`.
pub trait Extension: Default + 'static {
    /// Called once, when one of the `activationEvents` in `package.json` happens.
    fn activate(&mut self) -> Result<()>;

    /// Called once, before blank lets the extension go.
    fn deactivate(&mut self) {}

    /// The settings of `keys` have new values, which `configuration::get` reads.
    fn configuration_changed(&mut self, _keys: &[String]) -> Result<()> {
        Ok(())
    }

    /// Something changed in a folder that `files::watch` watches.
    fn files_changed(&mut self, _changes: &[files::FileChange]) -> Result<()> {
        Ok(())
    }

    /// blank looks light or dark now, where it was the other before.
    fn color_scheme_changed(&mut self, _color_scheme: theming::ColorScheme) -> Result<()> {
        Ok(())
    }

    /// The items of a view: those at its top without a `parent`, else those below the item with that id. blank asks when it shows the
    /// view, when the person unfolds an item, and after `views::refresh`. It shows an error in the place of the items.
    fn view_items(&mut self, _view: &str, _parent: Option<&str>) -> Result<Vec<views::Item>> {
        Ok(Vec::new())
    }

    /// The person pressed the item with this id, which also unfolds or folds one that has items below it.
    fn item_selected(&mut self, _view: &str, _item: &str) -> Result<()> {
        Ok(())
    }
}

/// Exports `$extension` as this library's extension.
#[macro_export]
macro_rules! export {
    ($extension:ty) => {
        const _: () = {
            static EXTENSION: $crate::abi::Slot<$extension> = $crate::abi::Slot::new();

            #[unsafe(no_mangle)]
            extern "C" fn activate() -> u64 {
                $crate::abi::activate(&EXTENSION)
            }

            #[unsafe(no_mangle)]
            extern "C" fn deactivate() {
                $crate::abi::deactivate(&EXTENSION);
            }

            #[unsafe(no_mangle)]
            extern "C" fn blank_event(start: u32, length: u32) -> u64 {
                $crate::abi::event(&EXTENSION, start, length)
            }

            #[unsafe(no_mangle)]
            extern "C" fn blank_alloc(length: u32) -> u32 {
                $crate::abi::alloc(length)
            }
        };
    };
}
