use serde::{Deserialize, Serialize};

use crate::channel::message::component::{
    ActionRow, Collapsible, FileDisplay, MediaGallery, Section, Separator, TextDisplay,
    component_subset,
};

/// A Container is a top-level layout component that holds up to 10
/// [`ContainerComponent`]s. Containers are visually distinct from surrounding
/// [`Component`]s and have an optional customizable color bar.
///
/// Containers are only available in messages.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct Container {
    /// Color for the accent on the container as RGB from `0x000000` to `0xFFFFFF`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub accent_color: Option<Option<u32>>,
    /// Up to 10 [`ContainerComponent`]s.
    pub components: Vec<ContainerComponent>,
    /// Optional identifier for the container.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
    /// Whether the container should be a spoiler (or blurred out). Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spoiler: Option<bool>,
}

component_subset! {
    /// A component that can be placed in a [`Container`].
    ContainerComponent {
        /// an action row.
        ActionRow(ActionRow),
        /// a section.
        Section(Section),
        /// a text display.
        TextDisplay(TextDisplay),
        /// a media gallery.
        MediaGallery(MediaGallery),
        /// a file display.
        File(FileDisplay),
        /// a separator.
        Separator(Separator),
        /// a collapsible.
        Collapsible(Collapsible),
    }
}
