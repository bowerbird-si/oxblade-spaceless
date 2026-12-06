//! Rust port of [`hedronium/spaceless-blade`]: remove whitespace between HTML tags with the `@spaceless`
//! directive for [oxblade].
//!
//! Community package, not affiliated with Laravel.
//!
//! Upstream: <https://github.com/Hedronium/SpacelessBlade>
//!
//! [`spaceless`] is the replacement the directives apply, and needs no feature. With the `blade`
//! feature (the default), `blade::register` adds `@spaceless` and `@endspaceless` to a Blade
//! environment; with the `laravel` feature, `laravel::SpacelessServiceProvider` registers them in a
//! Laravel for Rust application.
//!
//! ```
//! use oxblade_spaceless::spaceless;
//!
//! assert_eq!(spaceless("<ul>\n    <li>a</li>\n</ul>\n"), "<ul><li>a</li></ul>\n");
//! ```
//!
//! [`hedronium/spaceless-blade`]: https://github.com/Hedronium/SpacelessBlade
//! [oxblade]: https://github.com/bowerbird-si/oxblade
#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod spaceless;

#[cfg(feature = "blade")]
pub mod blade;

#[cfg(feature = "laravel")]
pub mod laravel;

pub use spaceless::spaceless;

/// The version of this crate.
///
/// ```
/// assert_eq!(oxblade_spaceless::version(), env!("CARGO_PKG_VERSION"));
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
