// SPDX-License-Identifier: GPL-3.0-or-later

//! ES catalog part 5.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("error.unknown_field", "campo desconocido"),
    ("error.bool", "usa si/no"),
    ("error.forwarding", "forwarding: kind bind [target]"),
    ("error.forwarding_kind", "tipo de forwarding inválido"),
    ("error.value_required", "valor requerido"),
    ("error.opacity", "opacidad debe ser 0.2..=1.0"),
    ("error.radius", "radio debe ser 0..=24"),
    ("error.divider_width", "ancho de divisor debe ser 1..=8"),
    ("error.divider_radius", "radio de divisor debe ser 0..=8"),
    ("error.theme_size", "tamaño de TOML de tema fuera de rango"),
    ("error.theme_parse", "TOML de tema inválido"),
    ("error.theme_limit", "el TOML del tema excede el límite"),
    ("error.folder_not_found", "carpeta no encontrada: {path}"),
    ("error.folder_unreadable", "carpeta inaccesible"),
    ("error.not_folder", "la ruta no es una carpeta"),
    ("error.path_non_utf8", "ruta no UTF-8"),
    ("workspace.default", "Workspace {n}"),
    ("terminal.shell", "Shell"),
];
