//! What a field says of itself, and what an input method does to it.

use smithay::{
    reexports::wayland_protocols::wp::text_input::zv3::server::zwp_text_input_v3::{
        ChangeCause, ContentHint, ContentPurpose,
    },
    utils::{Logical, Rectangle},
};

/// What an enabled field last committed about itself, for an input method.
#[derive(Clone, Debug, PartialEq)]
pub struct Field {
    /// The text around the cursor, with the cursor's and the selection
    /// anchor's byte offsets in it.
    pub surrounding: Option<(String, u32, u32)>,
    /// What changed the text: the person, or the input method.
    pub cause: ChangeCause,
    /// How to treat the text.
    pub hint: ContentHint,
    /// What the field is for.
    pub purpose: ContentPurpose,
    /// The cursor, in the coordinates of the surface it entered.
    pub cursor: Option<Rectangle<i32, Logical>>,
}

impl Default for Field {
    fn default() -> Self {
        Self {
            surrounding: None,
            cause: ChangeCause::InputMethod,
            hint: ContentHint::None,
            purpose: ContentPurpose::Normal,
            cursor: None,
        }
    }
}

/// An input method's edit to the enabled field, applied in one `done`.
#[derive(Clone, Debug, Default)]
pub struct Edit {
    /// Text being composed, with the cursor's byte range in it.
    pub preedit: Option<(String, i32, i32)>,
    /// Text to put at the cursor.
    pub commit: Option<String>,
    /// Bytes to delete before and after the cursor.
    pub delete: Option<(u32, u32)>,
}
