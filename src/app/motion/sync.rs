// SPDX-License-Identifier: GPL-3.0-or-later
//! App motion clock: overlay fade, hover, drag, toast and chevron timing.
use super::super::state::CorvusApp;
use super::super::state::FocusSnapshot;
use crate::model::ids::WorkspaceId;
use crate::ui::motion;
use std::time::Instant;
impl CorvusApp {
    /// Whether reduced motion is active.
    #[must_use]
    pub fn motion_reduced(&self) -> bool {
        motion::reduced(
            self.config.motion.respect_reduced_motion,
            self.config.motion.reduced,
        )
    }
    /// Starts overlay fade animation from now.
    pub fn begin_overlay_motion(&mut self) {
        self.anim.overlay_started = Some(Instant::now());
    }
    /// Records a chevron expand/collapse animation.
    pub fn begin_chevron_motion(&mut self, workspace: WorkspaceId, from: bool, to: bool) {
        if from != to {
            self.anim
                .chevrons
                .insert(workspace, (Instant::now(), from, to));
        }
    }
    /// Updates animation start markers and expires old toasts.
    pub fn sync_motion(&mut self) {
        let now = Instant::now();
        let overlay = self.modal.is_some() || self.palette.is_some() || self.context.is_some();
        if overlay && !self.anim.previous_overlay {
            self.anim.overlay_started = Some(now);
            self.anim.focus_snapshot = Some(FocusSnapshot {
                search_focused: self.search_focused,
                sidebar_focused: self.sidebar.keyboard_focused,
                sidebar_focus: self.sidebar.focus.clone(),
            });
            self.search_focused = false;
            self.sidebar.keyboard_focused = false;
        } else if !overlay {
            self.anim.overlay_started = None;
            if let Some(snapshot) = self.anim.focus_snapshot.take() {
                self.search_focused = snapshot.search_focused;
                self.sidebar.keyboard_focused = snapshot.sidebar_focused;
                self.sidebar.focus = snapshot.sidebar_focus;
                self.dirty = true;
            }
        }
        self.anim.previous_overlay = overlay;
        let current_notice = self.notice.clone().unwrap_or_default();
        if current_notice != self.anim.notice_cached {
            self.anim.notice_cached = current_notice.clone();
            self.anim.notice_started = Some(now);
            if !current_notice.is_empty() {
                self.anim
                    .notice_history
                    .retain(|item| item != &current_notice);
                self.anim.notice_history.push(current_notice);
                if self.anim.notice_history.len() > 3 {
                    self.anim.notice_history.remove(0);
                }
            }
        }
        if self.notice.is_some()
            && self
                .anim
                .notice_started
                .is_some_and(|start| now.duration_since(start).as_secs_f32() > 5.0)
        {
            self.notice = None;
            self.anim.notice_cached.clear();
            self.anim.notice_started = None;
            self.dirty = true;
        }
        let dragging = self.chrome_drag.as_ref().is_some_and(|drag| drag.active);
        if dragging && self.anim.drag_started.is_none() {
            self.anim.drag_started = Some(now);
        } else if !dragging {
            self.anim.drag_started = None;
        }
    }
}
