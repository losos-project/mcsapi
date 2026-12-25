# mcsapi-shell

What a desktop shell implements to run under
[`mcsapi-compositor`](../mcsapi-compositor): the `Shell` trait, and the types it
speaks: placements, commands, key presses, gestures, workspaces and the
Skydive overlay's state. A shell depends on this crate alone, without the
compositor's rendering or input code.
