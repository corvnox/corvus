// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu and palette translation keys.

pub const CTX_OPEN_HERE: &str = "ctx.open_here";
pub const CTX_SPLIT_RIGHT: &str = "ctx.split_right";
pub const CTX_SPLIT_DOWN: &str = "ctx.split_down";
pub const CTX_ADD_FAVORITE: &str = "ctx.add_favorite";
pub const CTX_REMOVE_FAVORITE: &str = "ctx.remove_favorite";
pub const CTX_REMOVE_RECENT: &str = "ctx.remove_recent";
pub const CTX_COPY_PATH: &str = "ctx.copy_path";
pub const CTX_CONNECT: &str = "ctx.connect";
pub const CTX_CONFIGURE_SSH: &str = "ctx.configure_ssh";
pub const CTX_DUPLICATE_CONNECTION: &str = "ctx.duplicate_connection";
pub const CTX_DELETE_CONNECTION: &str = "ctx.delete_connection";
pub const CTX_OPEN_TAB: &str = "ctx.open_tab";
pub const CTX_FOCUS_SESSION: &str = "ctx.focus_session";
pub const CTX_CLOSE_PANE: &str = "ctx.close_pane";
pub const CTX_RENAME_TAB: &str = "ctx.rename_tab";
pub const CTX_TOGGLE_PIN: &str = "ctx.toggle_pin";
pub const CTX_DETACH: &str = "ctx.detach";
pub const CTX_CLOSE_TAB: &str = "ctx.close_tab";
pub const CTX_NEW_TERMINAL_HERE: &str = "ctx.new_terminal_here";
pub const CTX_RENAME_WORKSPACE: &str = "ctx.rename_workspace";
pub const CTX_CLOSE_WORKSPACE: &str = "ctx.close_workspace";
pub const CTX_CHANGE_ACCENT: &str = "ctx.change_accent";
pub const CTX_SAVE_LAYOUT: &str = "ctx.save_layout";
pub const CTX_RESTORE_LAYOUT: &str = "ctx.restore_layout";
pub const CTX_DELETE_LAYOUT: &str = "ctx.delete_layout";
pub const CTX_COPY_SELECTION: &str = "ctx.copy_selection";
pub const CTX_PASTE: &str = "ctx.paste";
pub const CTX_ZOOM_PANE: &str = "ctx.zoom_pane";
pub const PALETTE_PLACEHOLDER: &str = "palette.placeholder";
pub const PALETTE_NO_RESULTS: &str = "palette.no_results";

/// All keys in this module.
pub const ALL: &[&str] = &[
    CTX_OPEN_HERE,
    CTX_SPLIT_RIGHT,
    CTX_SPLIT_DOWN,
    CTX_ADD_FAVORITE,
    CTX_REMOVE_FAVORITE,
    CTX_REMOVE_RECENT,
    CTX_COPY_PATH,
    CTX_CONNECT,
    CTX_CONFIGURE_SSH,
    CTX_DUPLICATE_CONNECTION,
    CTX_DELETE_CONNECTION,
    CTX_OPEN_TAB,
    CTX_FOCUS_SESSION,
    CTX_CLOSE_PANE,
    CTX_RENAME_TAB,
    CTX_TOGGLE_PIN,
    CTX_DETACH,
    CTX_CLOSE_TAB,
    CTX_NEW_TERMINAL_HERE,
    CTX_RENAME_WORKSPACE,
    CTX_CLOSE_WORKSPACE,
    CTX_CHANGE_ACCENT,
    CTX_SAVE_LAYOUT,
    CTX_RESTORE_LAYOUT,
    CTX_DELETE_LAYOUT,
    CTX_COPY_SELECTION,
    CTX_PASTE,
    CTX_ZOOM_PANE,
    PALETTE_PLACEHOLDER,
    PALETTE_NO_RESULTS,
];
