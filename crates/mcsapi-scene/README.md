# mcsapi-scene

What [`mcsapi-compositor`](../mcsapi-compositor) draws a frame with: the
painter for canvases, the blur, the cursor, and the damage between one frame
and the next. It draws with [`mcsapi-gl`](../mcsapi-gl) in the context of
Smithay's renderer and knows nothing of the shell's state or of input.
