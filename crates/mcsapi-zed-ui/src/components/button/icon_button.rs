mod preview;
mod traits;

use super::button_like::{ButtonLike, ButtonStyle};
use crate::{Icon, IconWithIndicator, Indicator, prelude::*};
use crate::{IconName, IconSize};
use gpui::{AnyView, Hsla};

/// The shape of an [`IconButton`].
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Clone, Copy)]
pub enum IconButtonShape {
    Square,
    Wide,
}

#[derive(IntoElement, RegisterComponent)]
pub struct IconButton {
    base: ButtonLike,
    shape: IconButtonShape,
    icon: IconName,
    icon_size: IconSize,
    icon_color: Color,
    selected_icon: Option<IconName>,
    selected_icon_color: Option<Color>,
    selected_style: Option<ButtonStyle>,
    indicator: Option<Indicator>,
    indicator_border_color: Option<Hsla>,
    alpha: Option<f32>,
}

impl IconButton {
    pub fn new(id: impl Into<ElementId>, icon: IconName) -> Self {
        let mut this = Self {
            base: ButtonLike::new(id),
            shape: IconButtonShape::Wide,
            icon,
            icon_size: IconSize::default(),
            icon_color: Color::Default,
            selected_icon: None,
            selected_icon_color: None,
            selected_style: None,
            indicator: None,
            indicator_border_color: None,
            alpha: None,
        };
        this.base.base = this.base.base.debug_selector(|| format!("ICON-{icon:?}"));
        this
    }

    #[must_use]
    pub fn shape(mut self, shape: IconButtonShape) -> Self {
        self.shape = shape;
        self
    }

    /// Sets the label announced by assistive technology.
    ///
    /// Icon buttons have no visible text, so they should always set this for
    /// screen reader users. Often this matches the tooltip text.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.base = self.base.aria_label(label);
        self
    }

    /// Sets the expanded state reported to assistive technology, for buttons
    /// that control a popup (e.g. dropdown or disclosure triggers).
    #[must_use]
    pub fn aria_expanded(mut self, expanded: bool) -> Self {
        self.base = self.base.aria_expanded(expanded);
        self
    }

    /// Registers a handler for an accessibility action (e.g.
    /// [`gpui::accesskit::Action::Expand`]) dispatched by assistive technology.
    #[must_use]
    pub fn on_a11y_action(
        mut self,
        action: gpui::accesskit::Action,
        listener: impl FnMut(Option<&gpui::accesskit::ActionData>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_a11y_action(action, listener);
        self
    }

    #[must_use]
    pub fn icon_size(mut self, icon_size: IconSize) -> Self {
        self.icon_size = icon_size;
        self
    }

    #[must_use]
    pub fn active_background(mut self, background: Hsla) -> Self {
        self.base.active_background = Some(background);
        self
    }

    #[must_use]
    pub fn hover_background(mut self, background: Hsla) -> Self {
        self.base.hover_background = Some(background);
        self
    }

    #[must_use]
    pub fn icon_color(mut self, icon_color: Color) -> Self {
        self.icon_color = icon_color;
        self
    }

    #[must_use]
    pub fn alpha(mut self, alpha: f32) -> Self {
        self.alpha = Some(alpha);
        self
    }

    #[must_use]
    pub fn selected_icon(mut self, icon: impl Into<Option<IconName>>) -> Self {
        self.selected_icon = icon.into();
        self
    }

    #[must_use]
    pub fn on_right_click(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.base = self.base.on_right_click(handler);
        self
    }

    /// Sets the icon color used when the button is in a selected state.
    #[must_use]
    pub fn selected_icon_color(mut self, color: impl Into<Option<Color>>) -> Self {
        self.selected_icon_color = color.into();
        self
    }

    #[must_use]
    pub fn indicator(mut self, indicator: Indicator) -> Self {
        self.indicator = Some(indicator);
        self
    }

    #[must_use]
    pub fn indicator_border_color(mut self, color: Option<Hsla>) -> Self {
        self.indicator_border_color = color;

        self
    }

    /// Use the given callback to construct a new tooltip view when the mouse hovers over this
    /// button. The tooltip itself is also hoverable and won't disappear when the user moves the
    /// mouse into the tooltip, allowing it to contain interactive elements like links or buttons.
    #[must_use]
    pub fn hoverable_tooltip(
        mut self,
        tooltip: impl Fn(&mut Window, &mut App) -> AnyView + 'static,
    ) -> Self {
        self.base = self.base.hoverable_tooltip(tooltip);
        self
    }
}

impl RenderOnce for IconButton {
    #[allow(refining_impl_trait)]
    fn render(self, window: &mut Window, cx: &mut App) -> ButtonLike {
        let is_disabled = self.base.disabled;
        let is_selected = self.base.selected;

        let icon = self
            .selected_icon
            .filter(|_| is_selected)
            .unwrap_or(self.icon);

        let icon_color = if is_disabled {
            Color::Disabled
        } else if self.selected_style.is_some() && is_selected {
            self.selected_style.unwrap().into()
        } else if is_selected {
            self.selected_icon_color.unwrap_or(Color::Selected)
        } else {
            let base_color = self.icon_color.color(cx);
            Color::Custom(base_color.opacity(self.alpha.unwrap_or(1.0)))
        };

        let icon_element = Icon::new(icon).size(self.icon_size).color(icon_color);

        self.base
            .map(|this| match self.shape {
                IconButtonShape::Square => {
                    let size = self.icon_size.square(window, cx);
                    this.width(size).height(size.into())
                }
                IconButtonShape::Wide => this,
            })
            .child(match self.indicator {
                Some(indicator) => IconWithIndicator::new(icon_element, Some(indicator))
                    .indicator_border_color(self.indicator_border_color)
                    .into_any_element(),
                None => icon_element.into_any_element(),
            })
    }
}
