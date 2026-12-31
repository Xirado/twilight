use super::{ActionRow, FileDisplay, MediaGallery, Section, Separator, TextDisplay};
use crate::channel::message::component::{ComponentType, component_subset};
use serde::{Deserialize, Serialize};

/// A component representing a collapsible section that users can toggle to show/hide
/// nested components.
///
/// This is a V2 root component and cannot be nested inside other components.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct Collapsible {
    /// Optional identifier for the collapsible.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Collapsible items displayed in the collapsible section.
    pub items: Vec<CollapsibleItem>,
}

/// A single item within a [`Collapsible`] component.
///
/// Each item has a label, optional description, and contains child components
/// that are shown when the item is expanded.
///
/// [`Collapsible`]: super::Collapsible
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct CollapsibleItem {
    /// Label for the collapsible item.
    pub label: String,
    /// Optional description for the collapsible item.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Components displayed when the item is expanded.
    ///
    /// Only certain component types are allowed as children:
    /// [`ActionRow`], [`TextDisplay`], [`Section`], [`MediaGallery`],
    /// [`Separator`], and [`FileDisplay`].
    pub components: Vec<CollapsibleItemComponent>,
    /// Whether the item is expanded (open with child components visible) by default or not.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
}

component_subset! {
    /// A component that can be used as a child of a [`CollapsibleItem`].
    ///
    /// Only the following component types are allowed:
    /// - [`ActionRow`]
    /// - [`TextDisplay`]
    /// - [`Section`]
    /// - [`MediaGallery`]
    /// - [`Separator`]
    /// - [`FileDisplay`]
    ///
    /// [`CollapsibleItem`]: super::CollapsibleItem
    CollapsibleItemComponent {
        /// An action row component.
        ActionRow(ActionRow),
        /// A text display component.
        TextDisplay(TextDisplay),
        /// A section component.
        Section(Section),
        /// A media gallery component.
        MediaGallery(MediaGallery),
        /// A separator component.
        Separator(Separator),
        /// A file display component.
        File(FileDisplay),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use static_assertions::{assert_fields, assert_impl_all};
    use std::{fmt::Debug, hash::Hash};

    assert_fields!(Collapsible: id, items);
    assert_impl_all!(Collapsible: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_fields!(CollapsibleItem: label, description, components, expanded);
    assert_impl_all!(CollapsibleItem: Clone, Debug, Eq, Hash, PartialEq, Send, Sync);

    assert_impl_all!(
        CollapsibleItemComponent: Clone, Debug, Eq, Hash, PartialEq, Send, Sync
    );
}
