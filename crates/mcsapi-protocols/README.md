# mcsapi-protocols

The Wayland protocols [`mcsapi-compositor`](../mcsapi-compositor) speaks that
Smithay does not: output configuration, power and gamma, window and
workspace lists, screen and window capture, text input and input methods,
background blur and tearing hints.

Each works as Smithay's own do. The compositor keeps the protocol's state,
implements its handler trait, and delegates the protocol's objects to the
state type.
