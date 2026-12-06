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
renders. The deliberate differences are in [Migrating from PHP](migrating-from-php.md). The package is
in development and not released yet.

| If you want to… | Read |
| --- | --- |
| Install the package and use it for the first time | [Getting started](getting-started.md) |
| Know exactly what the directive removes and keeps | [The @spaceless directive](spaceless.md) |
| Use it in a Laravel for Rust application | [Laravel for Rust](laravel.md) |
| Find the Rust equivalent of a PHP call | [Migrating from PHP](migrating-from-php.md) |

Community package, not affiliated with Laravel.
