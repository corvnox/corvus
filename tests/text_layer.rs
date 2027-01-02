// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::thread;
use std::time::Duration;

use corvus::model::PaneSpec;
use corvus::ssh::SshStore;
use corvus::terminal::{PaneRuntime, SpawnContext, spawn_for};
use corvus::theme::ResolvedTheme;
use support::Sandbox;
use window::ui::{SearchDirection, SearchOption, SearchState, Selection};
use window::workspace::copy_mode::{CopyKey, CopyMode, CopyOutcome};

fn runtime_with_output(tag: &str) -> (Sandbox, PaneRuntime) {
    let sandbox = Sandbox::new(tag);
    let store = SshStore::from_dir(sandbox.root());
    let spec = PaneSpec::local(Some(sandbox.root().to_path_buf()));
    let context = SpawnContext {
        profiles: &[],
        ssh: &store,
        colors: ResolvedTheme::berlin().terminal_colors(),
        scrollback_lines: 2_000,
    };
    let session = spawn_for(&spec, 60, 10, &context).expect("spawn shell");
    let mut runtime = PaneRuntime::live(session, 60, 10, Some(sandbox.root().to_path_buf()));
    let _ = runtime.send_paste("printf 'alpha beta gamma\\nsecond beta line\\n'\n");
    for _ in 0..400 {
        let _ = runtime.pump();
        let has = runtime
            .session
            .as_ref()
            .is_some_and(|s| (0..10).any(|r| s.pane().screen().row_text(r).contains("beta")));
        if has {
            break;
        }
        thread::sleep(Duration::from_millis(5));
    }
    (sandbox, runtime)
}

#[test]
fn selection_extracts_cells_and_double_click_word_bounds() {
    let (_sandbox, runtime) = runtime_with_output("text-selection");
    let row = (0..10)
        .find(|r| {
            runtime
                .session
                .as_ref()
                .is_some_and(|s| s.pane().screen().row_text(*r).contains("beta"))
        })
        .expect("beta row");
    let text_row = runtime
        .session
        .as_ref()
        .unwrap()
        .pane()
        .screen()
        .row_text(row);
    let col = text_row.find("beta").expect("col") as u16;
    let (start, end) = runtime.word_bounds(row as u16, col + 1).expect("bounds");
    assert_eq!(&text_row[start as usize..=end as usize], "beta");
    let mut selection = Selection::new();
    selection.begin(corvnox_types::CellPos::new(row, start as usize));
    selection.update(corvnox_types::CellPos::new(row, end as usize));
    selection.finish();
    let text = runtime.selection_text(&selection).expect("text");
    assert!(text.contains("beta"), "got {text:?}");
}

#[test]
fn search_navigates_matches_and_copy_mode_returns_selection() {
    let (_sandbox, mut runtime) = runtime_with_output("text-search");
    let mut search = SearchState::default();
    assert!(search.append("beta"));
    assert!(runtime.search_navigate(&mut search, SearchDirection::Older));
    assert!(search.counts().is_some_and(|(_, total)| total >= 2));
    assert!(!runtime.search_highlights(&search).is_empty());
    search.toggle(SearchOption::WholeWord);
    assert!(runtime.search_navigate(&mut search, SearchDirection::Newer));

    let mut mode = CopyMode::default();
    mode.enter(60, 10);
    let outcome = mode.handle(CopyKey::ToggleExtend, 1);
    assert_eq!(outcome, CopyOutcome::Handled);
    let outcome = mode.handle(CopyKey::CharRight, 1);
    assert_eq!(outcome, CopyOutcome::Handled);
    let outcome = mode.handle(CopyKey::Copy, 1);
    assert!(matches!(outcome, CopyOutcome::Copy(_)));
    assert!(!mode.is_active());
}
