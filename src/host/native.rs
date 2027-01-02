// SPDX-License-Identifier: GPL-3.0-or-later

//! Safe native host adapters (decorations, window theme, fullscreen).

use winit::dpi::LogicalSize;
use winit::window::{Fullscreen, Theme, Window, WindowAttributes};

use crate::app::CorvusApp;
use crate::platform::{for_host, host};

/// Applies native decoration attributes and host font capability selection.
#[must_use]
pub(super) fn window_attributes(app: &CorvusApp) -> WindowAttributes {
    let capabilities = for_host(host());
    let attributes = Window::default_attributes()
        .with_title("Corvus")
        .with_inner_size(LogicalSize::new(app.size.0 as f64, app.size.1 as f64))
        .with_min_inner_size(LogicalSize::new(640.0, 420.0))
        .with_decorations(true);
    let _ = capabilities.mono_font;
    attributes
}

/// Synchronizes winit fullscreen state with the app toggle.
pub(super) fn sync_fullscreen(window: &Window, app: &CorvusApp) {
    let want = app.fullscreen;
    let current = window.fullscreen().is_some();
    if want != current {
        window.set_fullscreen(want.then(|| Fullscreen::Borderless(None)));
    }
}

/// Synchronizes the native titlebar theme with the resolved palette.
pub(super) fn sync_theme(window: &Window, light: bool, last: &mut Option<bool>) {
    if *last == Some(light) {
        return;
    }
    *last = Some(light);
    window.set_theme(Some(if light { Theme::Light } else { Theme::Dark }));
}
