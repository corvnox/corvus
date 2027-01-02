// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use corvus::files::{FileLimits, FileTree};
use support::Sandbox;

fn fixture(tag: &str) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(tag);
    let root = sandbox.path("root");
    fs::create_dir_all(root.join("b_dir")).expect("b_dir");
    fs::create_dir_all(root.join("a_dir")).expect("a_dir");
    fs::write(root.join("z.txt"), "zeta").expect("z");
    fs::write(root.join("a.txt"), "alpha").expect("a");
    fs::write(root.join(".hidden"), "hidden").expect("hidden");
    fs::write(root.join("a_dir/nested.txt"), "nested").expect("nested");
    let outside = sandbox.path("outside.txt");
    fs::write(&outside, "outside").expect("outside");
    let _ = symlink(&outside, root.join("link.txt"));
    (sandbox, root)
}

#[test]
fn tree_orders_dirs_first_skips_hidden_and_symlinks_and_expands_lazily() {
    let (_sandbox, root) = fixture("files-tree-order");
    let mut tree = FileTree::open(&root, FileLimits::default()).expect("tree");
    let names: Vec<_> = tree
        .rows("")
        .into_iter()
        .map(|row| row.entry.name)
        .collect();
    assert_eq!(names, vec!["a_dir", "b_dir", "a.txt", "z.txt"]);
    assert!(tree.rows("").iter().all(|row| row.depth == 0));
    let a_dir = tree.root().join("a_dir");
    tree.expand(&a_dir).expect("expand");
    let nested: Vec<_> = tree
        .rows("")
        .into_iter()
        .filter(|row| row.depth == 1)
        .map(|row| row.entry.name)
        .collect();
    assert_eq!(nested, vec!["nested.txt"]);
    let filtered: Vec<_> = tree
        .rows("nested")
        .into_iter()
        .map(|row| row.entry.name)
        .collect();
    assert!(filtered.contains(&String::from("nested.txt")));
    assert!(filtered.contains(&String::from("a_dir")));
    tree.collapse(&a_dir);
    assert!(
        !tree
            .rows("")
            .iter()
            .any(|row| row.entry.name == "nested.txt")
    );
}

#[test]
fn tree_respects_hidden_depth_and_entry_limits() {
    let (_sandbox, root) = fixture("files-tree-limits");
    let limits = FileLimits {
        show_hidden: true,
        ..FileLimits::default()
    };
    let mut tree = FileTree::open(&root, limits).expect("tree");
    assert!(tree.rows("").iter().any(|row| row.entry.name == ".hidden"));
    tree.expand(&tree.root().join("a_dir")).expect("expand");
    assert!(
        tree.rows("")
            .iter()
            .any(|row| row.entry.name == "nested.txt")
    );

    let shallow = FileLimits {
        max_depth: 1,
        ..FileLimits::default()
    };
    let mut tree = FileTree::open(&root, shallow).expect("shallow");
    tree.expand(&tree.root().join("a_dir")).expect("expand");
    assert!(
        !tree
            .rows("")
            .iter()
            .any(|row| row.entry.name == "nested.txt")
    );

    let limited = FileLimits {
        max_entries: 2,
        ..FileLimits::default()
    };
    let tree = FileTree::open(&root, limited).expect("limited");
    assert!(tree.rows("").len() <= 2);
    assert!(tree.truncated);
}
