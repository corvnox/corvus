// SPDX-License-Identifier: GPL-3.0-or-later

//! Host OS accessibility bridge contract with safe fallback validation.

use crate::app::state::CorvusApp;
use crate::platform::HostKind;
use crate::ui::a11y::A11yTree;

const MAX_BRIDGE_NODES: usize = 4096;

/// Host accessibility bridge contract (AT-SPI / UIA / NSAccessibility seam).
pub trait SystemA11yBridge {
    /// Native backend name for diagnostics/parity tests.
    fn backend(&self) -> &'static str;
    /// Publishes one semantic tree snapshot; returns published node count.
    fn publish(&mut self, tree: &A11yTree) -> Result<usize, String>;
}

/// Safe host bridge implementation that validates bounded semantic trees.
#[derive(Debug, Default)]
pub struct A11yBridge {
    /// Number of successful publish calls.
    pub published: usize,
    /// Node count of the last successful publish.
    pub last_nodes: usize,
}

impl SystemA11yBridge for A11yBridge {
    fn backend(&self) -> &'static str {
        match crate::platform::host() {
            HostKind::Linux => "at-spi",
            HostKind::Windows => "uia",
            HostKind::Macos => "nsaccessibility",
        }
    }

    fn publish(&mut self, tree: &A11yTree) -> Result<usize, String> {
        if tree.nodes.is_empty() {
            return Err(String::from("empty accessibility tree"));
        }
        if tree.nodes.len() > MAX_BRIDGE_NODES {
            return Err(String::from("accessibility tree exceeds node bound"));
        }
        self.published = self.published.saturating_add(1);
        self.last_nodes = tree.nodes.len();
        Ok(tree.nodes.len())
    }
}

impl CorvusApp {
    /// Builds the semantic tree and publishes it through a host bridge.
    pub fn publish_accessibility(
        &self,
        bridge: &mut dyn SystemA11yBridge,
    ) -> Result<usize, String> {
        let tree = self.accessibility_tree();
        bridge.publish(&tree)
    }
}
