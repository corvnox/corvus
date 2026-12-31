// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::{Path, PathBuf};

use super::*;

#[test]
fn favorites_and_recent_are_bounded_deduplicated_and_absolute() {
    let mut model = SidebarModel::default();
    assert!(!model.add_favorite(Path::new("relative")));
    assert!(!model.add_favorite(Path::new("/tmp/bad\npath")));
    assert!(model.add_favorite(Path::new("/tmp/a")));
    assert!(!model.add_favorite(Path::new("/tmp/a")));
    model.add_recent(Path::new("/tmp/a"));
    model.add_recent(Path::new("/tmp/b"));
    model.add_recent(Path::new("/tmp/a"));
    assert_eq!(
        model.recent,
        vec![PathBuf::from("/tmp/a"), PathBuf::from("/tmp/b")]
    );
    assert!(model.remove_recent(0));
    assert!(!model.remove_recent(99));
    assert!(model.remove_favorite(0));
}

#[test]
fn sections_toggle_query_sanitizes_and_filter_matches() {
    let mut model = SidebarModel::default();
    let ssh = SidebarSection::Ssh;
    assert!(model.is_expanded(ssh));
    model.toggle_section(ssh);
    assert!(!model.is_expanded(ssh));
    model.set_query("  \u{1b}Prod\u{200b}  ");
    assert_eq!(model.query, "Prod");
    assert!(matches_query("Production box", &model.query));
    assert!(!matches_query("staging", &model.query));
    model.pop_query_char();
    assert_eq!(model.query, "Pro");
}
