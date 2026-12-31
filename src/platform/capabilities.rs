// SPDX-License-Identifier: GPL-3.0-or-later

//! Static host capability matrix for Linux, Windows and macOS parity tests.

use super::HostKind;

/// Per-host capabilities used by the shared UI and host adapters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HostCapabilities {
    /// Target host kind.
    pub host: HostKind,
    /// Preferred UI font family token.
    pub ui_font: &'static str,
    /// Preferred monospace terminal font token.
    pub mono_font: &'static str,
    /// Whether Snap Layouts/caption safe-area handling exists.
    pub snap_layouts: bool,
    /// Whether traffic-light safe area handling exists.
    pub traffic_lights: bool,
    /// Whether native DnD and clipboard are available through the host.
    pub native_dnd_clipboard: bool,
    /// Whether per-monitor fractional DPI scaling is expected.
    pub fractional_dpi: bool,
    /// Default titlebar safe-area inset in logical pixels.
    pub titlebar_inset: u32,
}

/// Returns the capability matrix for `host`.
#[must_use]
pub const fn for_host(host: HostKind) -> HostCapabilities {
    match host {
        HostKind::Linux => HostCapabilities {
            host,
            ui_font: "system-ui",
            mono_font: "monospace",
            snap_layouts: false,
            traffic_lights: false,
            native_dnd_clipboard: true,
            fractional_dpi: true,
            titlebar_inset: 0,
        },
        HostKind::Windows => HostCapabilities {
            host,
            ui_font: "Segoe UI Variable",
            mono_font: "Cascadia Mono",
            snap_layouts: true,
            traffic_lights: false,
            native_dnd_clipboard: true,
            fractional_dpi: true,
            titlebar_inset: 32,
        },
        HostKind::Macos => HostCapabilities {
            host,
            ui_font: "SF Pro",
            mono_font: "Menlo",
            snap_layouts: false,
            traffic_lights: true,
            native_dnd_clipboard: true,
            fractional_dpi: true,
            titlebar_inset: 78,
        },
    }
}
