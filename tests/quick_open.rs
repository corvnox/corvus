// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{PaletteKind, PaletteState};
use corvus::model::palette::{PaletteAction, fuzzy_match};
use support::smoke_app_at;

#[test]
fn fuzzy_matcher_scores_prefixes_above_scattered_matches() {
    let strong = fuzzy_match("te", "Terminal Settings").expect("strong");
    let weak = fuzzy_match("te", "Toggle Sidebar").expect("weak");
    assert!(strong.score > weak.score);
    assert_eq!(strong.positions.first().copied(), Some(0));
    assert!(fuzzy_match("zzz", "Terminal Settings").is_none());
    assert!(fuzzy_match("", "anything").is_some());
    assert!(fuzzy_match(&"a".repeat(80), &"a".repeat(80)).is_none());
}

#[test]
fn quick_open_lists_state_sections_and_filters_fuzzily() {
    let (_sandbox, mut app) = smoke_app_at("quick-open", 1280, 800);
    app.chrome_drag = None;
    app.open_quick_open();
    assert_eq!(
        app.palette.as_ref().map(|p| p.kind),
        Some(PaletteKind::QuickOpen)
    );
    let all = app.palette_results();
    assert!(all.iter().any(|e| e.id.starts_with("ws:")));
    assert!(all.iter().any(|e| e.id.starts_with("tab:")));
    assert!(all.iter().any(|e| e.id.starts_with("cmd:")));
    if let Some(state) = app.palette.as_mut() {
        state.query.push_str("toggle sidebar");
    }
    let filtered = app.palette_results();
    assert!(!filtered.is_empty());
    assert!(
        filtered[0].title.to_ascii_lowercase().contains("sidebar")
            || filtered[0]
                .description
                .to_ascii_lowercase()
                .contains("sidebar")
    );
    assert!(!filtered[0].highlight.is_empty());
}

#[test]
fn palette_disables_contextual_commands_with_visible_reason() {
    let (_sandbox, mut app) = smoke_app_at("quick-open-disabled", 1280, 800);
    app.clear_text_overlays();
    app.palette = Some(PaletteState::new());
    let results = app.palette_results();
    let copy = results
        .iter()
        .find(|entry| entry.id == "cmd:CopySelection")
        .expect("copy entry");
    assert!(!copy.enabled);
    assert!(!copy.description.is_empty());
    let pane = app.workspace.active().expect("tab").active_pane;
    let state = app.pane_text_mut(pane);
    state.selection.begin(corvnox_types::CellPos::new(0, 0));
    state.selection.update(corvnox_types::CellPos::new(0, 1));
    state.selection.finish();
    let results = app.palette_results();
    let copy = results
        .iter()
        .find(|entry| entry.id == "cmd:CopySelection")
        .expect("copy entry");
    assert!(copy.enabled);
}

#[test]
fn quick_open_executes_selection_and_boosts_recents() {
    let (_sandbox, mut app) = smoke_app_at("quick-open-exec", 1280, 800);
    app.chrome_drag = None;
    app.palette = Some(PaletteState::new());
    if let Some(state) = app.palette.as_mut() {
        state.query.push_str("toggle sidebar");
    }
    let before = app.sidebar.visible;
    app.palette_execute_selected();
    assert_ne!(app.sidebar.visible, before);
    assert!(app.palette.is_none());
    assert!(
        app.recent_actions
            .first()
            .is_some_and(|id| id == "cmd:ToggleSidebar")
    );
    app.open_quick_open();
    let listed = app.palette_results();
    assert!(matches!(
        listed.first().map(|entry| &entry.action),
        Some(PaletteAction::Command(
            corvus::model::palette::CommandAction::ToggleSidebar
        ))
    ));
}
