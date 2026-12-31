// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-language catalog groups (each language is an independent catalog set).

mod en_1;
mod en_2;
mod en_3;
mod en_4;
mod es_1;
mod es_2;
mod es_3;
mod es_4;
mod es_5;
mod table;

#[cfg(test)]
pub(super) use table::entries;
pub(super) use table::find;
