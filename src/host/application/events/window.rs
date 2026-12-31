// SPDX-License-Identifier: GPL-3.0-or-later

//! Matching window events into Corvus app operations.

use winit::event::{ElementState, Ime, MouseScrollDelta, WindowEvent};
use winit::event_loop::ActiveEventLoop;

use super::super::state::Application;

impl Application {
    pub(super) fn handle_window_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => {
                self.app.persist();
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                self.app.note_window_size(size.width, size.height);
                if let Some(gpu) = self.gpu.as_mut() {
                    gpu.resize(size.width.max(1), size.height.max(1));
                }
                self.app.invalidate_surfaces();
                self.app.dirty = true;
            }
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                self.app.set_scale(scale_factor);
                self.app.dirty = true;
            }
            WindowEvent::ModifiersChanged(modifiers) => {
                self.modifiers = modifiers.state();
                self.app.modifiers = self.modifiers;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                self.app.on_key(
                    event.physical_key,
                    &event.logical_key,
                    event.text.as_deref(),
                    event.state,
                    self.modifiers,
                    event.repeat,
                );
            }
            WindowEvent::Ime(Ime::Commit(text)) => self.app.on_ime(&text),
            WindowEvent::CursorMoved { position, .. } => {
                self.app.on_mouse_move(position.x, position.y);
            }
            WindowEvent::MouseInput { state, button, .. } => {
                let (x, y) = self.app.pointer;
                if state == ElementState::Pressed {
                    self.app.on_mouse_press(x, y, button, self.modifiers);
                } else {
                    self.app.on_mouse_release(x, y, button, self.modifiers);
                }
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let lines = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y.round() as i32,
                    MouseScrollDelta::PixelDelta(position) => (position.y / 40.0).round() as i32,
                };
                self.app.on_wheel(lines);
            }
            WindowEvent::Focused(focused) => {
                if !focused {
                    self.app.chrome_drag = None;
                    self.app.pending_click = None;
                }
                self.forward_focus(focused);
            }
            WindowEvent::DroppedFile(path) => {
                self.app.drop_external_path(path, self.app.pointer);
            }
            WindowEvent::RedrawRequested => {
                if let Err(error) = self.render() {
                    self.fail(event_loop, error);
                }
            }
            _ => {}
        }
    }
}
