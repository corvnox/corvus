// SPDX-License-Identifier: GPL-3.0-or-later

//! Daemon IPC list helper for detached sessions.

use corvnox_session::ipc::auth::TokenStore;
use corvnox_session::ipc::payload::PaneInfo;
use corvnox_session::ipc::{Capability, IpcClient};
use corvnox_session::persist::SessionPaths;

pub(super) fn list_sessions(paths: &SessionPaths) -> Result<Vec<PaneInfo>, String> {
    let tokens = TokenStore::load(&paths.auth_file()).map_err(|error| error.to_string())?;
    let token = tokens
        .token_for(Capability::OwnPane)
        .ok_or_else(|| String::from("own-pane token missing"))?;
    let mut client = IpcClient::connect(&paths.socket_file(), token, Capability::OwnPane)
        .map_err(|error| error.to_string())?;
    client.list().map_err(|error| error.to_string())
}
