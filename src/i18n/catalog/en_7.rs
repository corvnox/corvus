// SPDX-License-Identifier: GPL-3.0-or-later

//! EN catalog part 7.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.files", "Workspace Files"),
    ("palette.cmd.launcher", "New Terminal / Open..."),
    ("palette.cmd.open_folder", "Open Folder..."),
    ("palette.cmd.open_file", "Open File..."),
    ("files.title", "Workspace files"),
    ("files.filter", "Filter files..."),
    ("files.empty", "No files in this folder"),
    (
        "files.no_preview",
        "Select a file in the tree to preview it here",
    ),
    ("files.binary", "Binary file ({size} bytes)"),
    ("files.truncated", "Preview truncated"),
    ("files.open_system", "Open externally"),
    ("files.insert_path", "Insert path"),
    ("files.size", "{size} bytes"),
    ("files.lines", "{count} lines"),
    ("files.unreadable", "Unreadable file or folder"),
    ("files.mode.pick_folder", "Choose a folder"),
    ("files.mode.pick_file", "Choose a file"),
    ("files.preview_title", "Preview"),
    (
        "files.hint",
        "Arrows navigate | Right/Left expand | Enter open | Alt+O system app | Alt+I insert path | Esc close",
    ),
    ("modal.open_system_title", "Open with system app"),
    (
        "modal.open_system_body",
        "The file will be opened with the system application. Corvus never runs it automatically.",
    ),
    ("notice.opened_system", "Opened with system app: {path}"),
    ("notice.open_failed", "Could not open: {error}"),
    (
        "launcher.placeholder",
        "Choose a shell, profile, folder, file or SSH...",
    ),
    ("launcher.shell", "Default shell"),
    ("launcher.section", "New terminal"),
];
