use serde::{Deserialize, Serialize};

use crate::channel::message::component::{
    Button, OverflowMenu, SelectMenu, TextInput, component_subset,
};

/// Non-interactive [`Component`] container of other (non action row) components.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct ActionRow {
    /// List of components in the action row.
    pub components: Vec<ActionRowComponent>,
    /// Optional identifier for the action row.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

component_subset! {
    /// A component that can be used as a child of an [`ActionRow`].
    ActionRowComponent {
        /// A button component.
        Button(Button),
        /// A select menu component.
        SelectMenu(SelectMenu),
        /// A text input component
        TextInput(TextInput),
        /// An overflow menu
        OverflowMenu(OverflowMenu),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(ActionRow: components, id);
    assert_impl_all!(ActionRow: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);
}
