# Laravel for Rust

This page shows how to register `@spaceless` in a Laravel for Rust application and check templates that use it.

## Install

Turn on the crate's `laravel` feature, and add oxblade-laravel and Laravel for Rust:

```toml
[dependencies]
oxblade-spaceless = { version = "0.1", features = ["laravel"] }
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
- a missing `@endspaceless`, a stray `@endspaceless`, an argument on the closer, or an opener argument
  the checker rejects, such as `@spaceless(1 / 0)`, is reported like any other template error;
- an opener argument the checker cannot check, such as a name with no binding in a view without a model,
  is reported as unchecked and fails at render.

A block that opens in one `@if` branch, loop, view or capture and closes outside it is a template error
too. See [Blade inside a block](spaceless.md#blade-inside-a-block).

## Name conflicts

PHP replaces a directive that is registered again, whatever its kind. Here the registration is
rejected, and the application fails to boot with oxblade's message, in three cases:

- `@endspaceless` is already another directive: an inline or function directive, an include alias, or a
  region's closer;
- `@spaceless` already closes another block directive;
- `@spaceless` belongs to a region.

Registering `@spaceless` over an earlier inline, function or block directive replaces it, as in PHP.

A block directive that closes with `@endspaceless` too is accepted: in PHP one handler owns a directive
name, whoever registered last, so the two blocks would share or lose their closer. Here each block keeps
its own handler.

Outside Laravel, `oxblade_spaceless::blade::register` returns oxblade's error instead of failing boot,
in the same three cases.

## Next steps

- Copy full app and testing recipes from the [Cookbook](cookbook.md).
- Diagnose boot conflicts, `blade:check` failures and render errors in [Troubleshooting](troubleshooting.md).
