// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel token groups (title, start index, count).

/// Grouped theme token ranges in panel order.
pub const THEME_GROUPS: [(&str, usize, usize); 6] = [
    ("theme.group.window", 0, 5),
    ("theme.group.text", 5, 7),
    ("theme.group.sidebar", 12, 3),
    ("theme.group.tabs", 15, 8),
    ("theme.group.panes", 23, 7),
    ("theme.group.states", 30, 9),
];
