// SPDX-License-Identifier: GPL-3.0-or-later

//! Motion phase computation helpers for the app.

use std::time::Instant;

use crate::model::ids::WorkspaceId;
use crate::ui::model::MotionFrame;
use crate::ui::motion;

use super::super::state::CorvusApp;

impl CorvusApp {
    /// Phase 0..=1 for a workspace chevron.
    #[must_use]
    pub fn chevron_phase(&self, workspace: WorkspaceId, expanded: bool) -> f32 {
        let Some((started, from, to)) = self.anim.chevrons.get(&workspace) else {
            return if expanded { 1.0 } else { 0.0 };
        };
        if *to != expanded {
            return if expanded { 1.0 } else { 0.0 };
        }
        let elapsed = started.elapsed().as_secs_f32() * 1000.0;
        motion::toggle_phase(*from, *to, elapsed, self.motion_reduced())
    }

    /// Computes all motion phases for the current frame.
    #[must_use]
    pub fn motion_frame(&self) -> MotionFrame {
        let now = Instant::now();
        let reduced = self.motion_reduced();
        let elapsed = |start: Option<Instant>| -> f32 {
            start.map_or(1.0, |instant| {
                now.duration_since(instant).as_secs_f32() * 1000.0
            })
        };
        MotionFrame {
            reduced,
            overlay: motion::phase(
                elapsed(self.anim.overlay_started),
                motion::OVERLAY_MS,
                reduced,
            ),
            hover: motion::phase(
                now.duration_since(self.anim.hover_started).as_secs_f32() * 1000.0,
                motion::HOVER_MS,
                reduced,
            ),
            drag: motion::phase(
                elapsed(self.anim.drag_started),
                motion::FEEDBACK_MS,
                reduced,
            ),
            notice: motion::phase(
                elapsed(self.anim.notice_started),
                motion::FEEDBACK_MS,
                reduced,
            ),
        }
    }

    /// Whether any short transition is still running.
    #[must_use]
    pub fn is_animating(&self) -> bool {
        let now = Instant::now();
        let active =
            |start: Instant, ms: f32| now.duration_since(start).as_secs_f32() * 1000.0 < ms;
        self.anim
            .overlay_started
            .is_some_and(|start| active(start, motion::OVERLAY_MS))
            || active(self.anim.hover_started, motion::HOVER_MS)
            || self
                .anim
                .drag_started
                .is_some_and(|start| active(start, motion::FEEDBACK_MS))
            || self
                .anim
                .chevrons
                .values()
                .any(|(start, _, _)| active(*start, motion::CHEVRON_MS))
    }
}
