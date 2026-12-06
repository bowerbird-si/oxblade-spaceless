# Laravel for Rust

This page shows how to register `@spaceless` in a Laravel for Rust application and check templates that use it.

## Install

Turn on the crate's `laravel` feature, and add oxblade-laravel and Laravel for Rust:

```toml
[dependencies]
oxblade-spaceless = { git = "https://github.com/bowerbird-si/oxblade-spaceless", features = ["laravel"] }
oxblade-laravel = "0.3"
laravel-rust = { version = "0.2", default-features = false }
```

The `laravel` feature turns on the `blade` feature too. It needs `oxblade-laravel` 0.3.2 or later and
`laravel-rust` 0.2.

## The service provider

Add `SpacelessServiceProvider` to the application's providers, next to oxblade-laravel's
`BladeServiceProvider`:

```rust
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use oxblade_spaceless::laravel::SpacelessServiceProvider;

let app = laravel::Application::configure()
    .with_providers(|providers| {
        providers.add(SpacelessServiceProvider);
        providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
    })
    .create();
```

After that, any `.blade.html` view can use `@spaceless` and `@endspaceless`.

Laravel for Rust has no package discovery. Nothing is registered unless you add the provider.

## Checking templates

`cargo run -- blade:check` is oxblade-laravel's template check. It checks templates that use the
directives:

- a balanced block passes;
- a missing `@endspaceless`, a stray `@endspaceless`, an argument on the closer, or an opener argument the
  checker rejects is reported like any other template error.

A block that opens in one `@if` branch, loop, view or capture and closes outside it is a template error
too. See [Blade inside a block](spaceless.md#blade-inside-a-block).

## Name conflicts

The provider registers `@spaceless` and `@endspaceless` with the application's Blade engine. If another
registration already owns one of the two names, oxblade rejects the registration and the application
fails to boot with oxblade's message.

Outside Laravel, `oxblade_spaceless::blade::register` returns oxblade's error instead: it
fails when `@endspaceless` is already registered as another kind of directive, or when `@spaceless`
already closes another block directive.
