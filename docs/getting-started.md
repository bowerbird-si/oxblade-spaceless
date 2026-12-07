# Getting started

This page shows how to add oxblade-spaceless to a project, render a first template with it, and where to read next.

## Install

Add the crate and oxblade for the engine:

```toml
[dependencies]
oxblade-spaceless = "0.1"
oxblade = "0.3"
serde_json = "1"
```

The crate needs `oxblade` 0.3.2 or later in the 0.3 series, Rust edition 2024 and Rust 1.99 or later.
`serde_json` is only there for the example's empty data.

## First render

`oxblade_spaceless::blade::register` adds `@spaceless` and `@endspaceless` to an oxblade environment
builder:

```rust
use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn main() -> oxblade::error::Result<()> {
    let views = MemoryLoader::new().view(
        "page",
        "@spaceless\n<nav>\n    <a href=\"/\">Home</a>\n    <a href=\"/about\">About</a>\n</nav>\n@endspaceless\n",
    );
    let env = oxblade_spaceless::blade::register(Environment::builder(views))?.build();
    print!("{}", env.render_json("page", &serde_json::json!({}))?);
    Ok(())
}
```

The view is this template:

```blade
@spaceless
<nav>
    <a href="/">Home</a>
    <a href="/about">About</a>
</nav>
@endspaceless
```

The program prints the following, with one newline at the end:

```html
<nav><a href="/">Home</a><a href="/about">About</a></nav>
```

`register` fails when `@endspaceless` is already another directive, when `@spaceless` already closes
another block directive, or when `@spaceless` belongs to a region.

## Without a template

If you already hold a rendered string, call the replacement directly. It needs no feature, so it is
there with `default-features = false`:

```rust
use oxblade_spaceless::spaceless;

assert_eq!(spaceless("<div>\n  <b>a</b> <i>b</i>\n</div>\n"), "<div><b>a</b><i>b</i></div>\n");
```

It returns a `std::borrow::Cow<'_, str>`: borrowed when nothing matches, copied once otherwise.

## Features

| Feature | Default | What it adds |
| --- | --- | --- |
| `blade` | on | `blade::register`, and the `oxblade` dependency |
| `laravel` | off | `laravel::SpacelessServiceProvider`, and the `oxblade-laravel` and `laravel-rust` dependencies; turns on `blade` |

## Next

- [The @spaceless directive](spaceless.md): exactly which whitespace goes, and when not to use it.
- [Laravel for Rust](laravel.md): the service provider and `blade:check`.
- [Cookbook](cookbook.md): worked recipes for oxblade, Laravel, `spaceless()`, loops, inline markup and limits.
- [Migrating from PHP](migrating-from-php.md): what changes when a template moves from Laravel.
- [Troubleshooting](troubleshooting.md): directive conflicts, `@parent`, `@let` scope, inline spaces and output limits.
