# smithay-gpui

GPUI inside a Smithay compositor.

GPUI draws only into windows it opens itself, as a client of a display
server, so a compositor cannot paint a GPUI view in its own frame. This crate
is a GPUI platform with no display server: the compositor starts a `Runtime`,
which runs a GPUI app on a thread of its own, and every window the app opens
is drawn offscreen. The compositor gets each picture as a `Frame` of RGBA
pixels to texture and place wherever its chrome, decorations or wallpaper go,
and sends pointer and key events back as `Request`s.

```
compositor thread                          GPUI thread
     Event::FrameWanted  <───────────────  a view changed
     Request::Tick       ───────────────>  GPUI builds the scene
     Event::Frame        <───────────────  wgpu draws it, the picture is read back
     Request::Input      ───────────────>  the view's handlers run
```

- **One frame per vblank.** A window asks for a frame with `FrameWanted`; the
  compositor answers with a `Tick` when it draws next. A window that has not
  changed costs nothing.
- **On the processor, if the host says so.** GPUI's own wgpu renderer draws
  into a texture that is read back. It takes a GPU where it finds one, unless
  the host has loaded another driver first, with `Runtime::load_driver`.
  `mcsapi-compositor` loads Mesa's software Vulkan (lavapipe) that way, and
  the GPU stays free for other jobs.
- **See-through windows.** GPUI's headless renderer draws no alpha, so a
  window that asks for a transparent background is drawn twice, over black and
  over white, and the difference is its transparency. One that paints a
  backdrop of a single colour itself is drawn once and gets that colour, the
  one of its top left pixel, made see-through (`Frame::see_through`).
- **What is in a window is told too.** `Event::Access` carries GPUI's AccessKit
  tree when it changes, for the compositor's own accessibility tree.
- **Everything else is GPUI's headless Linux platform**: its executors, text
  shaping, clipboard and timers. Only windows, displays and the cursor differ.

Everything needs the `gpui` feature, which needs Wayland and Vulkan system
libraries; without it the crate is empty. GPUI keeps its offscreen renderer
behind its `bench-support` feature, so the feature turns that on.

`mcsapi-compositor`'s `gpui` feature is the compositor half; see its README
and the `gpui_bar` example.

## Not done

The change that finishes a point ticks it and leaves it here.

- [ ] Show the cursor shape. It arrives as `Event::Cursor`, but the compositor
      does not show it yet.
- [ ] Negotiate a fractional scale, and a scale for each output. A window has one
      scale, set by the compositor.
- [ ] Apply a popup's constraint adjustment. It says where it hangs
      (`Event::Opened::popup`), and the shell slides or flips what runs off.
- [ ] Share the wgpu device and the glyph atlas between windows. Each makes its
      own.
