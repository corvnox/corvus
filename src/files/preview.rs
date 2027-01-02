// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded read-only text/binary file preview confined to a root.

use std::io::Read;
use std::path::{Path, PathBuf};

use super::types::{FileLimits, PreviewData, PreviewKind};

const MAX_LINE_CHARS: usize = 240;

/// Canonicalizes `path` and rejects symlinks, non-files and root escapes.
pub fn preview_path(root: &Path, path: &Path) -> Result<(PathBuf, u64), String> {
    let meta = std::fs::symlink_metadata(path).map_err(|error| error.to_string())?;
    if meta.file_type().is_symlink() || !meta.is_file() {
        return Err("not a regular file".into());
    }
    let canonical = std::fs::canonicalize(path).map_err(|error| error.to_string())?;
    if !canonical.starts_with(root) {
        return Err("path escapes workspace root".into());
    }
    Ok((canonical, meta.len()))
}

/// Loads a bounded preview; binary files return metadata only.
pub fn load_preview(root: &Path, path: &Path, limits: &FileLimits) -> Result<PreviewData, String> {
    let (canonical, size) = preview_path(root, path)?;
    let max_bytes = limits.preview_max_bytes.max(1);
    let file = std::fs::File::open(&canonical).map_err(|error| error.to_string())?;
    let mut buf = Vec::new();
    file.take((max_bytes + 1) as u64)
        .read_to_end(&mut buf)
        .map_err(|error| error.to_string())?;
    let mut truncated = false;
    if buf.len() > max_bytes {
        buf.truncate(max_bytes);
        truncated = true;
    }
    if buf.contains(&0) {
        return Ok(binary(canonical, size, truncated));
    }
    let text = match std::str::from_utf8(&buf) {
        Ok(text) => text.to_owned(),
        Err(error) if truncated && error.valid_up_to() > 0 => {
            String::from_utf8_lossy(&buf[..error.valid_up_to()]).into_owned()
        }
        Err(_) => return Ok(binary(canonical, size, truncated)),
    };
    let max_lines = limits.preview_max_lines.max(1);
    let total_lines = text.lines().count();
    let mut lines = Vec::new();
    for line in text.lines() {
        if lines.len() >= max_lines {
            truncated = true;
            break;
        }
        lines.push(sanitize_line(line));
    }
    Ok(PreviewData {
        path: canonical,
        size,
        kind: PreviewKind::Text,
        lines,
        truncated,
        total_lines,
    })
}

fn binary(path: PathBuf, size: u64, truncated: bool) -> PreviewData {
    PreviewData {
        path,
        size,
        kind: PreviewKind::Binary,
        lines: Vec::new(),
        truncated,
        total_lines: 0,
    }
}

fn sanitize_line(line: &str) -> String {
    line.chars()
        .map(|ch| {
            if ch == '\t' {
                ' '
            } else if ch.is_control() {
                '\u{fffd}'
            } else {
                ch
            }
        })
        .take(MAX_LINE_CHARS)
        .collect()
}
