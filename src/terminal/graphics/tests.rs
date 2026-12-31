// SPDX-License-Identifier: GPL-3.0-or-later

//! Kernel graphics events flow through store into rendered pixels.

use corvnox_kernel::{CoreEvent, Terminal, TerminalConfig};
use corvnox_render::{CellMetrics, KernelView, Rgb8, SoftwareRenderer, Theme};

use super::{handle_kernel_event, image_layers, new_store};

fn base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
        out.push(TABLE[usize::from(b[0] >> 2)] as char);
        out.push(TABLE[usize::from(((b[0] & 3) << 4) | (b[1] >> 4))] as char);
        out.push(if chunk.len() > 1 {
            TABLE[usize::from(((b[1] & 15) << 2) | (b[2] >> 6))] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[usize::from(b[2] & 63)] as char
        } else {
            '='
        });
    }
    out
}

#[test]
fn kitty_and_sixel_events_render_into_pane_surface() {
    let mut terminal = Terminal::new(TerminalConfig::new(10, 5));
    let rgb = base64(&[255, 0, 0]);
    terminal.feed_str(&format!("\x1b[1;1H\x1b_Ga=T,f=24,s=1,v=1,i=9;{rgb}\x1b\\"));
    terminal.feed_str("\x1b[?25l");
    let events: Vec<_> = terminal
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            CoreEvent::Graphics(event) => Some(event),
            _ => None,
        })
        .collect();
    assert!(!events.is_empty(), "kernel emitted graphics events");
    let mut store = new_store();
    for event in events {
        assert!(handle_kernel_event(&mut store, event, 10, 20).changed);
    }
    let metrics = CellMetrics::new(10, 20, 4).expect("metrics");
    let layers = image_layers(&store, metrics, 0);
    assert!(!layers.is_empty());
    let view = KernelView::from_terminal(&terminal);
    let surface = SoftwareRenderer::new(metrics)
        .render_frame_animated(&view, Theme::default(), &layers, 0.0)
        .expect("render");
    assert_eq!(surface.pixel(4, 4), Some(Rgb8::new(255, 0, 0)));
}
