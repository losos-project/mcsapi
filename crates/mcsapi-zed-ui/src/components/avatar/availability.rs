//! The dot on an [`super::Avatar`] that says whether a collaborator is free or busy.

use crate::prelude::*;
use gpui::{Hsla, IntoElement, Styled};

/// Represents the availability status of a collaborator.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum CollaboratorAvailability {
    Free,
    Busy,
}

/// Represents the availability and presence status of a collaborator.
#[derive(IntoElement)]
pub struct AvatarAvailabilityIndicator {
    availability: CollaboratorAvailability,
    avatar_size: Option<Pixels>,
    border_color: Option<Hsla>,
}

impl AvatarAvailabilityIndicator {
    /// Creates a new indicator
    #[must_use]
    pub fn new(availability: CollaboratorAvailability) -> Self {
        Self {
            availability,
            avatar_size: None,
            border_color: None,
        }
    }

    /// Sets the size of the [`Avatar`](crate::Avatar) this indicator appears on.
    #[must_use]
    pub fn avatar_size(mut self, size: impl Into<Option<Pixels>>) -> Self {
        self.avatar_size = size.into();
        self
    }

    #[must_use]
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self
    }
}

impl RenderOnce for AvatarAvailabilityIndicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let avatar_size = self.avatar_size.unwrap_or_else(|| window.rem_size());

        // HACK: non-integer sizes result in oval indicators.
        let indicator_size = (avatar_size * 0.4).round();

        let border_width = if self.border_color.is_some() {
            px(2.)
        } else {
            px(0.)
        };
        let container_size = indicator_size + border_width * 2.;

        div()
            .absolute()
            .bottom(-border_width)
            .right(-border_width)
            .size(container_size)
            .rounded(container_size)
            .when_some(self.border_color, |this, color| {
                this.border(border_width).border_color(color)
            })
            .bg(match self.availability {
                CollaboratorAvailability::Free => cx.theme().status().created,
                CollaboratorAvailability::Busy => cx.theme().status().deleted,
            })
    }
}
