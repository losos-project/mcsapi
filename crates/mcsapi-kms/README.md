# mcsapi-kms

The bare seat for [`mcsapi-compositor`](../mcsapi-compositor): DRM/KMS output,
libinput input, and seat access through libseat. The compositor uses it
behind its `kms` feature, when there is no other session to draw a window
in: a greeter, or a desktop started from a login.
