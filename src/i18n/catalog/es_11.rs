// SPDX-License-Identifier: GPL-3.0-or-later

//! Manager UI catalog part.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("welcome.title", "Bienvenido a Corvus"),
    (
        "welcome.subtitle",
        "Retoma donde lo dejaste o inicia una nueva sesión.",
    ),
    ("welcome.actions", "Acciones rápidas"),
    ("welcome.recents", "Carpetas recientes"),
    ("welcome.no_recents", "Aún no hay carpetas recientes"),
    ("welcome.cheatsheet", "Atajos de teclado"),
    (
        "welcome.ssh_missing",
        "No se encontró el helper SSH. Instala corvnox-ssh o configura [ssh].helper.",
    ),
    (
        "welcome.hint",
        "Flechas navegan | Enter abre | Esc cierra | F1 reabre",
    ),
    ("layouts.manager_title", "Gestor de layouts"),
    (
        "layouts.manager_empty",
        "Sin layouts guardados. Pulsa S para guardar el workspace activo.",
    ),
    ("layouts.apply", "Aplicar"),
    ("layouts.duplicate", "Duplicar"),
    ("layouts.rename", "Renombrar"),
    ("layouts.preview", "Vista previa"),
    (
        "layouts.manager_hint",
        "Flechas seleccionan | Enter aplica | S guardar | R renombrar | D duplicar | Delete eliminar | M defecto | Esc cerrar",
    ),
    (
        "layouts.edit_hint",
        "Escribe nombre | Enter confirma | Esc cancela",
    ),
    ("layouts.renamed", "Layout renombrado: {name}"),
    ("layouts.duplicated", "Layout duplicado: {name}"),
    ("layouts.default_mark", "defecto"),
    ("layouts.default_set", "Layout por defecto: {name}"),
    ("detached.title", "Sesiones separadas"),
    ("detached.empty", "No hay paneles del daemon disponibles"),
    ("detached.reattach", "Reattach"),
    ("detached.unavailable", "Daemon no disponible: {error}"),
    (
        "detached.hint",
        "Flechas seleccionan | Enter reattach | R refrescar | Esc cerrar",
    ),
    ("detached.alive", "en ejecución"),
    ("detached.exited", "finalizada"),
    ("detached.reattached", "Sesión reattach {id}"),
    ("palette.cmd.welcome", "Bienvenida"),
    ("palette.cmd.reopen", "Reabrir pestaña/workspace cerrado"),
    ("palette.cmd.layouts", "Gestor de layouts"),
    ("palette.cmd.detached", "Sesiones separadas"),
    ("palette.cmd.fullscreen", "Alternar pantalla completa"),
    ("palette.cmd.zen", "Alternar modo zen"),
    (
        "layouts.preview_format",
        "{tabs} pestañas · {panes} paneles · {ratios}",
    ),
];
