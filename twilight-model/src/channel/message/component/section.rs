use crate::channel::message::component::{
    Button, OverflowMenu, TextDisplay, Thumbnail, component_subset,
};

use serde::{Deserialize, Serialize};

/// A component representing a section of a message.
#[derive(Clone, Debug, Eq, Hash, PartialEq, Deserialize, Serialize)]
pub struct Section {
    /// An accessory component for this section.
    pub accessory: Box<SectionAccessoryComponent>,
    /// One to three ['SectionComponent']s.
    pub components: Vec<SectionComponent>,
    /// Optional identifier for the section.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i32>,
}

component_subset! {
    /// component that can used as the accessory in a [`Section`].
    SectionAccessoryComponent {
        /// a thumbnail.
        Thumbnail(Thumbnail),
        /// a button.
        Button(Button),
        /// an overflow menu.
        OverflowMenu(OverflowMenu),
    }
}

component_subset! {
    /// component that can be used as a child in a [`Section`].
    SectionComponent {
        /// a text display.
        TextDisplay(TextDisplay),
    }
}
