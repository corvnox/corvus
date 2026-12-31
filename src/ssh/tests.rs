// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::SshConfig;

use super::*;

fn doc(host: &str) -> ProfileDocument {
    ProfileDocument {
        host: host.to_owned(),
        title: Some("Prod".into()),
        ..ProfileDocument::default()
    }
}

#[test]
fn store_saves_lists_duplicates_and_deletes_profiles() {
    let dir = std::env::temp_dir().join(format!("corvus-ssh-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = SshStore::from_dir(&dir);
    store.save("prod", &doc("example.com")).expect("save");
    let collection = store.collection(&SshConfig::default());
    assert_eq!(collection.profiles.len(), 1);
    assert_eq!(collection.profiles[0].destination(), "example.com");
    store.duplicate("prod", "prod-copy").expect("duplicate");
    assert_eq!(collection_with(&store).len(), 2);
    let preview = store.connect_preview("prod").expect("preview");
    assert!(
        preview
            .args
            .iter()
            .any(|arg| arg == "StrictHostKeyChecking=yes")
    );
    assert!(preview.args.iter().any(|arg| arg == "--"));
    store.delete("prod-copy").expect("delete");
    assert_eq!(collection_with(&store).len(), 1);
    let _ = std::fs::remove_dir_all(&dir);
}

fn collection_with(store: &SshStore) -> Vec<SshProfileView> {
    store.collection(&SshConfig::default()).profiles
}

#[test]
fn unsafe_names_secret_fields_and_bad_profiles_are_rejected() {
    let dir = std::env::temp_dir().join(format!("corvus-ssh-bad-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let store = SshStore::from_dir(&dir);
    assert!(store.save("../evil", &doc("example.com")).is_err());
    assert!(store.save(".hidden", &doc("example.com")).is_err());
    assert!(store.save("bad", &doc("bad host")).is_err());
    let mut with_port = doc("example.com");
    with_port.port = Some(0);
    assert!(store.save("zero", &with_port).is_err());
    std::fs::create_dir_all(&dir).expect("dir");
    std::fs::write(
        dir.join("secret.toml"),
        "host = \"example.com\"\npassword = \"nope\"\n",
    )
    .expect("write");
    let collection = store.collection(&SshConfig::default());
    assert!(collection.profiles.is_empty());
    assert!(!collection.diagnostics.is_empty());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn helper_visibility_falls_back_and_preview_is_sanitized() {
    let config = SshConfig::default();
    assert!(!ssh_visible(&config, 0, None));
    assert!(ssh_visible(&config, 1, None));
    assert_eq!(helper_name(&config), "corvnox-ssh");
    let hidden = SshConfig {
        hide_when_unavailable: true,
        ..SshConfig::default()
    };
    assert!(!ssh_visible(&hidden, 3, None));
    let profile = doc("example.com").to_profile("prod");
    let connect = preview(&profile).expect("preview");
    assert!(preview_line(&connect).contains("StrictHostKeyChecking=yes"));
}
