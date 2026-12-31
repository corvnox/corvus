// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-platform window material resolution with solid fallbacks.

use super::HostKind;

/// Requested window background material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum MaterialRequest {
    Solid,
    Transparent,
    Blur,
    Acrylic,
    Mica,
    Vibrancy,
}

/// Applied material after capability and reduced-transparency checks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum AppliedMaterial {
    Solid,
    Transparent,
    Blur,
    Acrylic,
    Mica,
    Vibrancy,
}

/// Material resolution result including fallback reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MaterialDecision {
    /// Requested material.
    pub requested: MaterialRequest,
    /// Applied material (never unavailable).
    pub applied: AppliedMaterial,
    /// Reason when a fallback occurred.
    pub fallback_reason: Option<&'static str>,
}

/// Resolves a material request for `host`, honoring reduced transparency.
#[must_use]
pub fn resolve(
    host: HostKind,
    requested: MaterialRequest,
    reduced_transparency: bool,
    compositor_blur: bool,
) -> MaterialDecision {
    if requested == MaterialRequest::Solid {
        return MaterialDecision {
            requested,
            applied: AppliedMaterial::Solid,
            fallback_reason: None,
        };
    }
    if reduced_transparency {
        return fallback(requested, "reduced-transparency");
    }
    let applied = match (host, requested) {
        (HostKind::Linux, MaterialRequest::Transparent) => Some(AppliedMaterial::Transparent),
        (HostKind::Linux, MaterialRequest::Blur) if compositor_blur => Some(AppliedMaterial::Blur),
        (HostKind::Linux, MaterialRequest::Blur) => None,
        (HostKind::Windows, MaterialRequest::Mica) => Some(AppliedMaterial::Mica),
        (HostKind::Windows, MaterialRequest::Acrylic | MaterialRequest::Blur) => {
            Some(AppliedMaterial::Acrylic)
        }
        (HostKind::Windows, MaterialRequest::Transparent) => Some(AppliedMaterial::Transparent),
        (HostKind::Macos, MaterialRequest::Vibrancy) => Some(AppliedMaterial::Vibrancy),
        (HostKind::Macos, MaterialRequest::Transparent) => Some(AppliedMaterial::Transparent),
        _ => None,
    };
    match applied {
        Some(applied) => MaterialDecision {
            requested,
            applied,
            fallback_reason: None,
        },
        None => {
            let reason = match (host, requested) {
                (HostKind::Linux, MaterialRequest::Blur) => "compositor-blur-unavailable",
                _ => "material-unsupported",
            };
            fallback(requested, reason)
        }
    }
}

fn fallback(requested: MaterialRequest, reason: &'static str) -> MaterialDecision {
    MaterialDecision {
        requested,
        applied: AppliedMaterial::Solid,
        fallback_reason: Some(reason),
    }
}
