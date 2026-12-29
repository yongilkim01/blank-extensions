# Recent Changes

Lists the files that changed in a folder and in the folders below it, newest first, in its own view in the sidebar of a work.

- Each row shows a file, how many lines the change added and removed, and the folder that the file is in.
- A press on a row copies the file's path and shows the file in the File Explorer.

## Settings

| Setting | Default | Meaning |
|---|---|---|
| `recentChanges.folder` | (empty) | The folder to watch. When it is empty, a folder dialog asks for one, and the folder picked is kept here. |
| `recentChanges.leaveOut` | `.git`, `.hg`, `.svn`, `node_modules`, `target` | The names of files and folders that are not watched, at any depth. |
| `recentChanges.maxItems` | 20 | How many files the list keeps. |

## What it does not do

- It cannot watch a folder that holds more than 50,000 files and folders, without the names that are left out.
- It counts lines from the text it saw last. When it starts it reads up to 2,000 files and 16 MiB, those nearest to the folder first. A
  file beyond that shows no count for its first change.
- A file that is no text, or is longer than 5 MiB, is listed without a count.
