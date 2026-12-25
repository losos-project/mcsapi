//! Whether a scrollbar is shown, hidden or fading between the two.

use std::{fmt::Debug, time::Duration};

use gpui::App;

use crate::scrollbars::{ScrollbarAutoHide, ShowScrollbar};

const SCROLLBAR_HIDE_DURATION: Duration = Duration::from_millis(400);
const SCROLLBAR_SHOW_DURATION: Duration = Duration::from_millis(50);

#[derive(Copy, Clone, PartialEq, Eq)]
pub(super) enum ShowBehavior {
    Always,
    Autohide,
    Never,
}

impl ShowBehavior {
    pub(super) fn from_setting(setting: ShowScrollbar, cx: &mut App) -> Self {
        match setting {
            ShowScrollbar::Never => Self::Never,
            ShowScrollbar::Auto => Self::Autohide,
            ShowScrollbar::System => {
                if cx.default_global::<ScrollbarAutoHide>().should_hide() {
                    Self::Autohide
                } else {
                    Self::Always
                }
            }
            ShowScrollbar::Always => Self::Always,
        }
    }
}

#[derive(PartialEq, Clone, Debug)]
pub(super) enum VisibilityState {
    Visible,
    Animating { showing: bool, delta: f32 },
    ThumbHidden,
    Hidden,
    Disabled,
}

pub(super) enum AnimationState {
    InProgress {
        current_delta: f32,
        animation_duration: Duration,
        showing: bool,
    },
    Stale,
}

pub(super) const DELTA_MAX: f32 = 1.0;

impl VisibilityState {
    pub(super) fn from_behavior(behavior: ShowBehavior) -> Self {
        match behavior {
            ShowBehavior::Always => Self::Visible,
            ShowBehavior::Never => Self::Disabled,
            ShowBehavior::Autohide => Self::for_show(),
        }
    }

    fn for_show() -> Self {
        Self::Animating {
            showing: true,
            delta: Default::default(),
        }
    }

    pub(super) fn for_autohide() -> Self {
        Self::Animating {
            showing: Default::default(),
            delta: Default::default(),
        }
    }

    pub(super) fn is_visible(&self) -> bool {
        matches!(
            self,
            Self::Visible | Self::Animating { .. } | Self::ThumbHidden
        )
    }

    #[inline]
    pub(super) fn is_disabled(&self) -> bool {
        *self == VisibilityState::Disabled
    }

    pub(super) fn animation_state(&self) -> Option<AnimationState> {
        match self {
            Self::ThumbHidden => Some(AnimationState::Stale),
            Self::Animating { showing, delta } => Some(AnimationState::InProgress {
                current_delta: *delta,
                animation_duration: if *showing {
                    SCROLLBAR_SHOW_DURATION
                } else {
                    SCROLLBAR_HIDE_DURATION
                },
                showing: *showing,
            }),
            _ => None,
        }
    }

    pub(super) fn set_delta(&mut self, new_delta: f32, keep_track_visible: bool) {
        match self {
            Self::Animating { showing, delta } if new_delta >= DELTA_MAX => {
                if *showing {
                    *self = Self::Visible;
                } else if keep_track_visible {
                    *self = Self::ThumbHidden;
                } else {
                    *self = Self::Hidden;
                }
            }
            Self::Animating { delta, .. } => *delta = new_delta,
            _ => {}
        }
    }

    pub(super) fn toggle_visible(&self, show_behavior: ShowBehavior) -> Self {
        match self {
            Self::Hidden | Self::ThumbHidden => {
                if show_behavior == ShowBehavior::Autohide {
                    Self::for_show()
                } else {
                    Self::Visible
                }
            }
            Self::Animating {
                showing: false,
                delta: progress,
            } => Self::Animating {
                showing: true,
                delta: DELTA_MAX - progress,
            },
            _ => self.clone(),
        }
    }
}
