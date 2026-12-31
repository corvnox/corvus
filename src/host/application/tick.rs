// SPDX-License-Identifier: GPL-3.0-or-later

//! Event-loop tick: pump terminals, schedule redraws and persist on exit.

use std::time::{Duration, Instant};

use winit::event_loop::{ActiveEventLoop, ControlFlow};

use crate::error::CorvusError;

use super::state::Application;

impl Application {
    pub(super) fn tick(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            return;
        }
        self.app.pump_all();
        if self.app.smoke
            && !self.app.smoke_reported
            && self.app.started.elapsed() > Duration::from_secs(20)
        {
            self.fail(
                event_loop,
                CorvusError::Session(String::from("corvus smoke timed out")),
            );
            return;
        }
        if (self.app.dirty
            || self.app.frames < 2
            || self.app.cursor_anim_active()
            || self.app.is_animating())
            && let Some(window) = &self.window
        {
            window.request_redraw();
        }
        if self.app.should_exit || (self.app.smoke && self.app.smoke_reported) {
            self.app.persist();
            event_loop.exit();
            return;
        }
        let wait = if self.app.cursor_anim_active() {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(16)
        };
        event_loop.set_control_flow(ControlFlow::WaitUntil(Instant::now() + wait));
    }
}
