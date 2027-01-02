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

/// Paints chrome at an explicit window size and stores hit/canvas.
pub fn paint_at(app: &mut corvus::app::CorvusApp, width: u32, height: u32) {
    app.size = (width, height);
    let model = app.build_chrome_model(width, height);
    let corvus::ui::paint::Painted { canvas, hit } =
        corvus::ui::paint::paint(&model, &mut app.fonts);
    app.hit = hit;
    app.chrome_canvas = Some(canvas);
}

/// Creates a smoke app painted at an explicit size.
pub fn smoke_app_at(tag: &str, width: u32, height: u32) -> (Sandbox, corvus::app::CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config = sandbox.path("missing-config.toml");
    let mut app = corvus::app::CorvusApp::new(&corvus::app::AppOptions {
        smoke: true,
        config: Some(config),
        ..corvus::app::AppOptions::default()
    })
    .expect("app");
    app.palette = None;
    app.files = None;
    app.settings = None;
    app.welcome = None;
    app.layouts_panel = None;
    app.detached = None;
    app.hover = Default::default();
    app.anim.hover_started = std::time::Instant::now();
    app.clear_text_overlays();
    paint_at(&mut app, width, height);
    (sandbox, app)
}

mod drag;
pub use drag::{center, drag, paint_hit, smoke_app_painted};
