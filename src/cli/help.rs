// SPDX-License-Identifier: GPL-3.0-or-later

//! Help and version output for the Corvus command line.

use super::options::CliOptions;

impl CliOptions {
    /// Help text.
    #[must_use]
    pub const fn help() -> &'static str {
        "corvus - Corvnox terminal session manager\n\n\
Usage: corvus [--smoke] [--config <path>] [--state <path>] [--open <dir>]\n\n\
Options:\n  \
--smoke            Render painted smoke frames, verify and exit\n  \
--config <path>    Use this Corvus config TOML file\n  \
--state <path>     Use this Corvus state TOML file\n  \
--open <dir>       Open a local folder as a new tab at startup\n  \
-h, --help         Print this help\n  \
-V, --version      Print version\n"
    }

    /// Version text.
    #[must_use]
    pub fn version() -> String {
        format!("corvus {}\n", env!("CARGO_PKG_VERSION"))
    }
}
