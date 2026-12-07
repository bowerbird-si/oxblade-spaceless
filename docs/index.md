# oxblade-spaceless

oxblade-spaceless adds the `@spaceless` and `@endspaceless` directives to oxblade, which remove the whitespace between HTML tags.

It is a Rust port of [`hedronium/spaceless-blade`](https://github.com/Hedronium/SpacelessBlade) v3.0.0
for [oxblade](https://github.com/bowerbird-si/oxblade), the Blade template engine for Laravel for Rust.
Templates use Blade markup with Rust-style expressions.

```blade
@spaceless
<nav>
    <a href="/">Home</a>
    <a href="/about">About</a>
</nav>
@endspaceless
```

renders:

```html
<nav><a href="/">Home</a><a href="/about">About</a></nav>
```

The crate's tests compare its output with the PHP package's, byte for byte, on cases that PHP itself
renders. The deliberate differences are in [Migrating from PHP](migrating-from-php.md).

## Start

| If you want to… | Read |
| --- | --- |
| Install the crate, register the directives and run a first render | [Getting started](getting-started.md) |

## Guides

| If you want to… | Read |
| --- | --- |
| Know exactly which whitespace is removed, what stays and when not to use `@spaceless` | [The @spaceless directive](spaceless.md) |
| Register `SpacelessServiceProvider` in Laravel for Rust and run `blade:check` | [Laravel for Rust](laravel.md) |

## Cookbook

| If you want to… | Read |
| --- | --- |
| Copy tested recipes for standalone oxblade, Laravel, `spaceless()`, loops, inline tags and `Limits::output` | [Cookbook](cookbook.md) |

## Reference and migration

| If you want to… | Read |
| --- | --- |
| Fix directive conflicts, `@parent` or `@let` scope errors, lost inline spaces and output limits | [Troubleshooting](troubleshooting.md) |
| Move a template from PHP `hedronium/spaceless-blade` to oxblade | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
