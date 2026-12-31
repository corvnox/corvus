// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn reduced_motion_is_instant_and_normal_motion_is_short_ease_out() {
    assert_eq!(phase(0.0, 120.0, false), 0.0);
    assert!((phase(60.0, 120.0, false) - 0.875).abs() < 0.01);
    assert_eq!(phase(120.0, 120.0, false), 1.0);
    assert_eq!(phase(0.0, 120.0, true), 1.0);
    assert_eq!(phase(30.0, 120.0, true), 1.0);
    assert_eq!(toggle_phase(false, true, 0.0, true), 1.0);
    assert_eq!(toggle_phase(false, true, 0.0, false), 0.0);
    assert_eq!(toggle_phase(true, false, 200.0, false), 0.0);
    assert!(reduced(true, true));
    assert!(!reduced(true, false));
    const {
        assert!(HOVER_MS >= 120.0 && HOVER_MS <= 160.0);
    }
    const {
        assert!(OVERLAY_MS >= 120.0 && OVERLAY_MS <= 160.0);
    }
    const {
        assert!(CHEVRON_MS >= 120.0 && CHEVRON_MS <= 160.0);
    }
    const {
        assert!(FEEDBACK_MS >= 120.0 && FEEDBACK_MS <= 160.0);
    }
}
