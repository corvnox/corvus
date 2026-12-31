// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::theme::ThemePreset;
use corvus::ui::hit::ModalHit;
use corvus::ui::model::ModalView;
use corvus::ui::paint::{Painted, paint};
use support::Sandbox;
fn app_with_config(tag: &str, config_text: &str) -> (Sandbox, CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config_path = sandbox.path("config.toml");
    if !config_text.is_empty() {
        std::fs::write(&config_path, config_text).expect("config");
    }
    let app = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(config_path),
        state: Some(sandbox.path("state.toml")),
        open_dir: None,
    })
    .expect("app");
    (sandbox, app)
}
fn paint_model(app: &mut CorvusApp) -> corvus::ui::model::ChromeModel {
    let model = app.build_chrome_model(1280, 800);
    let Painted { canvas, hit } = paint(&model, &mut app.fonts);
    app.hit = hit;
    app.chrome_canvas = Some(canvas);
    model
}
#[test]
fn theme_panel_import_export_bounded_and_accents() {
    let (sandbox, mut app) = app_with_config("theme-files", "");
    app.open_theme_modal();
    app.modal_hit(ModalHit::ThemePreset(ThemePreset::Dracula));
    app.modal_hit(ModalHit::ThemeExport);
    let theme_file = sandbox.path("corvus-theme.toml");
    assert!(theme_file.exists());
    let exported = std::fs::read_to_string(&theme_file).expect("exported");
    assert!(exported.contains("dracula"));
    app.modal_hit(ModalHit::ThemePreset(ThemePreset::Berlin));
    app.modal_hit(ModalHit::ThemeImport);
    let model = paint_model(&mut app);
    assert_eq!(model.theme.preset_name, "dracula");
    std::fs::write(&theme_file, "unknown_field = 1\n").expect("bad theme");
    app.modal_hit(ModalHit::ThemeImport);
    let model = paint_model(&mut app);
    assert_eq!(model.theme.preset_name, "dracula");
    if let Some(ModalView::Theme(view)) = &model.modal {
        assert!(view.error.is_some());
    }
    let workspace = app.workspace.spaces[0].id;
    assert!(!app.set_workspace_accent(workspace, "red"));
    assert!(app.set_workspace_accent(workspace, "#7aa2f7"));
    assert_eq!(
        app.workspace
            .space(workspace)
            .and_then(|s| s.accent.clone()),
        Some(String::from("#7aa2f7"))
    );
    assert!(app.set_workspace_accent(workspace, ""));
    assert!(
        app.workspace
            .space(workspace)
            .and_then(|s| s.accent.clone())
            .is_none()
    );
}
