// SPDX-License-Identifier: GPL-3.0-or-later

//! Painted app and simulated pointer drag helpers for integration tests.

use corvus::app::{AppOptions, CorvusApp};
use corvus::geometry::Rect;
use corvus::ui::paint::{Painted, paint};
use winit::event::MouseButton;
use winit::keyboard::ModifiersState;

use super::Sandbox;

/// Creates a smoke app with a painted hit map at 1280x800.
pub fn smoke_app_painted(tag: &str) -> (Sandbox, CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config = sandbox.path("missing-config.toml");
    let mut app = CorvusApp::new(&AppOptions {
        smoke: true,
        config: Some(config),
        ..AppOptions::default()
    })
    .expect("app");
    app.palette = None;
    app.files = None;
    app.settings = None;
    app.welcome = None;
    app.layouts_panel = None;
    app.detached = None;
    app.hover = Default::default();
    app.anim.hover_started = std::time::Instant::now();
    app.clear_text_overlays();
    app.size = (1280, 800);
    paint_hit(&mut app);
    (sandbox, app)
}

/// Paints chrome and stores hit map/canvas on the app.
pub fn paint_hit(app: &mut CorvusApp) {
    let model = app.build_chrome_model(1280, 800);
    let Painted { canvas, hit } = paint(&model, &mut app.fonts);
    app.hit = hit;
    app.chrome_canvas = Some(canvas);
}

/// Center point of a rectangle.
pub fn center(rect: Rect) -> (f64, f64) {
    (
        rect.x as f64 + rect.width as f64 / 2.0,
        rect.y as f64 + rect.height as f64 / 2.0,
    )
}

/// Simulates a left-button drag from `from` to `to`.
pub fn drag(app: &mut CorvusApp, from: (f64, f64), to: (f64, f64)) {
    let mods = ModifiersState::empty();
    app.on_mouse_press(from.0, from.1, MouseButton::Left, mods);
    app.on_mouse_move((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
    paint_hit(app);
    app.on_mouse_move(to.0, to.1);
    app.on_mouse_release(to.0, to.1, MouseButton::Left, mods);
    paint_hit(app);
}
