// SPDX-License-Identifier: GPL-3.0-or-later

//! Validation errors, default names and theme exchange error keys.

pub const ERROR_PORT: &str = "error.port";
pub const ERROR_UNKNOWN_FIELD: &str = "error.unknown_field";
pub const ERROR_BOOL: &str = "error.bool";
pub const ERROR_FORWARDING: &str = "error.forwarding";
pub const ERROR_FORWARDING_KIND: &str = "error.forwarding_kind";
pub const ERROR_VALUE_REQUIRED: &str = "error.value_required";
pub const ERROR_OPACITY: &str = "error.opacity";
pub const ERROR_RADIUS: &str = "error.radius";
pub const ERROR_DIVIDER_WIDTH: &str = "error.divider_width";
pub const ERROR_DIVIDER_RADIUS: &str = "error.divider_radius";
pub const ERROR_THEME_SIZE: &str = "error.theme_size";
pub const ERROR_THEME_PARSE: &str = "error.theme_parse";
pub const ERROR_THEME_PATH: &str = "error.theme_path";
pub const ERROR_THEME_LIMIT: &str = "error.theme_limit";
pub const ERROR_FOLDER_NOT_FOUND: &str = "error.folder_not_found";
pub const ERROR_FOLDER_UNREADABLE: &str = "error.folder_unreadable";
pub const ERROR_NOT_FOLDER: &str = "error.not_folder";
pub const ERROR_PATH_NON_UTF8: &str = "error.path_non_utf8";
pub const WORKSPACE_DEFAULT: &str = "workspace.default";
pub const TERMINAL_SHELL: &str = "terminal.shell";

/// All keys in this module.
pub const ALL: &[&str] = &[
    ERROR_PORT,
    ERROR_UNKNOWN_FIELD,
    ERROR_BOOL,
    ERROR_FORWARDING,
    ERROR_FORWARDING_KIND,
    ERROR_VALUE_REQUIRED,
    ERROR_OPACITY,
    ERROR_RADIUS,
    ERROR_DIVIDER_WIDTH,
    ERROR_DIVIDER_RADIUS,
    ERROR_THEME_SIZE,
    ERROR_THEME_PARSE,
    ERROR_THEME_PATH,
    ERROR_THEME_LIMIT,
    ERROR_FOLDER_NOT_FOUND,
    ERROR_FOLDER_UNREADABLE,
    ERROR_NOT_FOLDER,
    ERROR_PATH_NON_UTF8,
    WORKSPACE_DEFAULT,
    TERMINAL_SHELL,
];
