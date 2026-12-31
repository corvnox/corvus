// SPDX-License-Identifier: GPL-3.0-or-later

mod support;

use corvus::app::{AppOptions, CorvusApp};
use corvus::model::pane::PaneSpec;
use corvus::ui::hit::ModalHit;
use support::Sandbox;

fn app(tag: &str) -> (Sandbox, CorvusApp) {
    let sandbox = Sandbox::new(tag);
    let config = sandbox.path("missing-config.toml");
    let app = CorvusApp::new(&AppOptions {
        smoke: false,
        config: Some(config),
        state: Some(sandbox.path("state.toml")),
        open_dir: None,
    })
    .expect("app");
    (sandbox, app)
}

#[test]
fn ssh_layout_restore_stays_pending_and_paste_confirms() {
    let (_sandbox, mut app) = app("layouts-paste");
    let workspace = app.workspace.active_space.expect("workspace");
    if let Some((_, pane)) =
        app.workspace
            .add_tab(PaneSpec::ssh(String::from("prod")), "SSH prod", None)
    {
        app.runtimes
            .insert(pane, corvus::terminal::PaneRuntime::pending());
    }
    assert!(app.save_workspace_layout(workspace, "Ssh"));
    let active = app.workspace.active_tab_id().expect("tab");
    app.close_tab(active);
    let tabs = app.workspace.tabs().len();
    assert!(app.restore_workspace_layout(workspace, "Ssh"));
    assert_eq!(app.workspace.tabs().len(), tabs + 1);
    let ssh_pane = app
        .workspace
        .space(workspace)
        .and_then(|space| {
            space.tabs.iter().find_map(|tab| {
                let pane = tab.active_pane;
                let spec = app.workspace.spec(pane)?;
                (spec.kind == corvus::model::pane::SessionKind::Ssh).then_some(pane)
            })
        })
        .expect("ssh pane");
    let runtime = app.runtimes.get(&ssh_pane).expect("runtime");
    assert_eq!(runtime.status, corvus::model::pane::PaneStatus::Pending);

    let live_pane = app
        .workspace
        .tabs()
        .iter()
        .find_map(|tab| {
            let pane = tab.active_pane;
            app.runtimes
                .get(&pane)
                .filter(|rt| rt.status == corvus::model::pane::PaneStatus::Running)
                .map(|_| pane)
        })
        .expect("live pane");
    app.request_paste_text(live_pane, "echo hello\n");
    assert!(app.modal.is_some());
    app.modal_hit(ModalHit::ConfirmYes);
    assert!(app.modal.is_none());
    assert!(app.notice.is_some());
    let huge = "x".repeat(70_000);
    app.request_paste_text(live_pane, &huge);
    assert!(app.modal.is_none());
    assert!(app.notice.as_deref().is_some_and(|text| !text.is_empty()));
}
