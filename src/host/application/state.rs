// SPDX-License-Identifier: GPL-3.0-or-later

//! Host application state: window, GPU presenter and failure slot.

use std::sync::Arc;

use winit::event_loop::ActiveEventLoop;
use winit::keyboard::ModifiersState;
use winit::window::{Window, WindowId};

use window::gpu::GpuPresenter;

use crate::app::CorvusApp;
use crate::error::CorvusError;

/// Owns the winit window, GPU presenter and Corvus app state.
pub struct Application {
    pub(super) app: CorvusApp,
    pub(super) instance: wgpu::Instance,
    pub(super) window: Option<Arc<Window>>,
    pub(super) gpu: Option<GpuPresenter>,
    pub(super) modifiers: ModifiersState,
    pub(super) failure: Option<CorvusError>,
    pub(super) cursor: Option<winit::window::CursorIcon>,
    pub(super) theme_is_light: Option<bool>,
    pub(super) wheel_remainder: f64,
    pub(super) a11y: crate::app::A11yBridge,
}

impl Application {
    /// Creates the application with a constructed app and shared wgpu instance.
    #[must_use]
    pub fn new(app: CorvusApp, instance: wgpu::Instance) -> Self {
        Self {
            app,
            instance,
            window: None,
            gpu: None,
            modifiers: ModifiersState::empty(),
            failure: None,
            cursor: None,
            theme_is_light: None,
            wheel_remainder: 0.0,
            a11y: crate::app::A11yBridge::default(),
        }
    }

    /// Records a fatal error so the event loop exits with failure.
    pub(super) fn fail(&mut self, event_loop: &ActiveEventLoop, error: CorvusError) {
        self.failure = Some(error);
        event_loop.exit();
    }

    /// Takes the recorded failure, if any.
    pub fn take_failure(&mut self) -> Option<CorvusError> {
        self.failure.take()
    }

    pub(super) fn is_active_window(&self, id: WindowId) -> bool {
        self.window.as_ref().is_some_and(|window| window.id() == id)
    }

    /// Sends focus in/out to the active terminal pane.
    pub(super) fn forward_focus(&mut self, focused: bool) {
        let Some(pane) = self.app.workspace.active().map(|tab| tab.active_pane) else {
            return;
        };
        if let Some(runtime) = self.app.runtimes.get_mut(&pane) {
            let _ = runtime.send_focus(focused);
        }
    }
}
