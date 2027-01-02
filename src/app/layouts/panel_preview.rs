// SPDX-License-Identifier: GPL-3.0-or-later

//! Layout preview summaries with tabs, panes and split ratios.

use crate::i18n::{Language, format, keys};
use crate::state::{PersistedLayout, PersistedNode};

/// Summary ratios/tabs/panes string for one layout preview.
#[must_use]
pub fn layout_preview(lang: Language, layout: &PersistedLayout) -> String {
    let panes: usize = layout.tabs.iter().map(|tab| tab.panes.len()).sum();
    let mut ratios = Vec::new();
    if let Some(tab) = layout.tabs.first() {
        collect_ratios(&tab.root, &mut ratios);
    }
    let ratio_text = ratios
        .into_iter()
        .take(3)
        .map(|value| format!("{:.0}/{:.0}", value * 100.0, (1.0 - value) * 100.0))
        .collect::<Vec<_>>()
        .join(", ");
    format(
        lang,
        keys::manager::LAYOUTS_PREVIEW_FORMAT,
        &[
            ("tabs", &layout.tabs.len().to_string()),
            ("panes", &panes.to_string()),
            ("ratios", &ratio_text),
        ],
    )
}

fn collect_ratios(node: &PersistedNode, out: &mut Vec<f32>) {
    if let PersistedNode::Split {
        ratio,
        first,
        second,
        ..
    } = node
    {
        out.push(*ratio);
        collect_ratios(first, out);
        collect_ratios(second, out);
    }
}
