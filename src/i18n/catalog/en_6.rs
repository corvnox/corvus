// SPDX-License-Identifier: GPL-3.0-or-later

//! EN catalog part 6.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.open_quick_open", "Quick Open"),
    (
        "palette.quick_placeholder",
        "Go to workspace, tab, SSH, profile, folder, layout...",
    ),
    ("palette.section.workspace", "Workspace"),
    ("palette.section.tabs", "Terminal tab"),
    ("palette.section.terminal", "Terminal"),
    ("palette.section.pane", "Panes"),
    ("palette.section.view", "View"),
    ("palette.section.ssh", "SSH"),
    ("palette.section.profiles", "Profile"),
    ("palette.section.folders", "Folder"),
    ("palette.section.layouts", "Layout"),
    ("palette.section.files", "File"),
    ("palette.section.tools", "Tools"),
    ("palette.section.recent", "Recent"),
    ("palette.reason.no_session", "No active session"),
    ("palette.reason.no_selection", "Nothing selected"),
    ("palette.reason.pane_limit", "Pane limit reached"),
    ("palette.reason.single_item", "Only one available"),
    ("palette.reason.nothing_to_close", "Nothing to close"),
];
