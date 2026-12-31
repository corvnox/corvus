// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared integration-test sandbox helpers.

#![allow(dead_code, unused_imports)]

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// Temporary directory with automatic cleanup.
pub struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    /// Creates a unique temp directory for a test.
    pub fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "corvus-it-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("create sandbox");
        Self { root }
    }

    /// Sandbox root directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Path inside the sandbox.
    #[must_use]
    pub fn path(&self, relative: &str) -> PathBuf {
        self.root.join(relative)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// Writes an executable shell script at `path`.
pub fn write_executable(path: &Path, content: &str) {
    fs::write(path, content).expect("write script");
    let mut permissions = fs::metadata(path).expect("meta").permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("chmod script");
}

mod drag;
pub use drag::{center, drag, paint_hit, smoke_app_painted};
