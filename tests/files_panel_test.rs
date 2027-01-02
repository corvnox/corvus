// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::FilesMode;
use support::{paint_hit, smoke_app_at};

#[test]
fn files_panel_navigates_filter_expands_previews_and_confirms_actions() {
    let (sandbox, mut app) = smoke_app_at("files-panel", 1280, 800);
    let root = sandbox.path("root");
    std::fs::create_dir_all(root.join("dir")).expect("dir");
    std::fs::write(root.join("dir/child.txt"), "child").expect("child");
    std::fs::write(root.join("a.txt"), "alpha text").expect("a");
    app.open_files_panel_root(&root, FilesMode::Browse);
    paint_hit(&mut app);
    let panel = app.files.as_ref().expect("panel");
    let rows = panel.tree.rows("");
    assert_eq!(rows.len(), 2);
    assert!(rows[0].entry.is_dir);
    app.files_activate_selected();
    assert_eq!(app.files.as_ref().expect("panel").tree.rows("").len(), 3);
    app.files_move(1);
    app.files_move(1);
    app.files_activate_selected();
    let preview = app
        .files
        .as_ref()
        .and_then(|panel| panel.preview.as_ref())
        .expect("preview");
    assert_eq!(preview.lines, vec!["alpha text"]);
    app.files_push_filter("zzz");
    assert!(
        app.files
            .as_ref()
            .expect("panel")
            .tree
            .rows("zzz")
            .is_empty()
    );
    app.files_backspace_filter();
    app.files_backspace_filter();
    app.files_backspace_filter();
    app.files_insert_selected();
    assert!(app.modal.is_some());
    assert!(app.files.is_none());
}
