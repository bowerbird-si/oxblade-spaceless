//! Rust port of [`hedronium/spaceless-blade`]: remove whitespace between HTML tags with the `@spaceless`
//! directive for [oxblade].
//!
//! Community package, not affiliated with Laravel.
//!
//! Upstream: <https://github.com/Hedronium/SpacelessBlade>
//!
//! [`spaceless`] is the replacement the directives apply. With the `blade` feature (the default),
//! `blade::register` adds `@spaceless` and `@endspaceless` to a Blade environment; with the `laravel`
//! feature, `laravel::SpacelessServiceProvider` registers them in a Laravel for Rust application.
#![cfg_attr(not(feature = "blade"), doc = "```ignore")]
//! ```
//! use oxblade::engine::Environment;
//! use oxblade::loader::MemoryLoader;
//!
//! let views = MemoryLoader::new().view("page", "@spaceless\n<ul>\n    <li>a</li>\n</ul>\n@endspaceless\n");
//! let env = oxblade_spaceless::blade::register(Environment::builder(views))
//!     .expect("`@spaceless` is free")
//!     .build();
//! assert_eq!(env.render_json("page", &serde_json::json!({})).unwrap(), "<ul><li>a</li></ul>\n");
//! ```
#![cfg_attr(not(feature = "blade"), doc = "```")]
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
