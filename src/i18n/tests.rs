// SPDX-License-Identifier: GPL-3.0-or-later

use std::collections::BTreeSet;

use super::catalog;
use super::keys;
use super::{Language, LanguageSetting, format, resolve, text};

#[test]
fn catalogs_have_parity_and_every_declared_key() {
    let en_vec: Vec<_> = catalog::entries(Language::En).collect();
    let es_vec: Vec<_> = catalog::entries(Language::Es).collect();
    let en: BTreeSet<&str> = en_vec.iter().map(|(key, _)| *key).collect();
    let es: BTreeSet<&str> = es_vec.iter().map(|(key, _)| *key).collect();
    assert_eq!(en, es, "EN/ES key parity mismatch");
    assert_eq!(en.len(), en_vec.len(), "duplicate EN keys");
    assert_eq!(es.len(), es_vec.len(), "duplicate ES keys");
    for key in keys::iter() {
        assert!(en.contains(key), "missing EN key {key}");
        assert!(es.contains(key), "missing ES key {key}");
        assert!(!text(Language::En, key).trim().is_empty());
        assert!(!text(Language::Es, key).trim().is_empty());
    }
    assert_eq!(en.len(), keys::iter().count());
}

#[test]
fn english_is_default_and_fallback_and_auto_is_explicit() {
    assert_eq!(LanguageSetting::default(), LanguageSetting::En);
    assert_eq!(resolve(LanguageSetting::En, Some("es_ES")), Language::En);
    assert_eq!(resolve(LanguageSetting::Es, Some("en_US")), Language::Es);
    assert_eq!(
        resolve(LanguageSetting::Auto, Some("es_ES.UTF-8")),
        Language::Es
    );
    assert_eq!(resolve(LanguageSetting::Auto, Some("fr_FR")), Language::En);
    assert_eq!(text(Language::Es, "no.such.key"), "?");
    assert_eq!(text(Language::En, keys::common::COMMON_CANCEL), "Cancel");
    assert_eq!(text(Language::Es, keys::common::COMMON_CANCEL), "Cancelar");
    assert_eq!(
        format(
            Language::En,
            keys::modal::MODAL_CLOSE_TERMINAL_BODY,
            &[("title", "x")]
        ),
        "Terminal 'x' will be closed."
    );
}

#[test]
fn ui_sources_have_no_known_hardcoded_ui_literals() {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/src");
    let forbidden = [
        "\"Sin elementos\"",
        "\"Buscar...\"",
        "\"Escribe un comando...\"",
        "\"Cancelar\"",
        "\"Confirmar\"",
        "\"Guardar\"",
        "\"Resetear\"",
        "\"Aceptar\"",
        "\"Tema de Corvus\"",
        "\"Gestionar SSH\"",
        "\"Cerrar workspace\"",
        "\"Cerrar terminal\"",
    ];
    for path in ["ui/paint", "app", "model/context"] {
        let dir = std::path::Path::new(root).join(path);
        let mut stack = vec![dir];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                    continue;
                }
                if path.file_name().and_then(|n| n.to_str()) == Some("tests.rs") {
                    continue;
                }
                let Ok(source) = std::fs::read_to_string(&path) else {
                    continue;
                };
                for literal in forbidden {
                    assert!(
                        !source.contains(literal),
                        "hardcoded UI literal {literal} in {}",
                        path.display()
                    );
                }
            }
        }
    }
}
