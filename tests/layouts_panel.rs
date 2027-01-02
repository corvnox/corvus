// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use support::{paint_hit, smoke_app_at};

#[test]
fn layout_manager_preview_save_rename_duplicate_default_delete_apply() {
    let (_sandbox, mut app) = smoke_app_at("layouts-panel", 1280, 800);
    let workspace = app.workspace.active_space.expect("workspace");
    assert!(app.save_workspace_layout(workspace, "Alpha"));
    assert!(app.save_workspace_layout(workspace, "Beta"));
    app.open_layouts_panel();
    paint_hit(&mut app);
    assert!(!app.hit.layouts_rows.is_empty());
    let model = app.build_chrome_model(1280, 800);
    let view = model.layouts.as_ref().expect("layouts view");
    assert!(view.rows[0].detail.contains("panes"));

    app.layouts_start_save();
    app.layouts_edit_backspace();
    app.layouts_edit_push('3');
    app.layouts_edit_commit();
    assert!(
        app.layouts
            .iter()
            .any(|layout| layout.name == "Layout 3" || layout.name == "Beta")
    );

    app.open_layouts_panel();
    app.layouts_start_rename();
    for _ in 0..5 {
        app.layouts_edit_backspace();
    }
    for ch in "Gamma".chars() {
        app.layouts_edit_push(ch);
    }
    app.layouts_edit_commit();
    let names: Vec<_> = app
        .layouts
        .iter()
        .map(|layout| layout.name.clone())
        .collect();
    assert!(
        names.iter().any(|name| name.starts_with("Gamma")),
        "names={names:?}"
    );

    let before = app.layouts.len();
    app.open_layouts_panel();
    app.layouts_duplicate_selected();
    assert_eq!(app.layouts.len(), before + 1);
    app.layouts_toggle_default();
    assert!(app.default_layout.is_some());
    app.layouts_delete_selected();
    assert_eq!(app.layouts.len(), before);

    app.open_layouts_panel();
    app.layouts_move(-10);
    app.layouts_activate_selected();
    assert!(app.layouts_panel.is_none());
    assert!(app.notice.is_some());
}
