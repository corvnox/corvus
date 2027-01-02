// SPDX-License-Identifier: GPL-3.0-or-later

//! Fuzzy ranking, recency boosting and keyboard navigation over palette entries.

use crate::app::state::CorvusApp;
use crate::model::palette::fuzzy_match;

use super::command_entries::command_entries;
use super::entries::PaletteEntry;
use super::launcher_entries::launcher_entries;
use super::quick_entries::quick_entries;
use super::state::PaletteKind;

impl CorvusApp {
    /// Ranked palette entries for the current query and mode.
    #[must_use]
    pub fn palette_results(&self) -> Vec<PaletteEntry> {
        let Some(state) = self.palette.as_ref() else {
            return Vec::new();
        };
        let raw = match state.kind {
            PaletteKind::Commands => command_entries(self),
            PaletteKind::QuickOpen => quick_entries(self),
            PaletteKind::Launcher => launcher_entries(self),
        };
        rank_entries(self, &state.query, raw)
    }

    /// Currently selected palette entry, if any.
    #[must_use]
    pub fn palette_selected(&self) -> Option<PaletteEntry> {
        let results = self.palette_results();
        let state = self.palette.as_ref()?;
        let index = state.selected.min(results.len().saturating_sub(1));
        results.get(index).cloned()
    }

    /// Moves the selection by `delta`, skipping disabled entries.
    pub fn palette_move(&mut self, delta: i32) {
        let results = self.palette_results();
        if results.is_empty() {
            return;
        }
        let count = results.len() as i32;
        let current = self
            .palette
            .as_ref()
            .map(|state| state.selected.min(results.len() - 1) as i32)
            .unwrap_or(0);
        let mut next = current;
        for _ in 0..count {
            next = (next + delta).rem_euclid(count);
            if results[next as usize].enabled {
                break;
            }
        }
        if let Some(state) = self.palette.as_mut() {
            state.selected = next as usize;
        }
        self.dirty = true;
    }
}

fn rank_entries(app: &CorvusApp, query: &str, raw: Vec<PaletteEntry>) -> Vec<PaletteEntry> {
    let trimmed = query.trim();
    let mut scored: Vec<(i32, usize, PaletteEntry)> = Vec::new();
    for (index, mut entry) in raw.into_iter().enumerate() {
        let matched = if trimmed.is_empty() {
            Some((0, Vec::new()))
        } else if let Some(found) = fuzzy_match(trimmed, &entry.title) {
            Some((found.score, found.positions))
        } else if let Some(found) = fuzzy_match(trimmed, &entry.description) {
            Some((found.score, Vec::new()))
        } else {
            None
        };
        let Some((mut score, positions)) = matched else {
            continue;
        };
        entry.highlight = positions;
        if let Some(rank) = app.recent_rank(&entry.id) {
            score += 40 - (rank as i32).min(35);
        }
        scored.push((score, index, entry));
    }
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    scored.into_iter().map(|(_, _, entry)| entry).collect()
}
