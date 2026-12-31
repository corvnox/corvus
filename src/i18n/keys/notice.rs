// SPDX-License-Identifier: GPL-3.0-or-later

//! Transient toast and error notice translation keys.

pub const NOTICE_WORKSPACE_LIMIT: &str = "notice.workspace_limit";
pub const NOTICE_TAB_LIMIT: &str = "notice.tab_limit";
pub const NOTICE_SPLIT_FAILED: &str = "notice.split_failed";
pub const NOTICE_SSH_NOT_FOUND: &str = "notice.ssh_not_found";
pub const NOTICE_SSH_FAILED: &str = "notice.ssh_failed";
pub const NOTICE_PROFILE_NOT_FOUND: &str = "notice.profile_not_found";
pub const NOTICE_PROFILE_SAVED: &str = "notice.profile_saved";
pub const NOTICE_PROFILE_DELETED: &str = "notice.profile_deleted";
pub const NOTICE_PROFILE_DUPLICATED: &str = "notice.profile_duplicated";
pub const NOTICE_PROFILE_DUPLICATE_FAILED: &str = "notice.profile_duplicate_failed";
pub const NOTICE_FAVORITE_ADDED: &str = "notice.favorite_added";
pub const NOTICE_FAVORITE_EXISTS: &str = "notice.favorite_exists";
pub const NOTICE_WORKSPACE_OPENED: &str = "notice.workspace_opened";
pub const NOTICE_INVALID_PATH: &str = "notice.invalid_path";
pub const NOTICE_FOLDER_INVALID: &str = "notice.folder_invalid";
pub const NOTICE_PATH_PASTED: &str = "notice.path_pasted";
pub const NOTICE_CLIPBOARD_EMPTY: &str = "notice.clipboard_empty";
pub const NOTICE_CLIPBOARD_TOO_LARGE: &str = "notice.clipboard_too_large";
pub const NOTICE_PASTED: &str = "notice.pasted";
pub const NOTICE_TERMINAL_UNAVAILABLE: &str = "notice.terminal_unavailable";
pub const NOTICE_PATH_COPIED: &str = "notice.path_copied";
pub const NOTICE_COPY_FAILED: &str = "notice.copy_failed";
pub const NOTICE_EXPORTED: &str = "notice.exported";
pub const NOTICE_EXPORT_FAILED: &str = "notice.export_failed";
pub const NOTICE_EXPORT_TRUNCATED: &str = "notice.export_truncated";
pub const NOTICE_NO_SESSION: &str = "notice.no_session";
pub const NOTICE_DETACHED: &str = "notice.detached";
pub const NOTICE_NEW_ACTIVITY: &str = "notice.new_activity";
pub const NOTICE_SESSION_EXITED: &str = "notice.session_exited";
pub const NOTICE_SESSION_EXITED_CODE: &str = "notice.session_exited_code";
pub const NOTICE_SESSION_RESTORE_FAILED: &str = "notice.session_restore_failed";
pub const NOTICE_SESSION_OPEN_FAILED: &str = "notice.session_open_failed";
pub const NOTICE_LAYOUT_SAVED: &str = "notice.layout_saved";
pub const NOTICE_LAYOUT_RESTORED: &str = "notice.layout_restored";
pub const NOTICE_LAYOUT_DELETED: &str = "notice.layout_deleted";
pub const NOTICE_ACCENT_SET: &str = "notice.accent_set";
pub const NOTICE_INVALID_ACCENT: &str = "notice.invalid_accent";

/// All keys in this module.
pub const ALL: &[&str] = &[
    NOTICE_WORKSPACE_LIMIT,
    NOTICE_TAB_LIMIT,
    NOTICE_SPLIT_FAILED,
    NOTICE_SSH_NOT_FOUND,
    NOTICE_SSH_FAILED,
    NOTICE_PROFILE_NOT_FOUND,
    NOTICE_PROFILE_SAVED,
    NOTICE_PROFILE_DELETED,
    NOTICE_PROFILE_DUPLICATED,
    NOTICE_PROFILE_DUPLICATE_FAILED,
    NOTICE_FAVORITE_ADDED,
    NOTICE_FAVORITE_EXISTS,
    NOTICE_WORKSPACE_OPENED,
    NOTICE_INVALID_PATH,
    NOTICE_FOLDER_INVALID,
    NOTICE_PATH_PASTED,
    NOTICE_CLIPBOARD_EMPTY,
    NOTICE_CLIPBOARD_TOO_LARGE,
    NOTICE_PASTED,
    NOTICE_TERMINAL_UNAVAILABLE,
    NOTICE_PATH_COPIED,
    NOTICE_COPY_FAILED,
    NOTICE_EXPORTED,
    NOTICE_EXPORT_FAILED,
    NOTICE_EXPORT_TRUNCATED,
    NOTICE_NO_SESSION,
    NOTICE_DETACHED,
    NOTICE_NEW_ACTIVITY,
    NOTICE_SESSION_EXITED,
    NOTICE_SESSION_EXITED_CODE,
    NOTICE_SESSION_RESTORE_FAILED,
    NOTICE_SESSION_OPEN_FAILED,
    NOTICE_LAYOUT_SAVED,
    NOTICE_LAYOUT_RESTORED,
    NOTICE_LAYOUT_DELETED,
    NOTICE_ACCENT_SET,
    NOTICE_INVALID_ACCENT,
];
