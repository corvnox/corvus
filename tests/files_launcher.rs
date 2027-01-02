// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::path::PathBuf;

use corvus::app::{FilesMode, PaletteKind, PaletteState};
use corvus::platform::FileDialog;
use support::smoke_app_at;

struct FakeDialog {
    folder: Option<PathBuf>,
    file: Option<PathBuf>,
}

impl FileDialog for FakeDialog {
    fn pick_folder(&self) -> Result<Option<PathBuf>, String> {
        Ok(self.folder.clone())
    }

    fn pick_file(&self) -> Result<Option<PathBuf>, String> {
        Ok(self.file.clone())
    }
}

#[test]
fn launcher_lists_shell_profiles_folders_ssh_and_open_actions() {
    let (_sandbox, mut app) = smoke_app_at("launcher", 1280, 800);
    app.open_launcher();
    assert_eq!(
        app.palette.as_ref().map(|p| p.kind),
        Some(PaletteKind::Launcher)
    );
    let results = app.palette_results();
    assert!(results.iter().any(|e| e.id == "launcher:shell"));
    assert!(results.iter().any(|e| e.id == "launcher:open_folder"));
    assert!(results.iter().any(|e| e.id == "launcher:open_file"));
    assert!(results.iter().any(|e| e.id.starts_with("folder:")));

    app.palette = Some(PaletteState::launcher());
    if let Some(state) = app.palette.as_mut() {
        state.query.push_str("open file");
    }
    app.palette_execute_selected();
    assert!(app.files.is_some());
    assert_eq!(
        app.files.as_ref().map(|panel| panel.mode),
        Some(FilesMode::PickFile)
    );
}

#[test]
fn folder_and_file_pickers_use_adapter_and_fall_back_to_tree() {
    let (sandbox, mut app) = smoke_app_at("pickers", 1280, 800);
    let folder = sandbox.path("pick-me");
    std::fs::create_dir_all(&folder).expect("folder");
    let before = app.workspace.tabs().len();
    app.pick_folder_with(&FakeDialog {
        folder: Some(folder.clone()),
        file: None,
    });
    assert_eq!(app.workspace.tabs().len(), before + 1);

    let file = sandbox.path("doc.txt");
    std::fs::write(&file, "hello preview\n").expect("file");
    app.pick_file_with(&FakeDialog {
        folder: None,
        file: Some(file.clone()),
    });
    let panel = app.files.as_ref().expect("panel");
    let preview = panel.preview.as_ref().expect("preview");
    assert_eq!(preview.path, std::fs::canonicalize(&file).expect("canon"));
    assert_eq!(
        preview.lines.first().map(String::as_str),
        Some("hello preview")
    );

    app.files = None;
    app.pick_folder_with(&FakeDialog {
        folder: None,
        file: None,
    });
    assert_eq!(
        app.files.as_ref().map(|panel| panel.mode),
        Some(FilesMode::PickFolder)
    );
    app.files = None;
    app.pick_file_with(&FakeDialog {
        folder: None,
        file: None,
    });
    assert_eq!(
        app.files.as_ref().map(|panel| panel.mode),
        Some(FilesMode::PickFile)
    );
}
