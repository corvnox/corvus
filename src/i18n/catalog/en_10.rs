// SPDX-License-Identifier: GPL-3.0-or-later

//! Manager UI catalog part.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("welcome.title", "Welcome to Corvus"),
    (
        "welcome.subtitle",
        "Pick up where you left off or start a new session.",
    ),
    ("welcome.actions", "Quick actions"),
    ("welcome.recents", "Recent folders"),
    ("welcome.no_recents", "No recent folders yet"),
    ("welcome.cheatsheet", "Keyboard shortcuts"),
    (
        "welcome.ssh_missing",
        "SSH helper not found. Install corvnox-ssh or configure [ssh].helper.",
    ),
    (
        "welcome.hint",
        "Arrows navigate | Enter open | Esc close | F1 reopen",
    ),
    ("layouts.manager_title", "Layout manager"),
    (
        "layouts.manager_empty",
        "No saved layouts. Press S to save the active workspace.",
    ),
    ("layouts.apply", "Apply"),
    ("layouts.duplicate", "Duplicate"),
    ("layouts.rename", "Rename"),
    ("layouts.preview", "Preview"),
    (
        "layouts.manager_hint",
        "Arrows select | Enter apply | S save | R rename | D duplicate | Delete remove | M default | Esc close",
    ),
    (
        "layouts.edit_hint",
        "Type name | Enter confirm | Esc cancel",
    ),
    ("layouts.renamed", "Layout renamed: {name}"),
    ("layouts.duplicated", "Layout duplicated: {name}"),
    ("layouts.default_mark", "default"),
    ("layouts.default_set", "Default layout: {name}"),
    ("detached.title", "Detached sessions"),
    ("detached.empty", "No daemon panes available"),
    ("detached.reattach", "Reattach"),
    (
        "detached.unavailable",
        "Session daemon unavailable: {error}",
    ),
    (
        "detached.hint",
        "Arrows select | Enter reattach | R refresh | Esc close",
    ),
    ("detached.alive", "running"),
    ("detached.exited", "exited"),
    ("detached.reattached", "Reattached session {id}"),
    ("palette.cmd.welcome", "Welcome"),
    ("palette.cmd.reopen", "Reopen Closed Tab/Workspace"),
    ("palette.cmd.layouts", "Layout Manager"),
    ("palette.cmd.detached", "Detached Sessions"),
    ("palette.cmd.fullscreen", "Toggle Fullscreen"),
    ("palette.cmd.zen", "Toggle Zen Mode"),
    (
        "layouts.preview_format",
        "{tabs} tabs · {panes} panes · {ratios}",
    ),
];
