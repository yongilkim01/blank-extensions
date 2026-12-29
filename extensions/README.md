# Write an extension

An extension of blank is a folder with a `package.json` and code compiled to WebAssembly. The code is written in Rust against the
`blank-extension` crate in `sdk/blank-extension`. `blank.hello/` is the smallest extension, and `blank.recent-changes/` is a larger one with a view in
the sidebar.

## The folder

blank reads each folder in the profile's `extensions` folder. A folder whose name begins with a dot is left out.

| File | What |
|---|---|
| `package.json` | What the extension is, and what it adds to blank. |
| the file that `main` names | The code. |
| the file that `icon` names | The picture in the list of the extensions and in the extension's tab. |
| `README.md` | The text of the extension's tab. The person can press its `https` links, and its `#heading` links, which scroll to that heading. Every other link shows as words with its address in the tooltip. |

Every picture is a file inside the folder: PNG, JPEG, GIF (its first frame), BMP, WebP or ICO. blank does not show an SVG file. Windows
reads WebP with its WebP Image Extension, which comes with Windows 11 and which a person can remove, so PNG is the safe choice. In the
place of a picture that blank cannot read, an extension has blank's own mark, and an item has none.

## package.json

The fields have VS Code's names and meanings. blank reads the ones in this table and ignores the others. The store requires every field
above `activationEvents`.

| Field | What blank does with it |
|---|---|
| `name`, `publisher` | Together they are the extension's id, `publisher.name`. Lower-case letters, digits and `-` only. |
| `displayName`, `description`, `version`, `icon` | Shown in the list and in the tab. `version` is three numbers, such as `1.0.0`. Of two folders with the same id, blank uses the newer version. |
| `main` | The code's path inside the folder. In this store it is `extension.wasm`. |
| `engines.blank` | The versions of blank that the extension runs on: `^1.53.0`, `>=1.53.0`, `1.x` or `*`. |
| `activationEvents` | `onStartupFinished` or `*` activates the extension after blank has started. `onView:<view id>` activates it when that view is first shown; its icon is there before. blank has no other event, and an extension that names none of these is never activated. |
| `contributes.configuration` | One block or a list of blocks, each with a `title` and `properties`. Each property is a setting with its `type`, `default`, `description` and `enum`. |
| `contributes.viewsContainers.activitybar` | A list of `id`, `title` and `icon`. Each container puts an icon in the icon row of a work's sidebar. |
| `contributes.views` | For each container id, a list of views with `id` and `name`. Only the extension's own containers can hold them. |

blank draws the shape of a container's icon in the colour of the sidebar's text, so the picture needs a transparent background. A picture
that fills its whole square shows as a square.

## The code

```rust
use blank_extension::{Extension, Result, configuration, messages};

#[derive(Default)]
struct Hello;

impl Extension for Hello {
    fn activate(&mut self) -> Result<()> {
        let text: Option<String> = configuration::get("hello.text")?;
        messages::show_information_message(&text.unwrap_or_default(), &[])?;
        Ok(())
    }
}

blank_extension::export!(Hello);
```

The type that implements `Extension` holds the extension's state. blank makes it once and calls it on one thread, one call at a time.
Only `activate` is required.

| Method | When blank calls it |
|---|---|
| `activate` | Once, first. |
| `configuration_changed` | A setting has a new value. |
| `files_changed` | Something changed in a watched folder. |
| `color_scheme_changed` | blank changed between light and dark. |
| `view_items` | blank shows a view, the person unfolds an item, or the extension called `views::refresh`. |
| `item_selected` | The person pressed an item. |
| `deactivate` | Once, last: the extension was turned off, or blank ends. |

## What an extension can use

Each module of the crate is one area. The doc comments in the crate say what each function returns and when it fails.

| Module | What | Limits |
|---|---|---|
| `configuration` | Reads a setting by its whole key, and gives a setting of the extension's own a value. | Only a setting that `contributes.configuration` declares, and only a value that its `type`, `enum`, `minimum` and `maximum` allow. |
| `messages` | Shows an information, a warning or an error message, with or without buttons. | |
| `dialogs` | Asks the person for a folder, a file, or a place to save a file. | A save dialog writes nothing. |
| `documents` | Reads a text file at an absolute path. | Up to 5 MiB, and text only. |
| `diff` | Finds the lines that differ between two texts. | Up to 8 MiB of JSON for the two texts together. |
| `files` | Lists what is right inside a folder at an absolute path, and watches a folder: what is right inside it, or everything under it. | Lists up to 10,000 files and folders. Watches up to 50,000 with everything under a folder, not counting the names that the extension leaves out. A larger folder gives the error `folder_too_large`. |
| `theming` | Tells whether blank is light or dark. | |
| `clipboard` | Reads and writes the clipboard's text. | Reads up to 5 MiB. |
| `window` | Opens a web page, shows a file in the File Explorer, and brings blank to the front. | Web pages at `https` addresses only. |
| `views` | The items of the extension's views in the sidebar. | See below. |

A function that waits for the person, such as a dialog or a message with buttons, returns when they have answered. The extension does
nothing else until then. The time that `activate` waits for a person does not count in the activation time that blank shows.

The code has no other way to the computer. It cannot open a file or a connection, start a program, or read the clock.

### Views

`view_items(view, parent)` gives the items of one level: the top of the view when `parent` is `None`, else the items below the item with
that id. An `Item` has an `id`, a `label`, and optionally a `description`, a `tooltip`, an `icon` and `collapsible`.

- Give each item an id that no other item of the view has. blank shows only the first of two items with the same id.
- Call `views::refresh(view)` when the items changed. blank then asks for the levels that the person sees. Until the new items come, the
  old ones stay.
- Do not call `views::refresh` in `view_items`. blank would ask without an end, so the call does nothing for the same view and is
  recorded as an error.
- An error from `view_items` shows in the place of the items. blank asks again after `views::refresh`, or when the person folds and
  unfolds that level.
- A view may have many thousand items. blank draws the rows that show.
- The person can walk the items with the arrow keys, Home, End, PageUp and PageDown, and press one with Enter or Space. The extension hears the press alone.
- blank shows an item's `tooltip` when the pointer rests on its row, and a screen reader reads it.

## Time, memory and errors

- One call may run for 5 seconds, not counting the time it waits for blank. An extension that runs longer is stopped. Its
  icons go, and a notice tells the person why.
- The code may use 256 MiB of memory. One request or answer may be 8 MiB of JSON.
- An error or a panic in `activate` stops the extension. After `activate`, blank records the error and the extension runs on.
- The extension's tab shows both kinds of error under «기능», «런타임 상태».

## Build and try it

You need [rustup](https://rustup.rs) and Node.js 24. rustup installs the version of Rust that `rust-toolchain.toml` names.

1. Make the folder `extensions/<publisher.name>` with `package.json`, `README.md`, an icon, `Cargo.toml` and `src/lib.rs`. Start from a copy of
   `blank.hello`. `Cargo.toml` needs `crate-type = ["cdylib"]` under `[lib]`, and a `name` that no other extension here has.
2. Run `cargo check --target wasm32-unknown-unknown`. It adds the new crate to `Cargo.lock`, which belongs in the commit.
3. Build the package:

   ```
   node tools/store.mjs package <publisher.name>
   ```

   It writes `dist/<publisher.name-version>.bext`, which is a zip.
4. Unpack that file into the folder `<publisher.name-version>` inside the profile's `extensions` folder.
5. Restart blank.

The main [README](../README.md) says how a version is published.
