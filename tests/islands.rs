// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use support::{paint_hit, smoke_app_at};

#[test]
fn pane_islands_are_default_with_gaps_radius_and_rounded_masks() {
    let (_sandbox, mut app) = smoke_app_at("islands", 1280, 800);
    assert!(app.config.ui.pane_islands);
    assert_eq!(app.config.ui.pane_gap, 8);
    assert_eq!(app.config.ui.pane_radius, 12);
    let regions = app.regions(1280, 800);
    let layout = app.active_split_layout(regions.panes);
    assert!(layout.slots.len() >= 2);
    let gap = app.island_gap_px();
    assert!(gap >= 8);
    assert!(app.pane_radius_px() >= 12);
    for (index, first) in layout.slots.iter().enumerate() {
        assert!(first.rect.x >= regions.panes.x + gap as i32 - 1);
        assert!(first.rect.y >= regions.panes.y + gap as i32 - 1);
        for second in layout.slots.iter().skip(index + 1) {
            let horizontal_gap =
                (second.rect.x - first.rect.right()).max(first.rect.x - second.rect.right());
            let vertical_gap =
                (second.rect.y - first.rect.bottom()).max(first.rect.y - second.rect.bottom());
            assert!(
                horizontal_gap >= gap as i32 - 2 || vertical_gap >= gap as i32 - 2,
                "panes touch: {:?} vs {:?}",
                first.rect,
                second.rect
            );
        }
    }
    assert!(!layout.dividers.is_empty());
    for divider in &layout.dividers {
        let span = match divider.axis {
            corvus::model::split::Axis::Columns => divider.rect.width,
            corvus::model::split::Axis::Rows => divider.rect.height,
        };
        assert!(span >= gap);
    }
    app.chrome_drag = None;
    app.size = (1280, 800);
    app.sync_and_render_panes(1280, 800).expect("render panes");
    paint_hit(&mut app);
    let slot = layout.slots[0].rect;
    let canvas = app.chrome_canvas.as_ref().expect("canvas");
    let corner = canvas
        .pixel(slot.x as u32 + 1, slot.y as u32 + 1)
        .expect("corner pixel");
    let center = canvas
        .pixel(
            (slot.x + slot.width as i32 / 2) as u32,
            (slot.y + slot.height as i32 / 2) as u32,
        )
        .expect("center pixel");
    assert!(
        corner.a > center.a,
        "corner={corner:?} center={center:?} slot={slot:?}"
    );
}

#[test]
fn island_layout_can_be_disabled_to_flat_divider_mode() {
    let (_sandbox, mut app) = smoke_app_at("islands-off", 1280, 800);
    app.config.ui.pane_islands = false;
    assert_eq!(app.island_gap_px(), 0);
    assert_eq!(app.pane_radius_px(), 0);
    let regions = app.regions(1280, 800);
    let layout = app.active_split_layout(regions.panes);
    assert!(
        layout
            .slots
            .iter()
            .any(|slot| slot.rect.x == regions.panes.x)
    );
    assert!(layout.dividers.iter().all(|divider| {
        let span = match divider.axis {
            corvus::model::split::Axis::Columns => divider.rect.width,
            corvus::model::split::Axis::Rows => divider.rect.height,
        };
        span == app.divider_px()
    }));
}
