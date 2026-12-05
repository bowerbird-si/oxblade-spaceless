//! Rust port of hedronium/spaceless-blade: remove whitespace between HTML tags with the @spaceless directive for oxblade.
//!
//! Community package, not affiliated with Laravel.
//!
//! Upstream: <https://github.com/Hedronium/SpacelessBlade>
//!
//! ```
//! assert_eq!(oxblade_spaceless::version(), env!("CARGO_PKG_VERSION"));
//! ```
#![forbid(unsafe_code)]
#![deny(missing_docs)]

/// The version of this crate.
///
/// ```
/// assert!(!oxblade_spaceless::version().is_empty());
/// ```
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::version(), env!("CARGO_PKG_VERSION"));
    }
}
