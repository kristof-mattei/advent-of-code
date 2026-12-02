#![expect(
    clippy::pub_use,
    reason = "the exported macros reach `pretty_assertions` through `$crate`"
)]

pub use pretty_assertions::assert_eq;
