// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use support::{paint_hit, smoke_app_painted as make_app};

#[test]
fn interactive_targets_meet_minimum_size() {
    let (_sandbox, mut app) = make_app("a11y-targets");
    let scale = app.scale as f32;
    let min = (24.0 * scale).floor() as u32;
    for hit in &app.hit.workspaces {
        assert!(hit.rect.height >= min);
        let close = hit.close.expect("workspace close");
        assert!(close.width >= min && close.height >= min);
    }
    for hit in &app.hit.tabs {
        assert!(hit.rect.height >= min);
        let close = hit.close.expect("tab close");
        assert!(close.width >= min && close.height >= min);
    }
    for hit in [
        app.hit.new_workspace,
        app.hit.new_tab,
        app.hit.sidebar_toggle,
        app.hit.manage_ssh,
        app.hit.sidebar_new_workspace,
        app.hit.sidebar_new_terminal,
        app.hit.sidebar_toggle_all,
        app.hit.quick_open_button,
    ] {
        let rect = hit.expect("control hit");
        assert!(rect.width >= min || rect.height >= min);
        if rect.width < min {
            assert!(matches!(rect.width, 4..=6));
        }
    }
    for (rect, _) in &app.hit.sidebar_items {
        assert!(rect.height >= min);
    }
    app.open_theme_modal();
    paint_hit(&mut app);
    for (rect, _) in &app.hit.modal {
        assert!(rect.height >= min, "modal control too small: {rect:?}");
    }
    app.modal = None;
    app.open_palette();
    paint_hit(&mut app);
    for rect in &app.hit.palette_rows {
        assert!(rect.height >= min && rect.width >= min);
    }
    app.palette = None;
    app.open_context_at(40, 120);
    paint_hit(&mut app);
    assert!(!app.hit.context_rows.is_empty());
    for rect in &app.hit.context_rows {
        assert!(rect.height >= min && rect.width >= min);
    }
}
