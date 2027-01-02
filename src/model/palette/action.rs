// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette action identifiers.

/// High-level Corvus commands available from shortcuts and the palette.
#[allow(missing_docs)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommandAction {
    NewWorkspace,
    CloseWorkspace,
    NextWorkspace,
    PreviousWorkspace,
    NewTab,
    SplitColumns,
    SplitRows,
    ClosePane,
    CloseTab,
    NextTab,
    PreviousTab,
    ToggleSidebar,
    ManageSsh,
    OpenPalette,
    OpenThemes,
    ToggleZoom,
    NextPane,
    PreviousPane,
    ExportScrollback,
    PasteClipboard,
    CopySelection,
    ToggleCopyMode,
    SearchScrollback,
    OpenQuickOpen,
    OpenFilesPanel,
    OpenLauncher,
    OpenFolderPicker,
    OpenFilePicker,
    OpenSettings,
    OpenKeymap,
    OpenWelcome,
    ReopenClosed,
    ManageLayouts,
    OpenDetachedSessions,
    ToggleFullscreen,
    ToggleZen,
    Quit,
}

#[allow(missing_docs)]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PaletteAction {
    Command(CommandAction),
    FocusWorkspace(crate::model::ids::WorkspaceId),
    FocusTab(crate::model::ids::TabId),
    OpenSsh(String),
    OpenProfile(usize),
    OpenFolder(std::path::PathBuf),
    RestoreLayout {
        workspace: crate::model::ids::WorkspaceId,
        name: String,
    },
    OpenFile(std::path::PathBuf),
    BrowseFolder(std::path::PathBuf),
    PickFolder,
    PickFile,
}

impl PaletteAction {
    /// Stable identifier used for persisted recent actions.
    #[must_use]
    pub fn record_id(&self) -> Option<String> {
        let raw = match self {
            Self::Command(action) => format!("cmd:{action:?}"),
            Self::FocusWorkspace(id) => format!("ws:{}", id.get()),
            Self::FocusTab(id) => format!("tab:{}", id.get()),
            Self::OpenSsh(name) => format!("ssh:{name}"),
            Self::OpenProfile(index) => format!("profile:{index}"),
            Self::OpenFolder(path) => format!("folder:{}", path.display()),
            Self::RestoreLayout { workspace, name } => {
                format!("layout:{}:{name}", workspace.get())
            }
            Self::OpenFile(path) => format!("file:{}", path.display()),
            Self::BrowseFolder(path) => format!("browse:{}", path.display()),
            Self::PickFolder => "pick:folder".to_owned(),
            Self::PickFile => "pick:file".to_owned(),
        };
        if raw.len() > 128 || raw.chars().any(char::is_control) {
            None
        } else {
            Some(raw)
        }
    }
}
