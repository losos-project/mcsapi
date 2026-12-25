//! Adds scrollbars to an element that scrolls.

use gpui::{
    App, AppContext as _, Axis as ScrollbarAxis, Div, Entity, InteractiveElement, ParentElement,
    Stateful, StatefulInteractiveElement, Styled, Window, prelude::FluentBuilder as _,
};

use super::{
    ScrollAxes, ScrollableHandle, Scrollbars,
    state::{ScrollbarState, ScrollbarStateWrapper},
};

fn get_scrollbar_state<T>(
    mut config: Scrollbars<T>,
    caller_location: &'static std::panic::Location,
    window: &mut Window,
    cx: &mut App,
) -> Entity<ScrollbarStateWrapper<T>>
where
    T: ScrollableHandle,
{
    let element_id = config.id.take().unwrap_or_else(|| caller_location.into());
    let track_color = config.track_color;
    let has_border = config.border;
    let reveal_policy = config.reveal_policy;

    let state = window.use_keyed_state(element_id, cx, |_, cx| {
        let parent_id = cx.entity_id();
        ScrollbarStateWrapper(cx.new(|cx| ScrollbarState::new_from_config(config, parent_id, cx)))
    });

    state.update(cx, |state, cx| {
        state.0.update(cx, |state, _cx| {
            state.update_colors(track_color, has_border);
            state.reveal_policy = reveal_policy;
        })
    });
    state
}

pub trait WithScrollbar: Sized {
    type Output;

    fn custom_scrollbars<T>(
        self,
        config: Scrollbars<T>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Output
    where
        T: ScrollableHandle;

    // TODO: account for these cases properly
    // #[track_caller]
    // fn horizontal_scrollbar(self, window: &mut Window, cx: &mut App) -> Self::Output {
    //     self.custom_scrollbars(
    //         Scrollbars::new(ScrollAxes::Horizontal).ensure_id(core::panic::Location::caller()),
    //         window,
    //         cx,
    //     )
    // }

    // #[track_caller]
    // fn vertical_scrollbar(self, window: &mut Window, cx: &mut App) -> Self::Output {
    //     self.custom_scrollbars(
    //         Scrollbars::new(ScrollAxes::Vertical).ensure_id(core::panic::Location::caller()),
    //         window,
    //         cx,
    //     )
    // }

    #[track_caller]
    fn vertical_scrollbar_for<ScrollHandle: ScrollableHandle + Clone>(
        self,
        scroll_handle: &ScrollHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Output {
        self.custom_scrollbars(
            Scrollbars::new(ScrollAxes::Vertical)
                .tracked_scroll_handle(scroll_handle)
                .ensure_id(core::panic::Location::caller()),
            window,
            cx,
        )
    }
}

impl WithScrollbar for Stateful<Div> {
    type Output = Self;

    #[track_caller]
    fn custom_scrollbars<T>(
        self,
        config: Scrollbars<T>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Output
    where
        T: ScrollableHandle,
    {
        render_scrollbar(
            get_scrollbar_state(config, std::panic::Location::caller(), window, cx),
            self,
            cx,
        )
    }
}

impl WithScrollbar for Div {
    type Output = Stateful<Div>;

    #[track_caller]
    fn custom_scrollbars<T>(
        self,
        config: Scrollbars<T>,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::Output
    where
        T: ScrollableHandle,
    {
        let scrollbar = get_scrollbar_state(config, std::panic::Location::caller(), window, cx);
        // We know this ID stays consistent as long as the element is rendered for
        // consecutive frames, which is sufficient for our use case here
        let scrollbar_entity_id = scrollbar.entity_id();

        render_scrollbar(
            scrollbar,
            self.id(("track-scroll", scrollbar_entity_id)),
            cx,
        )
    }
}

fn render_scrollbar<T>(
    scrollbar: Entity<ScrollbarStateWrapper<T>>,
    div: Stateful<Div>,
    cx: &App,
) -> Stateful<Div>
where
    T: ScrollableHandle,
{
    let state = &scrollbar.read(cx).0;

    div.when_some(state.read(cx).handle_to_track(), |this, handle| {
        this.track_scroll(handle).when_some(
            state.read(cx).visible_axes(),
            |this, axes| match axes {
                ScrollAxes::Horizontal => this.overflow_x_scroll(),
                ScrollAxes::Vertical => this.overflow_y_scroll(),
                ScrollAxes::Both => this.overflow_scroll(),
            },
        )
    })
    .when_some(
        state
            .read(cx)
            .space_to_reserve_for(ScrollbarAxis::Horizontal),
        |this, space| this.pb(space),
    )
    .when_some(
        state.read(cx).space_to_reserve_for(ScrollbarAxis::Vertical),
        |this, space| this.pr(space),
    )
    .child(state.clone())
}
