// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::ThemeConfig;

use super::*;

#[test]
fn host_labels_modifiers_and_opacity_fallback() {
    let kind = host();
    assert!(matches!(
        kind,
        HostKind::Linux | HostKind::Windows | HostKind::Macos
    ));
    assert!(!kind.primary_label().is_empty());
    assert!(HostKind::Macos.primary_is_cmd());
    assert!(!HostKind::Linux.primary_is_cmd());
    let ctrl = !kind.primary_is_cmd();
    assert!(modifiers_match(true, false, ctrl, false, !ctrl));
    assert!(!modifiers_match(true, true, ctrl, false, !ctrl));
    let theme = ResolvedTheme::resolve(&ThemeConfig::default());
    assert_eq!(effective_opacity(theme), 1.0);
    assert!(!transparent_request(theme));
    assert!(config_base().is_ok());
    assert!(state_base().is_ok());
}
