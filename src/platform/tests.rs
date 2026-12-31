// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::ThemeConfig;
use crate::theme::ResolvedTheme;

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

#[test]
fn material_resolution_matrix_has_safe_fallbacks() {
    use super::{AppliedMaterial, HostKind, MaterialRequest, resolve};
    let mica = resolve(HostKind::Windows, MaterialRequest::Mica, false, false);
    assert_eq!(mica.applied, AppliedMaterial::Mica);
    assert!(mica.fallback_reason.is_none());
    let acrylic = resolve(HostKind::Windows, MaterialRequest::Blur, false, false);
    assert_eq!(acrylic.applied, AppliedMaterial::Acrylic);
    let vib = resolve(HostKind::Macos, MaterialRequest::Vibrancy, false, false);
    assert_eq!(vib.applied, AppliedMaterial::Vibrancy);
    let reduced = resolve(HostKind::Windows, MaterialRequest::Mica, true, false);
    assert_eq!(reduced.applied, AppliedMaterial::Solid);
    assert_eq!(reduced.fallback_reason, Some("reduced-transparency"));
    let linux_blur = resolve(HostKind::Linux, MaterialRequest::Blur, false, false);
    assert_eq!(linux_blur.applied, AppliedMaterial::Solid);
    assert_eq!(
        linux_blur.fallback_reason,
        Some("compositor-blur-unavailable")
    );
    let linux_blur_ok = resolve(HostKind::Linux, MaterialRequest::Blur, false, true);
    assert_eq!(linux_blur_ok.applied, AppliedMaterial::Blur);
    let unsupported = resolve(HostKind::Macos, MaterialRequest::Mica, false, false);
    assert_eq!(unsupported.applied, AppliedMaterial::Solid);
    assert_eq!(unsupported.fallback_reason, Some("material-unsupported"));
}

#[test]
fn host_capability_and_reduced_opacity_contract() {
    use super::{AppliedMaterial, MaterialRequest, effective_opacity_with, for_host, resolve};
    for kind in [HostKind::Linux, HostKind::Windows, HostKind::Macos] {
        let caps = for_host(kind);
        assert_eq!(caps.host, kind);
        assert!(caps.native_dnd_clipboard);
        assert!(!caps.ui_font.is_empty());
        assert!(!caps.mono_font.is_empty());
        let solid = resolve(kind, MaterialRequest::Solid, true, false);
        assert_eq!(solid.applied, AppliedMaterial::Solid);
    }
    assert!(for_host(HostKind::Windows).snap_layouts);
    assert!(for_host(HostKind::Macos).traffic_lights);
    let theme = ResolvedTheme::resolve(&crate::config::ThemeConfig::default());
    assert_eq!(effective_opacity_with(theme, false), 1.0);
    assert_eq!(effective_opacity_with(theme, true), 1.0);
}
