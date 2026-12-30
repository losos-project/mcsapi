# mcsapi-client-memory

Copies pictures out of and into the shared memory (`wl_shm`) of Wayland
clients. The client can write to that memory, or cut its file short, at any
moment. So the bytes are only ever copied, with atomic reads and writes, and
no reference to them leaves this crate.

The crates that use it forbid unsafe code.
