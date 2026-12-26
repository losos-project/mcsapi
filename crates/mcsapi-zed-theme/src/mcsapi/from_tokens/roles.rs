//! The roles that an mcsapi theme's tokens play in Zed's colours.

use std::sync::Arc;

use mcsapi_theme::{Color, Tokens};

use super::hsla;
use crate::{AccentColors, PlayerColor, PlayerColors, StatusColors, ThemeColors};

/// Contrast text and icons in an accent color need against the background:
/// WCAG 2's minimum for body text.
pub(super) const ACCENT_TEXT_CONTRAST: f32 = 4.5;

/// An mcsapi theme's tokens, with the colours that are mixed from them.
pub(super) struct TokenRoles<'a> {
    tokens: &'a Tokens,
    transparent: Color,
    accent_text: Color,
    placeholder: Color,
    disabled_text: Color,
    pressed: Color,
}

impl<'a> TokenRoles<'a> {
    pub(super) fn new(tokens: &'a Tokens) -> Self {
        let muted_text = tokens.muted_foreground;
        Self {
            tokens,
            transparent: tokens.background.with_alpha(0),
            accent_text: tokens
                .primary
                .legible_on(tokens.background, ACCENT_TEXT_CONTRAST),
            placeholder: muted_text.mix(tokens.background, 0.25),
            disabled_text: muted_text.mix(tokens.background, 0.45),
            pressed: tokens.hover.mix(tokens.foreground, 0.08),
        }
    }

    /// Borders, surfaces and the elements on them.
    pub(super) fn color_elements(&self, colors: &mut ThemeColors) {
        let t = self.tokens;
        colors.border = hsla(t.border);
        colors.border_variant = hsla(t.border.mix(t.background, 0.5));
        colors.border_focused = hsla(t.ring);
        colors.border_selected = hsla(t.primary);
        colors.border_transparent = hsla(self.transparent);
        colors.border_disabled = hsla(t.border.mix(t.background, 0.5));

        // shadcn/ui draws popovers and cards with the same fill, so Zed's
        // elevated surfaces (menus, popovers, modals) use the card color.
        colors.elevated_surface_background = hsla(t.card);
        colors.surface_background = hsla(t.muted);
        colors.background = hsla(t.background);

        colors.element_background = hsla(t.secondary);
        colors.element_hover = hsla(t.hover);
        colors.element_active = hsla(self.pressed);
        colors.element_selected = hsla(t.hover);
        colors.element_selection_background = hsla(t.selection);
        colors.element_disabled = hsla(t.muted.mix(t.background, 0.5));
        colors.drop_target_background = hsla(t.selection);
        colors.drop_target_border = hsla(t.primary);

        colors.ghost_element_background = hsla(self.transparent);
        colors.ghost_element_hover = hsla(t.hover);
        colors.ghost_element_active = hsla(self.pressed);
        colors.ghost_element_selected = hsla(t.hover);
        colors.ghost_element_disabled = hsla(self.transparent);
    }

    /// Text and icons.
    pub(super) fn color_text(&self, colors: &mut ThemeColors) {
        let t = self.tokens;
        colors.text = hsla(t.foreground);
        colors.text_muted = hsla(t.muted_foreground);
        colors.text_placeholder = hsla(self.placeholder);
        colors.text_disabled = hsla(self.disabled_text);
        colors.text_accent = hsla(self.accent_text);
        colors.icon = hsla(t.foreground);
        colors.icon_muted = hsla(t.muted_foreground);
        colors.icon_disabled = hsla(self.disabled_text);
        colors.icon_placeholder = hsla(self.placeholder);
        colors.icon_accent = hsla(self.accent_text);
        colors.link_text_hover = hsla(self.accent_text);
    }

    /// The bars, tabs and panels around the content.
    pub(super) fn color_bars_and_panels(&self, colors: &mut ThemeColors) {
        let t = self.tokens;
        // The shell draws bars and panels on the raised surface and content on the
        // background, like derisk's own chrome.
        colors.status_bar_background = hsla(t.muted);
        colors.title_bar_background = hsla(t.muted);
        colors.title_bar_inactive_background = hsla(t.muted.mix(t.background, 0.5));
        colors.toolbar_background = hsla(t.background);
        colors.tab_bar_background = hsla(t.muted);
        colors.tab_inactive_background = hsla(t.muted);
        colors.tab_active_background = hsla(t.background);
        colors.panel_background = hsla(t.muted);
        colors.panel_focused_border = hsla(t.ring);
        colors.panel_indent_guide = hsla(t.border.mix(t.background, 0.5));
        colors.panel_indent_guide_hover = hsla(t.border);
        colors.panel_indent_guide_active = hsla(t.muted_foreground);
        colors.panel_overlay_background = hsla(t.card);
        colors.panel_overlay_hover = hsla(t.hover);
        colors.pane_focused_border = hsla(t.ring);
        colors.pane_group_border = hsla(t.border);
        colors.search_match_background = hsla(t.selection);
        colors.search_active_match_background = hsla(t.primary.with_alpha(0x88));
    }

    /// Scrollbars.
    pub(super) fn color_scrollbars(&self, colors: &mut ThemeColors) {
        let t = self.tokens;
        colors.scrollbar_thumb_background = hsla(t.muted_foreground.with_alpha(0x4d));
        colors.scrollbar_thumb_hover_background = hsla(t.muted_foreground.with_alpha(0x80));
        colors.scrollbar_thumb_active_background = hsla(t.muted_foreground.with_alpha(0xb3));
        colors.scrollbar_thumb_border = hsla(self.transparent);
        colors.scrollbar_track_background = hsla(self.transparent);
        colors.scrollbar_track_border = hsla(self.transparent);
    }

    /// Editors and terminals.
    pub(super) fn color_content(&self, colors: &mut ThemeColors) {
        let t = self.tokens;
        colors.editor_foreground = hsla(t.foreground);
        colors.editor_background = hsla(t.background);
        colors.editor_gutter_background = hsla(t.background);
        colors.editor_line_number = hsla(t.muted_foreground);
        colors.editor_active_line_number = hsla(t.foreground);
        colors.terminal_background = hsla(t.background);
        colors.terminal_foreground = hsla(t.foreground);
    }

    /// Errors, hints and other states.
    pub(super) fn color_status(&self, status: &mut StatusColors) {
        let t = self.tokens;
        status.error = hsla(t.destructive.legible_on(t.background, ACCENT_TEXT_CONTRAST));
        status.error_background = hsla(t.destructive.with_alpha(0x40));
        status.error_border = hsla(t.destructive);
        status.deleted = status.error;
        status.info = hsla(self.accent_text);
        status.info_background = hsla(t.selection);
        status.info_border = hsla(t.primary);
        status.hint = hsla(t.muted_foreground);
        status.hint_background = hsla(t.muted);
        status.hint_border = hsla(t.border);
        status.hidden = hsla(self.disabled_text);
        status.ignored = hsla(self.disabled_text);
    }

    /// The local player, who is the user.
    pub(super) fn color_local_player(&self, player: &mut PlayerColors) {
        let t = self.tokens;
        // Their cursor and selection follow the accent like every other mcsapi selection.
        let local = PlayerColor {
            cursor: hsla(t.primary),
            background: hsla(t.primary),
            selection: hsla(t.selection),
        };
        if let Some(first) = player.0.first_mut() {
            *first = local;
        } else {
            player.0.push(local);
        }
    }

    /// The primary colour, then mcsapi's accents where they can be read.
    pub(super) fn accents(&self) -> AccentColors {
        let background = self.tokens.background;
        let named = mcsapi_theme::ACCENTS
            .iter()
            .map(|(_, accent)| hsla(accent.legible_on(background, 3.0)));
        let primary = std::iter::once(hsla(self.tokens.primary));
        AccentColors(primary.chain(named).collect::<Arc<[_]>>())
    }
}
