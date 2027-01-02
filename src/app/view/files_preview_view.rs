// SPDX-License-Identifier: GPL-3.0-or-later

//! Building the preview paint view with lexical coloring.

use crate::app::state::CorvusApp;
use crate::i18n::{format, keys, text};
use crate::ui::model::{FilesPreviewView, PreviewLineView, PreviewSpanKind, PreviewSpanView};

use super::files_color;

pub(super) fn build(
    app: &CorvusApp,
    panel: &crate::app::files::FilesPanelState,
) -> Option<FilesPreviewView> {
    let preview = panel.preview.as_ref()?;
    let lang = app.language;
    let name = preview
        .path
        .file_name()
        .and_then(|value| value.to_str())
        .unwrap_or("file")
        .to_owned();
    let path = preview
        .path
        .parent()
        .map(|parent| parent.display().to_string())
        .unwrap_or_default();
    let meta = match preview.kind {
        crate::files::PreviewKind::Binary => format(
            lang,
            keys::files::FILES_BINARY,
            &[("size", &preview.size.to_string())],
        ),
        crate::files::PreviewKind::Text => {
            format(
                lang,
                keys::files::FILES_SIZE,
                &[("size", &preview.size.to_string())],
            ) + " · "
                + &format(
                    lang,
                    keys::files::FILES_LINES,
                    &[("count", &preview.total_lines.to_string())],
                )
        }
    };
    let lines = preview
        .lines
        .iter()
        .enumerate()
        .map(|(index, line)| PreviewLineView {
            number: index + 1,
            spans: to_spans(line),
        })
        .collect();
    let note = preview
        .truncated
        .then(|| text(lang, keys::files::FILES_TRUNCATED).to_owned());
    Some(FilesPreviewView {
        name,
        path,
        meta,
        note,
        lines,
        scroll: panel.scroll,
    })
}

fn to_spans(line: &str) -> Vec<PreviewSpanView> {
    let spans = files_color::colorize(line);
    if spans.is_empty() {
        return vec![PreviewSpanView {
            text: String::new(),
            kind: PreviewSpanKind::Plain,
        }];
    }
    spans
}
