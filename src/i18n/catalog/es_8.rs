// SPDX-License-Identifier: GPL-3.0-or-later

//! ES catalog part 8.

pub(super) const TABLE: &[(&str, &str)] = &[
    ("palette.cmd.files", "Archivos del workspace"),
    ("palette.cmd.launcher", "Nueva terminal / Abrir..."),
    ("palette.cmd.open_folder", "Abrir carpeta..."),
    ("palette.cmd.open_file", "Abrir archivo..."),
    ("files.title", "Archivos del workspace"),
    ("files.filter", "Filtrar archivos..."),
    ("files.empty", "Sin archivos en esta carpeta"),
    (
        "files.no_preview",
        "Selecciona un archivo para previsualizar",
    ),
    ("files.binary", "Archivo binario ({size} bytes)"),
    ("files.truncated", "Vista previa truncada"),
    ("files.open_system", "Abrir externamente"),
    ("files.insert_path", "Insertar ruta"),
    ("files.size", "{size} bytes"),
    ("files.lines", "{count} líneas"),
    ("files.unreadable", "Archivo o carpeta ilegible"),
    ("files.mode.pick_folder", "Elegir carpeta"),
    ("files.mode.pick_file", "Elegir archivo"),
    ("files.preview_title", "Vista previa"),
    (
        "files.hint",
        "Flechas navegan | Derecha/Izquierda expanden | Enter abre | Alt+O app del sistema | Alt+I insertar ruta | Esc cerrar",
    ),
    ("modal.open_system_title", "Abrir con app del sistema"),
    (
        "modal.open_system_body",
        "El archivo se abrirá con la aplicación del sistema. Corvus nunca lo ejecuta automáticamente.",
    ),
    (
        "notice.opened_system",
        "Abierto con app del sistema: {path}",
    ),
    ("notice.open_failed", "No se pudo abrir: {error}"),
    (
        "launcher.placeholder",
        "Elige shell, perfil, carpeta, archivo o SSH...",
    ),
    ("launcher.shell", "Shell por defecto"),
    ("launcher.section", "Nueva terminal"),
];
