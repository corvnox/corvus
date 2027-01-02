// SPDX-License-Identifier: GPL-3.0-or-later

//! Recent/favorite folder rows appended to welcome quick actions.

use crate::app::state::CorvusApp;
use crate::model::palette::PaletteAction;

use super::entries::WelcomeEntry;

pub(super) fn push_recents(app: &CorvusApp, items: &mut Vec<WelcomeEntry>) {
    let mut seen: Vec<&std::path::PathBuf> = Vec::new();
    for path in app
        .sidebar
        .recent
        .iter()
        .chain(app.sidebar.favorites.iter())
    {
        if seen.contains(&path) || seen.len() >= 6 {
            continue;
        }
        seen.push(path);
        let title = path
            .file_name()
            .and_then(|name| name.to_str())
            .map(str::to_owned)
            .unwrap_or_else(|| path.display().to_string());
        items.push(WelcomeEntry {
            title,
            detail: path.display().to_string(),
            action: PaletteAction::OpenFolder(path.clone()),
        });
    }
}
