// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal dialog painting: scrim plus SSH manager, theme, confirm and prompt.

mod close;
mod confirm;
mod dialog_buttons;
mod frame;
mod prompt;
mod ssh;
mod theme;

pub(crate) use frame::paint;
