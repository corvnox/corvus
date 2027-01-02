// SPDX-License-Identifier: GPL-3.0-or-later

//! Focus index ranges for theme panel tokens, numerics, ANSI and options.

use crate::config::TOKEN_NAMES;

/// Number of 39 chrome tokens.
pub const TOKEN_COUNT: usize = TOKEN_NAMES.len();
/// Number of numeric theme controls.
pub const NUMERIC_COUNT: usize = 4;
/// First numeric focus index.
pub const NUMERIC_START: usize = TOKEN_COUNT;
/// Number of ANSI colors.
pub const ANSI_COUNT: usize = 16;
/// First ANSI focus index.
pub const ANSI_START: usize = NUMERIC_START + NUMERIC_COUNT;
/// Number of theme option rows.
pub const OPTION_COUNT: usize = 5;
/// First option focus index.
pub const OPTION_START: usize = ANSI_START + ANSI_COUNT;
/// Total focusable theme panel controls.
pub const TOTAL_FOCUS: usize = OPTION_START + OPTION_COUNT;
