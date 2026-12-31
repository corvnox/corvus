// SPDX-License-Identifier: GPL-3.0-or-later

//! Event-loop construction and Corvus entry point.

use winit::event_loop::EventLoop;

use crate::app::{AppOptions, CorvusApp};
use crate::error::CorvusError;

use super::application::Application;

/// Runs Corvus until the window closes or smoke mode finishes.
pub fn run(options: AppOptions) -> Result<(), CorvusError> {
    let app = CorvusApp::new(&options)?;
    let event_loop = EventLoop::new().map_err(|error| CorvusError::Window(error.to_string()))?;
    let display = event_loop.owned_display_handle();
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
        Box::new(display),
    ));
    let mut application = Application::new(app, instance);
    event_loop
        .run_app(&mut application)
        .map_err(|error| CorvusError::Window(error.to_string()))?;
    if let Some(error) = application.take_failure() {
        return Err(error);
    }
    Ok(())
}
