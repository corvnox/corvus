// SPDX-License-Identifier: GPL-3.0-or-later

//! Smoke-mode overlay, text, focus and tooltip state setup.

use std::path::Path;
use std::time::{Duration, Instant};

use crate::app::drag::{ChromeDragState, DragSource, DropTarget, DropZone};
use crate::app::state::{CorvusApp, FocusArea};
use crate::model::ids::{PaneId, TabId};
use crate::ui::model::ChromeButton;

pub(super) fn setup_overlays(
    app: &mut CorvusApp,
    temp: &Path,
    smoke_target: Option<(TabId, PaneId)>,
) {
    if let Some(pane) = app.workspace.active().map(|tab| tab.active_pane) {
        let state = app.pane_text_mut(pane);
        state.selection.begin(corvnox_types::CellPos::new(0, 0));
        state.selection.update(corvnox_types::CellPos::new(0, 1));
        state.selection.finish();
        state.search_open = true;
        state.search.append("sh");
    }
    app.palette = Some(crate::app::palette::PaletteState::quick_open());
    app.settings = Some(crate::app::settings::SettingsState {
        tab: crate::app::settings::SettingsTab::General,
        working: app.config.clone(),
        original: app.config.clone(),
        selected: 0,
        scroll: 0,
        filter: String::new(),
        search_focused: false,
        capture: None,
        editing: None,
        error: None,
    });
    setup_files_panel(app, temp);
    if let Some((tab, pane)) = smoke_target {
        app.chrome_drag = Some(ChromeDragState {
            source: DragSource::Folder(temp.to_path_buf()),
            start: (0, 0),
            active: true,
            target: Some(DropTarget::Pane {
                tab,
                pane,
                zone: DropZone::Right,
            }),
        });
    }
    if let Some(workspace) = app.workspace.active_space {
        app.save_workspace_layout(workspace, "Smoke");
    }
    app.layouts_panel = Some(crate::app::layouts::LayoutsPanelState {
        selected: 0,
        edit: None,
    });
    app.welcome = Some(crate::app::WelcomeState::default());
    app.focus_area = FocusArea::Tabs;
    app.hover.button = Some(ChromeButton::NewWorkspace);
    app.anim.hover_started = Instant::now()
        .checked_sub(Duration::from_secs(1))
        .unwrap_or_else(Instant::now);
}

fn setup_files_panel(app: &mut CorvusApp, temp: &Path) {
    let root = temp.join(format!("corvus-smoke-files-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&root);
    let sample = root.join("sample.txt");
    let _ = std::fs::write(&sample, "corvus file preview\nsecond line\n");
    let limits = app.file_limits();
    if let Ok(tree) = crate::files::FileTree::open(&root, limits) {
        app.files = Some(crate::app::files::FilesPanelState {
            tree,
            mode: crate::app::files::FilesMode::Browse,
            filter: String::new(),
            selected: 0,
            preview: None,
            scroll: 0,
        });
        app.files_load_preview(&sample);
    }
}
