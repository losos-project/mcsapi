# mcsapi-gl

The OpenGL that mcsapi draws with, as safe calls. It wraps
[`glow`](https://docs.rs/glow) and works in the context of Smithay's
`GlesRenderer`. With the `gbm` feature it also opens that renderer on a GBM
device.

It offers what `mcsapi-scene`, `mcsapi-protocols`, `mcsapi-kms` and
`mcsapi-compositor` use and nothing more. It decides nothing about what is
drawn. The crates that use it forbid unsafe code.
