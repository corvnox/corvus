// SPDX-License-Identifier: GPL-3.0-or-later

//! Model identifiers shared across Corvus modules.

use std::fmt;

macro_rules! id_type {
    ($name:ident, $label:literal) => {
        /// Stable model identifier.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u32);

        impl $name {
            /// Creates an identifier; zero is normalized away by allocation.
            #[must_use]
            pub const fn new(raw: u32) -> Self {
                Self(raw)
            }

            /// Raw numeric value for persistence and tests.
            #[must_use]
            pub const fn get(self) -> u32 {
                self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(formatter, "{}#{}", $label, self.0)
            }
        }
    };
}

id_type!(WorkspaceId, "workspace");
id_type!(TabId, "tab");
id_type!(PaneId, "pane");
id_type!(SplitId, "split");
