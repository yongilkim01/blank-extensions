//! Lists the files that changed in one folder and the folders below it, newest first, in a view of its own. It uses each area of
//! blank's API once.

use std::collections::HashMap;

use blank_extension::files::{FileChange, FileChangeKind};
use blank_extension::theming::{self, ColorScheme};
use blank_extension::views::{self, Item};
use blank_extension::{Extension, Result, clipboard, configuration, dialogs, diff, documents, files, messages, window};

const VIEW: &str = "recentChanges.list";
const FOLDER: &str = "recentChanges.folder";
const LEAVE_OUT: &str = "recentChanges.leaveOut";
const MAX_ITEMS: &str = "recentChanges.maxItems";
/// The item that stands in the list while no folder is watched. No path is named so.
const CHOOSE_FOLDER: &str = "choose-folder";
/// What `documents::read_text` answers for a file that has gone again, and for a folder.
const NO_FILE: [&str; 2] = ["text_file_not_found", "text_file_invalid"];
/// So many files are read when a folder is first watched, and so many bytes of them kept: more takes longer than a call may.
const FILES_READ: usize = 2000;
const BYTES_READ: usize = 16 * 1024 * 1024;

const SEPARATORS: [char; 2] = ['\\', '/'];

struct Changed {
    path: String,
    /// None when there is no earlier text to count from, or no text at all.
    lines: Option<(u32, u32)>,
}

#[derive(Default)]
struct RecentChanges {
    /// The folder that is watched.
    folder: Option<String>,
    /// The text each file was seen with last, by its path.
    seen: HashMap<String, String>,
    /// Newest first.
    changes: Vec<Changed>,
}

impl Extension for RecentChanges {
    fn activate(&mut self) -> Result<()> {
        self.watch_set_folder()
    }

    fn configuration_changed(&mut self, keys: &[String]) -> Result<()> {
        let is_changed = |setting: &str| keys.iter().any(|key| key == setting);
        if is_changed(LEAVE_OUT) {
            self.stop_watching()?;
        }
        if is_changed(FOLDER) || is_changed(LEAVE_OUT) {
            self.watch_set_folder()?;
        }
        self.cut_list()?;
        views::refresh(VIEW)
    }

    fn files_changed(&mut self, changes: &[FileChange]) -> Result<()> {
        for change in changes {
            if self.inside(&change.path).is_none() {
                continue;
            }
            let before = self.changes.iter().position(|one| one.path == change.path).map(|at| self.changes.remove(at));
            let earlier = self.seen.remove(&change.path);
            if change.kind != FileChangeKind::Deleted {
                let is_new = before.is_none();
                let read = self.read_change(change, earlier, is_new)?;
                self.changes.splice(0..0, read);
                self.cut_list()?;
            }
        }
        views::refresh(VIEW)
    }

    fn color_scheme_changed(&mut self, _color_scheme: ColorScheme) -> Result<()> {
        views::refresh(VIEW)
    }

    fn view_items(&mut self, _view: &str, _parent: Option<&str>) -> Result<Vec<Item>> {
        if self.folder.is_none() {
            return Ok(vec![Item::new(CHOOSE_FOLDER, "Choose a folder...")]);
        }
        let icon = match theming::color_scheme()? {
            ColorScheme::Dark => "file-dark.png",
            ColorScheme::Light => "file-light.png",
        };
        let item = |one: &Changed| {
            let name = file_name(&one.path);
            let folder = self.inside(&one.path).and_then(|inside| inside.strip_suffix(name)).unwrap_or_default().trim_end_matches(SEPARATORS);
            let lines = one.lines.map(|(added, removed)| format!("+{added} -{removed}"));
            let description: Vec<&str> = lines.as_deref().into_iter().chain((!folder.is_empty()).then_some(folder)).collect();
            Item { description: Some(description.join(" ")), tooltip: Some(one.path.clone()), icon: Some(icon.to_owned()), ..Item::new(&one.path, name) }
        };
        Ok(self.changes.iter().map(item).collect())
    }

    fn item_selected(&mut self, _view: &str, item: &str) -> Result<()> {
        if item == CHOOSE_FOLDER {
            self.ask_folder()?;
            return views::refresh(VIEW);
        }
        clipboard::write_text(item)?;
        window::reveal_path(item)?;
        messages::show_information_message(&format!("Copied {item}"), &[]).map(|_| ())
    }
}

impl RecentChanges {
    /// Watches the folder of the setting, or the one the person picks when the setting is empty.
    fn watch_set_folder(&mut self) -> Result<()> {
        match configuration::get::<String>(FOLDER)?.filter(|folder| !folder.is_empty()) {
            Some(folder) => self.watch(&folder),
            None => self.ask_folder(),
        }
    }

    /// Watches the folder the person picks, and keeps it in the setting for the next time.
    fn ask_folder(&mut self) -> Result<()> {
        let Some(folder) = dialogs::show_open_folder_dialog(self.folder.as_deref())? else {
            return if self.folder.is_some() { Ok(()) } else { messages::show_warning_message("No folder was chosen, so no changes are listed.", &[]).map(|_| ()) };
        };
        self.watch(&folder)?;
        if self.folder.as_ref() == Some(&folder) { configuration::update(FOLDER, &folder) } else { Ok(()) }
    }

    fn watch(&mut self, folder: &str) -> Result<()> {
        if self.folder.as_deref() == Some(folder) {
            return Ok(());
        }
        self.stop_watching()?;
        let left_out: Vec<String> = configuration::get(LEAVE_OUT)?.unwrap_or_default();
        let left_out: Vec<&str> = left_out.iter().map(String::as_str).collect();
        match files::watch_recursive(folder, &left_out) {
            Ok(()) => {
                self.folder = Some(folder.to_owned());
                self.read_texts(folder, &left_out);
            }
            Err(error) => drop(messages::show_error_message(&format!("{folder} cannot be watched: {error}"), &[])?),
        }
        Ok(())
    }

    fn stop_watching(&mut self) -> Result<()> {
        self.changes.clear();
        self.seen.clear();
        self.folder.take().map_or(Ok(()), |before| files::unwatch(&before))
    }

    /// Reads the files that are there already, those nearest to the folder first, so that the first change of each can be counted.
    fn read_texts(&mut self, folder: &str, left_out: &[&str]) {
        let (mut files, mut bytes) = (0, 0);
        let mut level = vec![folder.trim_end_matches(SEPARATORS).to_owned()];
        while !level.is_empty() {
            let mut below = Vec::new();
            for folder in level {
                for entry in files::read_directory(&folder).unwrap_or_default() {
                    if entry.is_symbolic_link || left_out.iter().any(|name| name.eq_ignore_ascii_case(&entry.name)) {
                        continue;
                    }
                    let path = format!("{folder}\\{}", entry.name);
                    if entry.is_folder {
                        below.push(path);
                        continue;
                    }
                    if files == FILES_READ || bytes >= BYTES_READ {
                        return;
                    }
                    files += 1;
                    if let Ok(text) = documents::read_text(&path) {
                        bytes += text.len();
                        self.seen.insert(path, text);
                    }
                }
            }
            level = below;
        }
    }

    /// The path from the folder watched now; none for a change of the folder before, which can still come.
    fn inside<'a>(&self, path: &'a str) -> Option<&'a str> {
        path.strip_prefix(self.folder.as_deref()?.trim_end_matches(SEPARATORS))?.strip_prefix(SEPARATORS)
    }

    /// What the list shows of a file that was made or changed; none for a folder and for a file that has gone again.
    fn read_change(&mut self, change: &FileChange, earlier: Option<String>, is_new: bool) -> Result<Option<Changed>> {
        let path = change.path.clone();
        let text = match documents::read_text(&path) {
            Ok(text) => text,
            Err(error) if NO_FILE.contains(&error.code.as_str()) => return Ok(None),
            Err(error) => {
                if is_new {
                    messages::show_warning_message(&format!("The lines of {} cannot be counted: {error}", file_name(&path)), &[])?;
                }
                return Ok(Some(Changed { path, lines: None }));
            }
        };
        let earlier = if change.kind == FileChangeKind::Created { Some(String::new()) } else { earlier };
        let lines = match earlier {
            Some(earlier) => Some(diff::line_changes(&earlier, &text)?).map(|diff| (diff.added_lines, diff.removed_lines)),
            None => None,
        };
        self.seen.insert(path.clone(), text);
        Ok(Some(Changed { path, lines }))
    }

    fn cut_list(&mut self) -> Result<()> {
        let max_items = configuration::get::<f64>(MAX_ITEMS)?.unwrap_or(20.0);
        #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a number below zero is none")]
        self.changes.truncate(max_items as usize);
        Ok(())
    }
}

fn file_name(path: &str) -> &str {
    path.rsplit(SEPARATORS).next().unwrap_or(path)
}

blank_extension::export!(RecentChanges);
