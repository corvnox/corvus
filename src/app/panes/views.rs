// SPDX-License-Identifier: GPL-3.0-or-later

//! GPU frame view construction from pane surfaces and chrome canvas.

use window::gpu::{FrameLayer, FrameView, ViewId};

use super::super::state::CorvusApp;

const CHROME_VIEW_ID: u64 = u64::MAX - 1;

impl CorvusApp {
    /// Builds GPU frame views for visible pane surfaces and the chrome canvas.
    #[must_use]
    pub fn build_views(&self, width: u32, height: u32) -> Vec<FrameView<'_>> {
        let regions = self.regions(width, height);
        let layout = self.active_split_layout(regions.panes);
        let mut views = Vec::new();
        for slot in &layout.slots {
            let Some(runtime) = self.runtimes.get(&slot.pane) else {
                continue;
            };
            let Some(surface) = &runtime.surface else {
                continue;
            };
            let inner = self.pane_inner(slot.rect);
            if inner.is_empty() {
                continue;
            }
            let w = surface.width().min(inner.width);
            let h = surface.height().min(inner.height);
            views.push(FrameView {
                id: ViewId::new(slot.pane.get() as u64),
                pixels: surface.pixels(),
                rgba: Some(surface.rgba()),
                layer: FrameLayer::Content,
                width: surface.width(),
                height: surface.height(),
                x: inner.x.max(0) as u32,
                y: inner.y.max(0) as u32,
                w,
                h,
                dirty: self.rendered_panes.contains(&slot.pane),
            });
        }
        if let Some(canvas) = &self.chrome_canvas {
            views.push(FrameView {
                id: ViewId::new(CHROME_VIEW_ID),
                pixels: &[],
                rgba: Some(canvas.rgba()),
                layer: FrameLayer::Chrome,
                width: canvas.width(),
                height: canvas.height(),
                x: 0,
                y: 0,
                w: width,
                h: height,
                dirty: true,
            });
        }
        views
    }
}
