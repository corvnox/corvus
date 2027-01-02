// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded lexical coloring for read-only file preview lines.

use crate::ui::model::{PreviewSpanKind, PreviewSpanView};

const MAX_SPANS: usize = 48;
const KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "pub", "struct", "enum", "impl", "trait", "use", "mod", "return", "if",
    "else", "match", "for", "while", "loop", "in", "const", "static", "type", "where", "async",
    "await", "break", "continue", "true", "false", "None", "Some", "Ok", "Err", "def", "class",
    "import", "from", "as", "with", "try", "except", "raise", "lambda", "self", "this", "var",
    "function", "print", "echo", "set", "export", "local", "then", "fi", "do", "done", "case",
    "esac",
];

pub(super) fn colorize(line: &str) -> Vec<PreviewSpanView> {
    let chars: Vec<char> = line.chars().take(240).collect();
    let mut spans: Vec<(PreviewSpanKind, String)> = Vec::new();
    let mut push = |kind: PreviewSpanKind, text: String| {
        if text.is_empty() {
            return;
        }
        if let Some((last_kind, last_text)) = spans.last_mut()
            && *last_kind == kind
        {
            last_text.push_str(&text);
        } else if spans.len() < MAX_SPANS {
            spans.push((kind, text));
        }
    };
    let mut index = 0usize;
    let mut quote: Option<char> = None;
    while index < chars.len() {
        let ch = chars[index];
        if let Some(mark) = quote {
            let mut text = String::new();
            text.push(ch);
            index += 1;
            if ch == '\\' && index < chars.len() {
                text.push(chars[index]);
                index += 1;
            } else if ch == mark {
                quote = None;
            }
            push(PreviewSpanKind::String, text);
            continue;
        }
        if (ch == '#' && is_comment_start(&chars, index))
            || (ch == '/' && chars.get(index + 1) == Some(&'/'))
        {
            let rest: String = chars[index..].iter().collect();
            push(PreviewSpanKind::Comment, rest);
            break;
        }
        if matches!(ch, '\'' | '"' | '`') {
            quote = Some(ch);
            push(PreviewSpanKind::String, ch.to_string());
            index += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let mut text = String::new();
            while index < chars.len()
                && (chars[index].is_ascii_alphanumeric() || matches!(chars[index], '.' | 'x' | '_'))
            {
                text.push(chars[index]);
                index += 1;
            }
            push(PreviewSpanKind::Number, text);
            continue;
        }
        if ch.is_alphanumeric() || ch == '_' {
            let mut text = String::new();
            while index < chars.len() && (chars[index].is_alphanumeric() || chars[index] == '_') {
                text.push(chars[index]);
                index += 1;
            }
            let kind = if KEYWORDS.contains(&text.as_str()) {
                PreviewSpanKind::Keyword
            } else {
                PreviewSpanKind::Plain
            };
            push(kind, text);
            continue;
        }
        push(PreviewSpanKind::Plain, ch.to_string());
        index += 1;
    }
    spans
        .into_iter()
        .map(|(kind, text)| PreviewSpanView { text, kind })
        .collect()
}

fn is_comment_start(chars: &[char], index: usize) -> bool {
    index == 0 || chars[index - 1].is_whitespace()
}
