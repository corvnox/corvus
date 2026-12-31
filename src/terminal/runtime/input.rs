// SPDX-License-Identifier: GPL-3.0-or-later

//! Input forwarding from host key/mouse/paste/IME/focus to the live PTY.

use corvnox_input::{KeyEvent, MouseEvent};

use crate::error::CorvusError;

use super::model::PaneRuntime;

impl PaneRuntime {
    /// Forwards an encoded key event to the live PTY.
    pub fn send_key(&mut self, event: &KeyEvent) -> Result<(), CorvusError> {
        if let Some(session) = &mut self.session {
            session
                .send_key(event)
                .map_err(|error| CorvusError::Session(error.to_string()))?;
            self.surface_dirty = true;
        }
        Ok(())
    }

    /// Forwards a mouse event to the live PTY.
    pub fn send_mouse(&mut self, event: &MouseEvent) -> Result<bool, CorvusError> {
        let Some(session) = &mut self.session else {
            return Ok(false);
        };
        let handled = session
            .send_mouse(event)
            .map_err(|error| CorvusError::Session(error.to_string()))?;
        if handled {
            self.surface_dirty = true;
        }
        Ok(handled)
    }

    /// Pastes text into the live PTY with encoder bracketed-paste support.
    pub fn send_paste(&mut self, text: &str) -> Result<(), CorvusError> {
        if let Some(session) = &mut self.session {
            session
                .send_paste(text)
                .map_err(|error| CorvusError::Session(error.to_string()))?;
            self.surface_dirty = true;
        }
        Ok(())
    }

    /// Sends committed IME text.
    pub fn send_ime(&mut self, text: &str) -> Result<(), CorvusError> {
        if let Some(session) = &mut self.session {
            session
                .send_ime_commit(text)
                .map_err(|error| CorvusError::Session(error.to_string()))?;
            self.surface_dirty = true;
        }
        Ok(())
    }

    /// Sends terminal focus in/out events.
    pub fn send_focus(&mut self, focused: bool) -> Result<(), CorvusError> {
        if let Some(session) = &mut self.session {
            session
                .send_focus(focused)
                .map_err(|error| CorvusError::Session(error.to_string()))?;
        }
        Ok(())
    }
}
