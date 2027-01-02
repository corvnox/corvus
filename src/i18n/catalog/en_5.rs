// SPDX-License-Identifier: GPL-3.0-or-later

//! EN catalog part 5.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.copy_selection", "Copy Selection"),
    ("palette.cmd.copy_mode", "Copy Mode"),
    ("palette.cmd.search", "Search Scrollback"),
    ("ctx.copy_selection", "Copy selection"),
    ("ctx.paste", "Paste"),
    ("ctx.zoom_pane", "Zoom pane"),
    ("search.placeholder", "Search scrollback..."),
    ("search.prompt", "Enter to search"),
    ("search.no_matches", "No matches"),
    ("search.status", "{current}/{total}"),
    ("search.case", "Case"),
    ("search.word", "Word"),
    ("copy.copied", "Selection copied"),
    ("copy.empty", "Nothing selected"),
    ("copy.mode_title", "COPY MODE"),
    (
        "copy.mode_hint",
        "Arrows move | Space extend | Enter copy | Esc exit",
    ),
];
