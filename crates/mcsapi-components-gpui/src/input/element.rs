//! Painting a [`TextInput`]: its lines, selection and cursor.

use gpui::{
    App, Bounds, ElementId, ElementInputHandler, Entity, GlobalElementId, LayoutId, PaintQuad,
    Pixels, ShapedLine, SharedString, Style, TextAlign, TextRun, UnderlineStyle, Window, fill,
    point, prelude::*, px, relative, size,
};

use super::TextInput;
use crate::{Metrics, Tokens};

/// Paints the lines, selection, and cursor of a [`TextInput`].
pub(super) struct TextElement {
    pub(super) input: Entity<TextInput>,
}

pub(super) struct PrepaintState {
    lines: Vec<(usize, ShapedLine)>,
    quads: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
}

impl IntoElement for TextElement {
    type Element = Self;

    fn into_element(self) -> Self::Element {
        self
    }
}

impl Element for TextElement {
    type RequestLayoutState = ();
    type PrepaintState = PrepaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let lines = self.input.read(cx).line_count();
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = (window.line_height() * lines as f32).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let tokens = Tokens::get(cx);
        let input = self.input.read(cx);
        let style = window.text_style();
        let font_size = style.font_size.to_pixels(window.rem_size());
        let line_height = window.line_height();
        let placeholder = input.content.is_empty();
        let text = if placeholder {
            input.placeholder.to_string()
        } else {
            input.display_text()
        };
        let color = if placeholder {
            tokens.muted_foreground
        } else {
            style.color
        };
        let marked = input
            .marked_range
            .as_ref()
            .map(|range| input.to_display(range.start)..input.to_display(range.end));

        let mut lines = Vec::new();
        let mut start = 0;
        for line_text in text.split('\n') {
            let end = start + line_text.len();
            let run = TextRun {
                len: line_text.len(),
                font: style.font(),
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            };
            let runs = match &marked {
                Some(marked) if marked.start < end && marked.end > start => {
                    let a = marked.start.max(start) - start;
                    let b = marked.end.min(end) - start;
                    [
                        TextRun {
                            len: a,
                            ..run.clone()
                        },
                        TextRun {
                            len: b - a,
                            underline: Some(UnderlineStyle {
                                color: Some(color),
                                thickness: px(1.0),
                                wavy: false,
                            }),
                            ..run.clone()
                        },
                        TextRun {
                            len: line_text.len() - b,
                            ..run
                        },
                    ]
                    .into_iter()
                    .filter(|run| run.len > 0)
                    .collect()
                }
                _ => vec![run],
            };
            let shaped = window.text_system().shape_line(
                SharedString::from(line_text.to_owned()),
                Metrics::text(font_size, placeholder),
                &runs,
                None,
            );
            // Line starts are kept as content offsets.
            let content_start = if placeholder {
                0
            } else {
                input.offset_from_display(start)
            };
            lines.push((content_start, shaped));
            start = end + 1;
        }

        let selection = input.to_display(input.selected_range.start)
            ..input.to_display(input.selected_range.end);
        let cursor_at = input.to_display(input.cursor_offset());
        let mut quads = Vec::new();
        let mut cursor = None;
        for (row, (line_start, shaped)) in lines.iter().enumerate() {
            let line_start = if placeholder {
                0
            } else {
                input.to_display(*line_start)
            };
            let line_end = line_start + shaped.text.len();
            let top = bounds.top() + line_height * row as f32;
            if !selection.is_empty() && selection.start <= line_end && selection.end >= line_start {
                let a = selection.start.max(line_start) - line_start;
                let b = selection.end.min(line_end) - line_start;
                let mut right = bounds.left() + shaped.x_for_index(b);
                if selection.end > line_end {
                    // Show the selected line break.
                    right += px(6.0);
                }
                quads.push(fill(
                    Bounds::from_corners(
                        point(bounds.left() + shaped.x_for_index(a), top),
                        point(right, top + line_height),
                    ),
                    tokens.primary.opacity(0.35),
                ));
            }
            let on_line = cursor_at >= line_start && cursor_at <= line_end;
            if selection.is_empty() && cursor.is_none() && (placeholder || on_line) {
                let x = if placeholder {
                    px(0.0)
                } else {
                    shaped.x_for_index(cursor_at - line_start)
                };
                cursor = Some(fill(
                    Bounds::new(point(bounds.left() + x, top), size(px(1.5), line_height)),
                    tokens.foreground,
                ));
            }
        }
        PrepaintState {
            lines,
            quads,
            cursor,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&gpui::InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.input.read(cx).focus_handle.clone();
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );
        for quad in prepaint.quads.drain(..) {
            window.paint_quad(quad);
        }
        let line_height = window.line_height();
        for (row, (_, line)) in prepaint.lines.iter().enumerate() {
            let origin = point(bounds.left(), bounds.top() + line_height * row as f32);
            line.paint(origin, line_height, TextAlign::Left, None, window, cx)
                .ok();
        }
        if focus_handle.is_focused(window)
            && let Some(cursor) = prepaint.cursor.take()
        {
            window.paint_quad(cursor);
        }
        let lines = std::mem::take(&mut prepaint.lines);
        let placeholder = self.input.read(cx).content.is_empty();
        self.input.update(cx, |input, _| {
            input.lines = if placeholder { Vec::new() } else { lines };
            input.last_bounds = Some(bounds);
            input.line_height = line_height;
        });
    }
}
