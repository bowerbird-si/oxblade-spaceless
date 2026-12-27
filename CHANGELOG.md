# Changelog

All notable changes to this package. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow the package standards'
versioning rules: while the version is `0.x`, a minor release may break, a patch never does.

## [Unreleased]

## [0.7.0] - 2026-12-27

Requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Changed

- **Breaking:** requires `oxblade` 0.9 (was 0.8) and `laravel-rust` 0.7 (was 0.5).

### Migration from 0.6
Update your dependencies in `Cargo.toml`.
Before:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-spaceless = "0.6"
```

After:

```toml
[dependencies]
oxblade = "0.9"
laravel-rust = "0.7"
oxblade-spaceless = "0.7"
```

## [0.6.0] - 2026-12-23

Requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Changed

- **Breaking:** requires `oxblade` 0.8 (was 0.7) and `laravel-rust` 0.5 (was 0.4).

### Added

- A Discord community badge, a "Questions and help" contact in the issue chooser and `SUPPORT.md`.

### Fixed

- The install commands and requirement lines in the README and the guides name the current versions.

### Migration from 0.5

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-spaceless = "0.5"
```

After:

```toml
[dependencies]
oxblade = "0.8"
laravel-rust = "0.5"
oxblade-spaceless = "0.6"
```

## [0.5.0] - 2026-12-17

Requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Changed

- **Breaking:** requires `oxblade` 0.7 (was 0.6) and `laravel-rust` 0.4 (was 0.3).

### Migration from 0.4

Update your dependencies in `Cargo.toml`.

Before:

```toml
[dependencies]
oxblade = "0.6"
laravel-rust = "0.3"
oxblade-spaceless = "0.4"
```

After:

```toml
[dependencies]
oxblade = "0.7"
laravel-rust = "0.4"
oxblade-spaceless = "0.5"
```


## [0.4.0] - 2026-12-11

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.6, `oxblade-laravel` 0.6, and
  `laravel-rust` 0.3, replacing 0.5 and 0.2.

### Migration from 0.3

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.6"` and
`laravel-rust` to `"0.3"`.

## [0.3.0] - 2026-12-08

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.5 and `oxblade-laravel` 0.5,
  replacing 0.4.

### Migration from 0.2

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.5"`. If your
application disables default features on `oxblade` (`default-features = false`), opt back into any of
`derive`, `format`, `check`, `structural`, or `markdown` that you use.

## [0.2.0] - 2026-12-08

### Changed

- **Breaking:** The `blade` and `laravel` features now require `oxblade` 0.4 and `oxblade-laravel` 0.4,
  replacing 0.3.2. With oxblade 0.4, Blade comments touching directives, escapes, and opener argument
  lists are stripped to match Laravel's Blade compiler.

### Migration from 0.1

Update your application's direct `oxblade` and `oxblade-laravel` dependencies to `"0.4"`, and replace
struct literals for `Limits`, `Options`, `RequestContext`, or `Checker` with their fluent builders:

Before:

```rust
let limits = Limits { output, ..Limits::default() };
let options = Options { limits, ..Options::default() };
```

After:

```rust
let limits = Limits::default().with_output(output);
let options = Options::default().with_limits(limits);
```

## [0.1.0] - 2026-12-06

First alpha release.

### Added

- `@spaceless` and `@endspaceless` for oxblade, a Rust port of hedronium/spaceless-blade v3.0.0: the
  whitespace between `>` and `<` is removed from the rendered block, as PHP's
  `preg_replace('/>\s+</', '><', …)` does. Registered with `blade::register` or, in a Laravel for Rust
  application, with the `SpacelessServiceProvider` from the `laravel` feature. Requires oxblade 0.3.2.
- `spaceless`, the same replacement for a rendered string, with no feature enabled.
- 124 conformance cases rendered by PHP itself in the pinned image. `parity.toml` lists 25 abilities of
  the PHP package: 9 are covered by tests and 16 are deliberate differences, each in the README's
  "Differences from PHP".

### Fixed

- The parity evidence was corrected before the first release. The tests read every difference from one
  table. A second registration of the closer is recorded with a handler that behaves differently; a
  closer shared with another block, an unclosed parenthesis after either directive, and comments that
  touch a directive are recorded differences (bowerbird-si/oxblade#115): PHP removes a comment and
  joins the text around it before it looks for directives and their newlines, oxblade does not. Blade's
  own compiler replaces the first textual occurrence of a directive rather than the one it matched
  (laravel/framework#62792); the guide says so.
