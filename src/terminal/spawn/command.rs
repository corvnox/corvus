// SPDX-License-Identifier: GPL-3.0-or-later

//! Resolving local and strict SSH commands for a pane spec.

use std::path::PathBuf;

use crate::error::CorvusError;
use crate::model::pane::PaneSpec;

use super::model::SpawnContext;

pub(super) fn ssh_command(
    spec: &PaneSpec,
    context: &SpawnContext<'_>,
) -> Result<(String, Vec<String>, Option<PathBuf>), CorvusError> {
    let name = spec
        .ssh_profile
        .as_deref()
        .ok_or_else(|| CorvusError::Ssh("missing ssh profile".into()))?;
    let preview = context
        .ssh
        .connect_preview(name)
        .map_err(|error| CorvusError::Ssh(error.to_string()))?;
    Ok((preview.program, preview.args, preview.cwd))
}

pub(super) fn local_command(
    spec: &PaneSpec,
    context: &SpawnContext<'_>,
) -> Result<(String, Vec<String>, Option<PathBuf>), CorvusError> {
    if let Some(program) = &spec.program {
        return Ok((program.clone(), spec.args.clone(), spec.cwd.clone()));
    }
    if let Some(name) = &spec.shell_profile {
        let profile = context
            .profiles
            .iter()
            .find(|profile| profile.name == *name)
            .ok_or_else(|| CorvusError::Session(format!("unknown shell profile {name}")))?;
        let cwd = spec.cwd.clone().or_else(|| profile.cwd.clone());
        return Ok((profile.program.clone(), profile.args.clone(), cwd));
    }
    let shell = std::env::var("SHELL").unwrap_or_else(|_| String::from("/bin/sh"));
    Ok((shell, Vec::new(), spec.cwd.clone()))
}
