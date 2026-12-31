// SPDX-License-Identifier: GPL-3.0-or-later

//! Left-press entry point: right click, overlays, chrome and terminal forwarding.

use winit::event::MouseButton;
use winit::keyboard::ModifiersState;

use super::super::super::state::CorvusApp;
use super::chrome::handle_chrome_press;
use super::overlay::handle_overlay_press;
use super::terminal::{pane_at, send_terminal_mouse};

/// Handles a mouse button press at physical `(x, y)`.
pub fn on_mouse_press(
    app: &mut CorvusApp,
    x: f64,
    y: f64,
    button: MouseButton,
    mods: ModifiersState,
) {
    app.modifiers = mods;
    app.pointer = (x, y);
    app.chrome_drag = None;
    app.pending_click = None;
    let xi = x as i32;
    let yi = y as i32;
    if button == MouseButton::Right {
        if app.modal.is_some() {
            return;
        }
        app.palette = None;
        app.open_context_at(xi, yi);
        return;
    }
    if button != MouseButton::Left {
        if let Some(pane) = pane_at(app, xi, yi) {
            send_terminal_mouse(app, pane, winit::event::ElementState::Pressed, button, mods);
        }
        return;
    }
    if handle_overlay_press(app, xi, yi) {
        return;
    }
    if handle_chrome_press(app, xi, yi) {
        return;
    }
    if let Some(pane) = pane_at(app, xi, yi) {
        app.sidebar.keyboard_focused = false;
        if let Some(tab) = app.workspace.tab_of_pane(pane) {
            app.focus_pane(tab, pane);
        }
        send_terminal_mouse(app, pane, winit::event::ElementState::Pressed, button, mods);
    }
}
