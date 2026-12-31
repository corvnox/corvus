// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;

#[test]
fn tree_finds_nodes_and_counts_roles() {
    let tree = A11yTree {
        nodes: vec![
            A11yNode {
                id: String::from("window"),
                role: A11yRole::Window,
                name: String::from("Corvus"),
                description: String::new(),
                expanded: None,
                selected: false,
                focused: true,
                bounds: None,
            },
            A11yNode {
                id: String::from("row"),
                role: A11yRole::TreeItem,
                name: String::from("Workspace"),
                description: String::new(),
                expanded: Some(true),
                selected: true,
                focused: false,
                bounds: Some(crate::geometry::Rect::new(0, 0, 24, 24)),
            },
        ],
    };
    assert!(tree.find("row").is_some());
    assert_eq!(tree.count(A11yRole::Window), 1);
    assert_eq!(tree.count(A11yRole::TreeItem), 1);
    assert_eq!(tree.find("window").map(|node| node.focused), Some(true));
}
