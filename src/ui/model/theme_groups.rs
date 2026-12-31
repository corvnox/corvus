// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme panel token groups (title, start index, count).

/// Grouped theme token ranges in panel order.
pub const THEME_GROUPS: [(&str, usize, usize); 6] = [
    ("Ventana", 0, 5),
    ("Texto", 5, 7),
    ("Sidebar", 12, 3),
    ("Workspaces/Tabs", 15, 8),
    ("Splits/Panes", 23, 7),
    ("Estados", 30, 9),
];
