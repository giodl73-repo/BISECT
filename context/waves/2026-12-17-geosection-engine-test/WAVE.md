# GeoSection engine-specific validation

The runner test checks default GeoSection behavior and local ratio ranking
with both engine configurations. For advanced tuning, it checks local
ratio ranking in the pure Rust build and the documented engine error in
the C FFI build. Production code is untouched.

The focused runner test passed with Cargo locked and offline, both with
default features and with --no-default-features.
