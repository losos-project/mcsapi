# mcsapi-gallery

A live gallery of every widget mcsapi apps can use: the shell widgets in
`mcsapi::widgets` and every component in `mcsapi-components-gpui`, each drawn in
its variants and states (sizes, disabled, checked, open, ...). Every control is interactive, and
the theme select in the header redraws everything under the desktop theme, a
light theme, or a violet one.

```console
$ cargo run -p mcsapi-gallery --features gpui
$ cargo run -p mcsapi-gallery --features gpui -- --theme light --search forms
$ cargo run -p mcsapi-gallery --features gpui -- "Alert Dialog"
```

The window is behind the `gpui` feature so CI and library users do not build
windowing crates; it needs the same system libraries as `mcsapi`'s `gpui`
feature and a Wayland session. Without the feature the crate is only the
list of specimens.

![Actions](screenshots/actions.png)
![Forms, light theme](screenshots/forms-light.png)
![Navigation, violet theme](screenshots/navigation-violet.png)
![Alert dialog, light theme](screenshots/alert-dialog-light.png)
![On-screen display](screenshots/on-screen-display.png)

## Adding a component

1. Add a `Specimen` to the matching module under `src/specimens/`, listing the
   public items it shows in `api`.
2. Add its renderer to `RENDERERS` in `src/gpui_gallery.rs`, keyed by the
   specimen's name. Draw each variant and state, using `row` and `rows` for
   labeled rows.

`cargo test -p mcsapi-gallery --features gpui` fails while a specimen has no
renderer or `mcsapi-components-gpui` exports an item that no specimen lists.
