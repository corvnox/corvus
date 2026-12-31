// SPDX-License-Identifier: GPL-3.0-or-later

//! Command palette action identifiers.

/// High-level Corvus commands available from shortcuts and the palette.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CommandAction {
    /// Open a new workspace with a terminal.
    NewWorkspace,
    /// Close the active workspace.
    CloseWorkspace,
    /// Focus next workspace.
    NextWorkspace,
    /// Focus previous workspace.
    PreviousWorkspace,
    /// Open a new local terminal tab in the active workspace.
    NewTab,
    /// Split the active pane into columns.
    SplitColumns,
    /// Split the active pane into rows.
    SplitRows,
    /// Close the active pane.
    ClosePane,
    /// Close the active tab.
    CloseTab,
    /// Focus next tab.
    NextTab,
    /// Focus previous tab.
    PreviousTab,
    /// Toggle sidebar visibility.
    ToggleSidebar,
    /// Open the SSH management panel.
    ManageSsh,
    /// Open the command palette.
    OpenPalette,
    /// Open the theme panel.
    OpenThemes,
    /// Toggle pane zoom.
    ToggleZoom,
    /// Focus next pane.
    NextPane,
    /// Focus previous pane.
    PreviousPane,
    /// Export the active pane scrollback to a file.
    ExportScrollback,
    /// Paste clipboard text into the active pane after confirmation.
    PasteClipboard,
    /// Quit Corvus.
    Quit,
}
