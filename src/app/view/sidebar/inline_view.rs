// SPDX-License-Identifier: GPL-3.0-or-later

//! Building inline rename paint view from app state.

use crate::app::inline::InlineTarget;
use crate::ui::model::InlineRenameView;

use super::super::super::state::CorvusApp;

pub(crate) fn inline_view(app: &CorvusApp) -> Option<InlineRenameView> {
    let state = app.inline_rename.as_ref()?;
    let (workspace, tab) = match state.target {
        InlineTarget::Workspace(id) => (Some(id), None),
        InlineTarget::Tab(tab) => (None, Some(tab)),
    };
    Some(InlineRenameView {
        workspace,
        tab,
        value: state.value.clone(),
    })
}
