# mcsapi-canvas

What an mcsapi compositor's chrome is painted on: boxes, borders, shadows,
lines, pictures and triangles in layers, what the pointer is on, and what a
screen reader is told. Text and controls are GPUI's, drawn offscreen by
[`smithay-gpui`](../smithay-gpui) and painted here as pictures.

It turns shapes into triangles and draws none itself, so it needs no graphics
card, and neither do its tests.
