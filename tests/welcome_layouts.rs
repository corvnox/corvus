// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::i18n::{Language, keys, text};
use support::{Sandbox, paint_hit, smoke_app_at};

#[test]
fn welcome_shows_actions_recents_cheatsheet_and_activates() {
    let (_sandbox, mut app) = smoke_app_at("welcome", 1280, 800);
    app.open_welcome();
    let view = app.build_chrome_model(1280, 800).welcome.is_some();
    assert!(view);
    let model = app.build_chrome_model(1280, 800);
    let welcome = model.welcome.as_ref().expect("welcome view");
    assert_eq!(
        welcome.title,
        text(Language::En, keys::manager::WELCOME_TITLE)
    );
    assert!(welcome.rows.len() >= 8);
    assert!(!welcome.cheatsheet.is_empty());
    assert!(welcome.ssh_missing.is_some());
    paint_hit(&mut app);
    assert!(app.hit.welcome_panel.is_some());
    assert!(!app.hit.welcome_rows.is_empty());

    app.welcome_move(10);
    paint_hit(&mut app);
    app.welcome_activate_selected();
    assert!(app.welcome.is_none());
}

#[test]
fn first_run_opens_welcome_and_existing_state_skips_it() {
    let sandbox = Sandbox::new("welcome-first-run");
    let state_path = sandbox.path("state.toml");
    let mut app = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(sandbox.path("config.toml")),
        state: Some(state_path.clone()),
        open_dir: None,
    })
    .expect("app");
    assert!(app.welcome.is_some());
    app.persist();
    drop(app);
    let app2 = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(sandbox.path("config.toml")),
        state: Some(state_path),
        open_dir: None,
    })
    .expect("app2");
    assert!(app2.welcome.is_none());
}
