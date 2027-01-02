// SPDX-License-Identifier: GPL-3.0-or-later

//! ES catalog part 6.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.copy_selection", "Copiar selección"),
    ("palette.cmd.copy_mode", "Modo copia"),
    ("palette.cmd.search", "Buscar en scrollback"),
    ("ctx.copy_selection", "Copiar selección"),
    ("ctx.paste", "Pegar"),
    ("ctx.zoom_pane", "Zoom del panel"),
    ("search.placeholder", "Buscar en scrollback..."),
    ("search.prompt", "Enter para buscar"),
    ("search.no_matches", "Sin coincidencias"),
    ("search.status", "{current}/{total}"),
    ("search.case", "Mayúsculas"),
    ("search.word", "Palabra"),
    ("copy.copied", "Selección copiada"),
    ("copy.empty", "Nada seleccionado"),
    ("copy.mode_title", "MODO COPIA"),
    (
        "copy.mode_hint",
        "Flechas mover | Espacio extender | Enter copiar | Esc salir",
    ),
];
