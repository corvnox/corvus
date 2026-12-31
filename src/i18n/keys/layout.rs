// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane placeholders, theme panel and saved layout labels.

pub const PANE_PENDING_TITLE: &str = "pane.pending_title";
pub const PANE_PENDING_HINT: &str = "pane.pending_hint";
pub const PANE_EXITED_TITLE: &str = "pane.exited_title";
pub const PANE_EXITED_HINT: &str = "pane.exited_hint";
pub const PANE_DETACHED_TITLE: &str = "pane.detached_title";
pub const PANE_DETACHED_HINT: &str = "pane.detached_hint";
pub const PANE_NO_TERMINAL: &str = "pane.no_terminal";
pub const THEME_TITLE: &str = "theme.title";
pub const THEME_PRESETS: &str = "theme.presets";
pub const THEME_PREVIEW: &str = "theme.preview";
pub const THEME_OPACITY: &str = "theme.opacity";
pub const THEME_RADIUS: &str = "theme.radius";
pub const THEME_DIVIDER_WIDTH: &str = "theme.divider_width";
pub const THEME_DIVIDER_RADIUS: &str = "theme.divider_radius";
pub const THEME_IMPORTED: &str = "theme.imported";
pub const THEME_EXPORTED: &str = "theme.exported";
pub const THEME_SAVED: &str = "theme.saved";
pub const THEME_IMPORT_FAILED: &str = "theme.import_failed";
pub const THEME_EXPORT_FAILED: &str = "theme.export_failed";
pub const THEME_GROUPS: &str = "theme.groups";
pub const THEME_CONTRAST_TEXT: &str = "theme.contrast_text";
pub const THEME_CONTRAST_INDICATOR: &str = "theme.contrast_indicator";
pub const THEME_RESET_BODY: &str = "theme.reset";
pub const GROUP_WINDOW: &str = "theme.group.window";
pub const GROUP_TEXT: &str = "theme.group.text";
pub const GROUP_SIDEBAR: &str = "theme.group.sidebar";
pub const GROUP_TABS: &str = "theme.group.tabs";
pub const GROUP_PANES: &str = "theme.group.panes";
pub const GROUP_STATES: &str = "theme.group.states";
pub const LAYOUTS_TITLE: &str = "layouts.title";
pub const LAYOUTS_SAVE: &str = "layouts.save";
pub const LAYOUTS_RESTORE: &str = "layouts.restore";
pub const LAYOUTS_DELETE: &str = "layouts.delete";
pub const LAYOUTS_EMPTY: &str = "layouts.empty";
pub const LAYOUTS_NAME: &str = "layouts.name";
pub const LAYOUTS_SAVED: &str = "layouts.saved";
pub const LAYOUTS_RESTORED: &str = "layouts.restored";
pub const LAYOUTS_DELETED: &str = "layouts.deleted";
pub const LAYOUTS_NOT_FOUND: &str = "layouts.not_found";
pub const LAYOUTS_INVALID: &str = "layouts.invalid";
/// All keys in this module.
pub const ALL: &[&str] = &[
    PANE_PENDING_TITLE,
    PANE_PENDING_HINT,
    PANE_EXITED_TITLE,
    PANE_EXITED_HINT,
    PANE_DETACHED_TITLE,
    PANE_DETACHED_HINT,
    PANE_NO_TERMINAL,
    THEME_TITLE,
    THEME_PRESETS,
    THEME_PREVIEW,
    THEME_OPACITY,
    THEME_RADIUS,
    THEME_DIVIDER_WIDTH,
    THEME_DIVIDER_RADIUS,
    THEME_IMPORTED,
    THEME_EXPORTED,
    THEME_SAVED,
    THEME_IMPORT_FAILED,
    THEME_EXPORT_FAILED,
    THEME_GROUPS,
    THEME_CONTRAST_TEXT,
    THEME_CONTRAST_INDICATOR,
    THEME_RESET_BODY,
    GROUP_WINDOW,
    GROUP_TEXT,
    GROUP_SIDEBAR,
    GROUP_TABS,
    GROUP_PANES,
    GROUP_STATES,
    LAYOUTS_TITLE,
    LAYOUTS_SAVE,
    LAYOUTS_RESTORE,
    LAYOUTS_DELETE,
    LAYOUTS_EMPTY,
    LAYOUTS_NAME,
    LAYOUTS_SAVED,
    LAYOUTS_RESTORED,
    LAYOUTS_DELETED,
    LAYOUTS_NOT_FOUND,
    LAYOUTS_INVALID,
];
