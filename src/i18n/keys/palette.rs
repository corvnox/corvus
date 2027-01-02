// SPDX-License-Identifier: GPL-3.0-or-later

//! Quick-open palette sections and disabled reasons.

pub const PALETTE_QUICK_PLACEHOLDER: &str = "palette.quick_placeholder";
pub const PALETTE_SECTION_WORKSPACE: &str = "palette.section.workspace";
pub const PALETTE_SECTION_TABS: &str = "palette.section.tabs";
pub const PALETTE_SECTION_TERMINAL: &str = "palette.section.terminal";
pub const PALETTE_SECTION_PANE: &str = "palette.section.pane";
pub const PALETTE_SECTION_VIEW: &str = "palette.section.view";
pub const PALETTE_SECTION_SSH: &str = "palette.section.ssh";
pub const PALETTE_SECTION_PROFILES: &str = "palette.section.profiles";
pub const PALETTE_SECTION_FOLDERS: &str = "palette.section.folders";
pub const PALETTE_SECTION_LAYOUTS: &str = "palette.section.layouts";
pub const PALETTE_SECTION_FILES: &str = "palette.section.files";
pub const PALETTE_SECTION_TOOLS: &str = "palette.section.tools";
pub const PALETTE_SECTION_RECENT: &str = "palette.section.recent";
pub const PALETTE_REASON_NO_SESSION: &str = "palette.reason.no_session";
pub const PALETTE_REASON_NO_SELECTION: &str = "palette.reason.no_selection";
pub const PALETTE_REASON_PANE_LIMIT: &str = "palette.reason.pane_limit";
pub const PALETTE_REASON_SINGLE_ITEM: &str = "palette.reason.single_item";
pub const PALETTE_REASON_NOTHING_TO_CLOSE: &str = "palette.reason.nothing_to_close";

/// All keys in this module.
pub const ALL: &[&str] = &[
    PALETTE_QUICK_PLACEHOLDER,
    PALETTE_SECTION_WORKSPACE,
    PALETTE_SECTION_TABS,
    PALETTE_SECTION_TERMINAL,
    PALETTE_SECTION_PANE,
    PALETTE_SECTION_VIEW,
    PALETTE_SECTION_SSH,
    PALETTE_SECTION_PROFILES,
    PALETTE_SECTION_FOLDERS,
    PALETTE_SECTION_LAYOUTS,
    PALETTE_SECTION_FILES,
    PALETTE_SECTION_TOOLS,
    PALETTE_SECTION_RECENT,
    PALETTE_REASON_NO_SESSION,
    PALETTE_REASON_NO_SELECTION,
    PALETTE_REASON_PANE_LIMIT,
    PALETTE_REASON_SINGLE_ITEM,
    PALETTE_REASON_NOTHING_TO_CLOSE,
];
