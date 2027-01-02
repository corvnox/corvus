// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

use corvus::files::{FileLimits, load_preview};
use support::Sandbox;

fn fixture(tag: &str) -> (Sandbox, PathBuf) {
    let sandbox = Sandbox::new(tag);
    let root = sandbox.path("root");
    fs::create_dir_all(root.join("a_dir")).expect("a_dir");
    fs::write(root.join("a_dir/nested.txt"), "nested").expect("nested");
    fs::write(root.join("z.txt"), "zeta").expect("z");
    let outside = sandbox.path("outside.txt");
    fs::write(&outside, "outside").expect("outside");
    let _ = symlink(&outside, root.join("link.txt"));
    (sandbox, root)
}

#[test]
fn preview_reads_bounded_text_and_rejects_symlinks_and_escapes() {
    let (sandbox, root) = fixture("files-preview");
    let canonical = fs::canonicalize(&root).expect("canon");
    let text = load_preview(
        &canonical,
        &canonical.join("a_dir/nested.txt"),
        &FileLimits::default(),
    )
    .expect("preview");
    assert_eq!(text.kind, corvus::files::PreviewKind::Text);
    assert_eq!(text.lines, vec!["nested"]);
    assert!(!text.truncated);

    let binary_path = canonical.join("bin.dat");
    fs::write(&binary_path, [0_u8, 1, 2, 3]).expect("bin");
    let binary = load_preview(&canonical, &binary_path, &FileLimits::default()).expect("binary");
    assert_eq!(binary.kind, corvus::files::PreviewKind::Binary);
    assert!(binary.lines.is_empty());

    let limits = FileLimits {
        preview_max_bytes: 3,
        preview_max_lines: 1,
        ..FileLimits::default()
    };
    let truncated = load_preview(&canonical, &canonical.join("z.txt"), &limits).expect("trunc");
    assert!(truncated.truncated);
    let many = canonical.join("many.txt");
    fs::write(&many, "one\ntwo\nthree\n").expect("many");
    let lines = load_preview(&canonical, &many, &limits).expect("lines");
    assert!(lines.truncated);
    assert!(lines.lines.len() <= 1);

    assert!(
        load_preview(
            &canonical,
            &canonical.join("link.txt"),
            &FileLimits::default()
        )
        .is_err()
    );
    let outside = sandbox.path("outside.txt");
    assert!(load_preview(&canonical, &outside, &FileLimits::default()).is_err());
}
