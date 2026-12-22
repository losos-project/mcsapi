# mcsapi-components

The egui widgets a compositor's own chrome still draws with: `Button`,
`Alert`, `Card`, `Progress`, `Spinner` and `NativeDialog`, styled through
[`Tokens`](src/tokens.rs).

Apps use [`mcsapi-components-gpui`](../mcsapi-components-gpui), which has the
whole library and its licensing notes. Nothing new belongs here: the crate goes
once the chrome is drawn with GPUI too.

shadcn/ui is © 2023 shadcn, used under the MIT License. The widgets here are
reimplementations in Rust and egui, not copies of the React source.
