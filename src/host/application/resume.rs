// SPDX-License-Identifier: GPL-3.0-or-later

//! Window and GPU presenter startup for the Corvus host.

use std::sync::Arc;

use winit::dpi::LogicalSize;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::Window;

use window::gpu::GpuPresenter;

use crate::error::CorvusError;

use super::state::Application;

impl Application {
    pub(super) fn start(&mut self, event_loop: &ActiveEventLoop) -> Result<(), CorvusError> {
        let attributes = Window::default_attributes()
            .with_title("Corvus")
            .with_inner_size(LogicalSize::new(
                self.app.size.0 as f64,
                self.app.size.1 as f64,
            ))
            .with_min_inner_size(LogicalSize::new(640.0, 420.0));
        let window = event_loop
            .create_window(attributes)
            .map_err(|error| CorvusError::Window(error.to_string()))?;
        let window = Arc::new(window);
        let size = window.inner_size();
        self.app.set_scale(window.scale_factor());
        self.app.size = (size.width.max(1), size.height.max(1));
        let gpu = GpuPresenter::new(
            Arc::clone(&window),
            &self.instance,
            size.width.max(1),
            size.height.max(1),
        )
        .map_err(|error| CorvusError::Render(error.to_string()))?;
        self.window = Some(window);
        self.gpu = Some(gpu);
        event_loop.set_control_flow(ControlFlow::Wait);
        Ok(())
    }
}
