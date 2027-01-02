// SPDX-License-Identifier: GPL-3.0-or-later

//! Host/OS platform adapter boundary (paths, primary modifier, capabilities).

mod appearance;
mod capabilities;
mod dialog;
mod fs;
mod host;
mod material;
mod opacity;
mod open;
mod paths;

pub use appearance::{SystemAppearance, detect_high_contrast, detect_system_appearance};
pub use capabilities::{HostCapabilities, for_host};
pub use dialog::{FileDialog, SystemDialog};
pub use fs::{create_private, is_executable, set_private};
pub use host::{HostKind, host, modifiers_match};
pub use material::{AppliedMaterial, MaterialDecision, MaterialRequest, resolve};
pub use opacity::{
    effective_opacity, effective_opacity_with, reduced_transparency, transparent_request,
};
pub use open::open_with_system;
pub use paths::{config_base, state_base};

#[cfg(test)]
mod tests;
