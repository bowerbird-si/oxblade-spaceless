# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

### Added

- `@spaceless` and `@endspaceless` for oxblade, a Rust port of hedronium/spaceless-blade v3.0.0: the
  whitespace between `>` and `<` is removed from the rendered block, as PHP's
  `preg_replace('/>\s+</', '><', …)` does. Registered with `blade::register` or, in a Laravel for Rust
  application, with the `SpacelessServiceProvider` from the `laravel` feature.
- `spaceless`, the same replacement for a rendered string, with no feature enabled.

### Added

- The package scaffold.
