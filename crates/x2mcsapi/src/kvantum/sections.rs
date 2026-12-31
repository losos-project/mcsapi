//! One `[section]` of the configuration, and those of views and popups.

use std::fmt::{Display, Write as _};

use crate::{Rgba, Style};

/// The settings of one kind of widget.
#[derive(Clone, Debug)]
pub(super) struct Section(String);

impl Section {
    /// A section that takes nothing from another.
    pub(super) fn plain(name: &str) -> Self {
        Self(format!("[{name}]\n"))
    }

    /// A section that takes what it does not set from push buttons.
    pub(super) fn of(name: &str) -> Self {
        Self::plain(name).set("inherits", "PanelButtonCommand")
    }

    pub(super) fn set(mut self, key: &str, value: impl Display) -> Self {
        let _ = writeln!(self.0, "{key}={value}");
        self
    }

    /// Draws `element` behind the widget, in a frame `size` wide.
    pub(super) fn panel(self, element: &str, size: f32) -> Self {
        let sides = ["top", "bottom", "left", "right"];
        let framed = self
            .set("frame", true)
            .set("frame.element", element)
            .set("interior", true)
            .set("interior.element", element);
        sides.into_iter().fold(framed, |section, side| {
            section.set(&format!("frame.{side}"), size.max(1.0))
        })
    }

    /// Draws nothing behind the widget.
    fn bare(self) -> Self {
        self.set("frame", false).set("interior", false)
    }

    /// Text in `colour`, whatever the widget's state.
    pub(super) fn text(self, colour: Rgba) -> Self {
        let states = ["normal", "focus", "press", "toggle"];
        states.into_iter().fold(self, |section, state| {
            section.set(&format!("text.{state}.color"), colour)
        })
    }

    /// Keeps text `room` away from the edges, top and side. The frame takes
    /// its part of that, so that round corners do not make a widget larger.
    pub(super) fn margins(self, room: [f32; 2], frame: f32) -> Self {
        let [vertical, horizontal] = room.map(|room| (room - frame).max(0.0));
        self.set("text.margin.top", vertical)
            .set("text.margin.bottom", vertical)
            .set("text.margin.left", horizontal)
            .set("text.margin.right", horizontal)
    }

    pub(super) fn finish(self) -> String {
        self.0 + "\n"
    }
}

impl Style {
    /// Tool bars, menu bars, sliders and scroll bars.
    pub(super) fn kv_bars(&self) -> String {
        let item = self.item_radius();
        let bar = Self::KV_BAR / 2.0;
        let scroll = Self::KV_SCROLL / 2.0;
        let strip = |name: &str, element: &str| {
            Section::of(name)
                .set("frame", false)
                .set("interior.element", element)
        };
        [
            strip("Toolbar", "toolbar")
                .set("indicator.element", "toolbar")
                .set("indicator.size", 8)
                .set("text.margin", 0),
            strip("MenuBar", "menubar"),
            Section::of("MenuBarItem")
                .panel("menubaritem", item)
                .margins([5.0, 8.0], item),
            strip("TitleBar", "titlebar")
                .set("indicator.element", "mdi")
                .set("indicator.size", 14),
            Section::plain("StatusBar").bare(),
            strip("Window", "window"),
            Section::of("Slider").panel("slider", bar),
            strip("SliderCursor", "slidercursor"),
            Section::of("Progressbar")
                .panel("progress", bar)
                .set("text.margin", 0),
            Section::of("ProgressbarContents").panel("progress-pattern", bar),
            Section::of("Scrollbar").set("indicator.size", 10),
            Section::of("ScrollbarSlider")
                .panel("scrollbarslider", scroll)
                .set("indicator.size", 0),
            Section::of("ScrollbarGroove").bare(),
            Section::plain("SizeGrip").set("indicator.element", "resize-grip"),
            Section::of("Splitter")
                .bare()
                .set("indicator.element", "splitter-grip")
                .set("indicator.size", 32),
        ]
        .map(Section::finish)
        .concat()
    }

    /// Lists, tabs, and the frames around parts of a window.
    pub(super) fn kv_views(&self) -> String {
        let muted = self.palette().muted_foreground;
        let foreground = self.palette().foreground;
        let (item, control) = (self.item_radius(), self.geometry.control_radius);
        [
            Section::of("ItemView")
                .panel("itemview", item)
                .margins([5.0, 7.0], item),
            Section::of("HeaderSection")
                .panel("header", item)
                .text(muted)
                .margins([6.0, 8.0], item),
            Section::of("TreeExpander")
                .set("indicator.element", "tree")
                .set("indicator.size", 12),
            Section::of("Tab")
                .panel("tab", item)
                .text(muted)
                .set("text.toggle.color", foreground)
                .set("text.focus.color", foreground)
                .set("indicator.element", "tab")
                .set("indicator.size", 14)
                .margins([6.0, 12.0], item),
            Section::of("TabFrame").panel("tabframe", control),
            Section::of("TabBarFrame").bare(),
            Section::of("ToolboxTab").margins([8.0, 12.0], control),
            Section::of("GenericFrame")
                .panel("common", Self::KV_FRAME)
                .set("interior", false),
            Section::of("GroupBox")
                .panel("groupbox", control)
                .set("interior", false)
                .text(muted)
                .margins([10.0, 10.0], control),
            Section::of("Dock").bare(),
            Section::of("DockTitle")
                .bare()
                .text(muted)
                .margins([4.0, 6.0], 0.0),
        ]
        .map(Section::finish)
        .concat()
    }

    /// Menus and tooltips.
    pub(super) fn kv_popups(&self) -> String {
        let geometry = &self.geometry;
        [
            Section::of("Menu").panel("menu", geometry.card_radius),
            Section::of("MenuItem")
                .panel("menuitem", self.item_radius())
                .set("indicator.element", "menuitem")
                .margins([5.0, 10.0], self.item_radius()),
            Section::of("ToolTip")
                .panel("tooltip", geometry.control_radius)
                .margins([7.0, 9.0], geometry.control_radius),
        ]
        .map(Section::finish)
        .concat()
    }
}
