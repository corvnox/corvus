// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel CoreEvent sanitization into pump outcomes.

use corvnox_kernel::CoreEvent;

use crate::model::sanitize::sanitize_text;

use super::outcome::PumpOutcome;

pub(super) fn apply_event(outcome: &mut PumpOutcome, event: CoreEvent) {
    match event {
        CoreEvent::Bell => outcome.attention = true,
        CoreEvent::TitleChanged(raw) => {
            if let Some(clean) = sanitize_text(&raw, 64) {
                outcome.title = Some(clean);
            }
        }
        CoreEvent::CwdChanged(raw) => {
            if let Some(clean) = sanitize_text(&raw, 200) {
                outcome.cwd = Some(clean);
            }
        }
        CoreEvent::Notification(raw) => {
            let _ = sanitize_text(&raw, 160);
            outcome.attention = true;
        }
        CoreEvent::Progress { state, percent } => {
            outcome.progress = Some((state, percent));
        }
        _ => {}
    }
}
