// SPDX-License-Identifier: GPL-3.0-or-later

//! ES catalog part 7.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.open_quick_open", "Quick Open"),
    (
        "palette.quick_placeholder",
        "Ir a workspace, pestaña, SSH, perfil, carpeta, layout...",
    ),
    ("palette.section.workspace", "Workspace"),
    ("palette.section.tabs", "Pestaña de terminal"),
    ("palette.section.terminal", "Terminal"),
    ("palette.section.pane", "Paneles"),
    ("palette.section.view", "Vista"),
    ("palette.section.ssh", "SSH"),
    ("palette.section.profiles", "Perfil"),
    ("palette.section.folders", "Carpeta"),
    ("palette.section.layouts", "Layout"),
    ("palette.section.files", "Archivo"),
    ("palette.section.tools", "Herramientas"),
    ("palette.section.recent", "Reciente"),
    ("palette.reason.no_session", "Sin sesión activa"),
    ("palette.reason.no_selection", "Nada seleccionado"),
    ("palette.reason.pane_limit", "Límite de paneles alcanzado"),
    ("palette.reason.single_item", "Solo hay una opción"),
    ("palette.reason.nothing_to_close", "Nada que cerrar"),
];
