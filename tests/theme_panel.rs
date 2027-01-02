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
fn theme_panel_numeric_presets_groups_preview_and_save() {
    let (sandbox, mut app) = app_with_config("theme-panel", "");
    app.open_theme_modal();
    let model = paint_model(&mut app);
    let ModalView::Theme(view) = model.modal.as_ref().expect("theme modal") else {
        panic!("expected theme view");
    };
    assert_eq!(view.groups.len(), 6);
    assert_eq!(view.tokens.len(), 39);
    assert_eq!(view.numeric.len(), 4);
    assert_eq!(view.contrast.len(), 3);
    assert!(view.contrast.iter().all(|(_, _, ok)| *ok));
    assert!(
        app.hit
            .modal
            .iter()
            .any(|(_, hit)| matches!(hit, ModalHit::ThemeNumericInc(0)))
    );
    app.modal_hit(ModalHit::ThemeNumericDec(0));
    let model = paint_model(&mut app);
    assert!(model.theme.preset_name == "berlin");
    app.modal_hit(ModalHit::ThemePreset(ThemePreset::Nord));
    let model = paint_model(&mut app);
    assert_eq!(model.theme.preset_name, "nord");
    if let Some(ModalView::Theme(view)) = &model.modal {
        assert!(
            view.presets
                .iter()
                .any(|(p, selected)| *p == ThemePreset::Nord && *selected)
        );
        assert!(view.contrast.iter().all(|(_, _, ok)| *ok));
    }
    app.modal_hit(ModalHit::ThemeGroup(0));
    let model = paint_model(&mut app);
    if let Some(ModalView::Theme(view)) = &model.modal {
        assert!(view.collapsed[0]);
    }
    app.modal_hit(ModalHit::ThemeRevert);
    let model = paint_model(&mut app);
    assert_eq!(model.theme.preset_name, "berlin");
    app.modal_hit(ModalHit::ThemeSave);
    assert!(app.modal.is_none());
    let saved: corvus::config::CorvusConfig =
        toml::from_str(&std::fs::read_to_string(sandbox.path("config.toml")).expect("saved"))
            .expect("toml");
    assert_eq!(saved.theme.preset, ThemePreset::Berlin);
}
