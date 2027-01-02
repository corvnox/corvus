// SPDX-License-Identifier: GPL-3.0-or-later

//! Files panel paint data (tree rows, syntax-colored preview and actions).

/// One tree row display state.
pub struct FilesRowView {
    /// Entry name.
    pub name: String,
    /// Indentation depth.
    pub depth: usize,
    /// Whether the entry is a directory.
    pub is_dir: bool,
    /// Whether the directory is expanded.
    pub expanded: bool,
    /// Whether this row is selected.
    pub selected: bool,
}

/// Simple lexical color class for preview spans.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewSpanKind {
    /// Plain text.
    Plain,
    /// Language keyword.
    Keyword,
    /// Quoted string.
    String,
    /// Numeric literal.
    Number,
    /// Line comment.
    Comment,
}

/// One styled segment of a preview line.
pub struct PreviewSpanView {
    /// Segment text.
    pub text: String,
    /// Color class.
    pub kind: PreviewSpanKind,
}

/// Numbered preview line with colored spans.
pub struct PreviewLineView {
    /// 1-based line number.
    pub number: usize,
    /// Styled spans in order.
    pub spans: Vec<PreviewSpanView>,
}

/// Preview content with title, path, metadata and scroll offset.
pub struct FilesPreviewView {
    /// File name.
    pub name: String,
    /// Parent directory display path.
    pub path: String,
    /// Localized metadata line (size/binary/lines).
    pub meta: String,
    /// Optional truncation note.
    pub note: Option<String>,
    /// Numbered colored lines.
    pub lines: Vec<PreviewLineView>,
    /// First visible line offset.
    pub scroll: usize,
}

/// Complete files panel paint data.
pub struct FilesView {
    /// Panel title.
    pub title: String,
    /// Workspace root display path shown in the header.
    pub root: String,
    /// Current filter query.
    pub filter: String,
    /// Filter placeholder.
    pub filter_placeholder: String,
    /// Optional picker-mode label.
    pub mode_label: Option<String>,
    /// Flattened tree rows.
    pub rows: Vec<FilesRowView>,
    /// Selected row index.
    pub selected: usize,
    /// Empty tree message.
    pub empty: String,
    /// Empty preview hint.
    pub no_preview: String,
    /// Current preview.
    pub preview: Option<FilesPreviewView>,
    /// System-open action label.
    pub open_label: String,
    /// Insert-path action label.
    pub insert_label: String,
    /// Keyboard hints line.
    pub hint: String,
    /// Whether preview actions apply to a selected file.
    pub can_actions: bool,
}
