# Migrating from PHP

This page lists what hedronium/spaceless-blade offers in PHP, its equivalent here, and what to change in a template you move.

## PHP and Rust side by side

| PHP | Rust |
| --- | --- |
| `@spaceless … @endspaceless` in a Blade view | The same two directives in an oxblade view (`.blade.html`) |
| Composer installs the package and Laravel discovers `hedronium\SpacelessBlade\SpacelessBladeProvider` | `providers.add(SpacelessServiceProvider)` next to `BladeServiceProvider` (see [Laravel for Rust](laravel.md)) |
| `@spaceless($x)` (argument ignored) | `@spaceless(x)`; the argument must be an oxblade expression |
| `@endspaceless(1)` (argument ignored) | `@endspaceless` without arguments |
| `@php($msg = 'new')` inside the block, read after it | Declare the binding before the block |
| `@parent` inside the block | Move `@parent` outside the block |

Apart from the differences below, the output is the same as PHP's: the same six whitespace bytes, the
same scan, nothing trimmed, and the same treatment of `<pre>`, `<textarea>`, `<script>` and inline elements. The
crate's tests compare it with output that PHP itself renders, byte for byte.

## What to change in a template

Check a template for the cases below. Each one is a deliberate difference.

### Unbalanced blocks

PHP leaves its output buffers unbalanced. A `@spaceless` without its `@endspaceless` returns the block
uncollapsed, and what was rendered before the block stays in an open buffer. A stray `@endspaceless`
closes a buffer it does not own, and rendering continues with the buffers unbalanced. Here both are
template errors, reported where the pairing fails, both by the render and by `blade:check`.

### Blocks that cross a branch, loop, view or capture

PHP pairs the buffers at runtime, so these work there and are template errors here:

- a block that opens in one `@if` branch and closes in another;
- a block that opens inside a `@foreach` and closes after it;
- a block that opens in one included view and closes in another;
- a block that opens before a `@push` or a section and closes inside it.

Open and close each block in the same template, branch, loop and capture. Where a block wraps a whole
loop, put both directives outside the loop.

### @break and @continue

Inside a block, `@break` and `@continue` apply the directive to the part of the body rendered before
them, then the loop exits or advances. PHP leaves a buffer open.

### Arguments

The opener evaluates its arguments and the checker checks them, so they must be oxblade expressions.
`@spaceless($x)` and `@spaceless(1 +)` do not parse; `@spaceless(1 / 0)` fails the checker and the
render; an argument that names a binding which does not exist fails the render. A `(` that is never
closed is an error too, where PHP gives the directive no argument and leaves the `(` as text. PHP
discards the expression without looking at it. The simplest fix is to drop the argument.

The closer takes none: `@endspaceless(1)`, `@endspaceless (1)` and `@endspaceless()` are template
errors. Write `@endspaceless`. A `(` that is never closed after either directive is a template error
too, where PHP leaves it as text.

### Variables set inside a block

In PHP, a variable assigned inside the block, for example with `@php($msg = 'new')`, is still readable
after `@endspaceless`. Here the body renders in a child scope, so a binding made with `@let` inside the
block ends with it. Declare it before the block:

```blade
@let(msg = 'new')
@spaceless
<b>{{ msg }}</b>
@endspaceless
<p>{{ msg }}</p>
```

### @parent

`@parent` written directly inside a block is a render error here: "@parent is not supported inside
@spaceless". PHP keeps the parent's content there. Move `@parent` outside the block. A `@parent` inside a
section that is opened and closed within the block works as in PHP.

### A closer shared with another block

PHP keeps one handler per directive name, owned by whichever package registered last. If another block
directive closes with `@endspaceless` as well, one of the two blocks gets the other's closer. Here a
registration may share a closer, and each block keeps its own handler, so both work as registered.

### Comments that touch a directive

PHP removes a Blade comment and joins the text around it before it looks for directives and their
newlines; oxblade does not. Four shapes differ:

- a directive directly after a comment: `b{{-- note --}}@endspaceless` is text in PHP and leaves the
  block open; oxblade sees the directive;
- a comment inside a directive name: `@space{{-- note --}}less` is the directive in PHP. oxblade sees
  two pieces: the name without its end is text, and the closer is then a template error. With both
  names split, the whole block is literal text in oxblade;
- a comment between the two `@` of an escape: `@{{-- note --}}@spaceless<p> </p>` is an escaped `@`
  followed by text in PHP, and a template error in oxblade. With a closer after it, PHP prints
  `@spaceless<p></p>` and leaves the buffers unbalanced, and oxblade prints `@<p></p>`;
- a comment between a directive and its newline, or inside its argument list: PHP drops the comment
  and goes on (`@endspaceless\r{{-- note --}}\n` drops one newline; `@spaceless(1 {{-- note --}} + 2)`
  is `@spaceless(1 + 2)`); oxblade adds a line in the first case and reports a syntax error in the
  second.

Keep comments clear of the directives: on their own line, with whole line endings (`\n` or an
intact `\r\n`) before and after the comment, and never inside an argument list. Then both agree.

### A directive's name inside an echo

`{{ '@endspaceless' }}` inside a block renders `@endspaceless` here. Blade compiles directives before it
evaluates echoes, so PHP has a parse error there. A template that works in PHP is not affected.

### Registration

Composer discovers the PHP package's provider by itself. Laravel for Rust has no package discovery: add
`SpacelessServiceProvider` to the application's providers, or nothing is registered.

PHP replaces a directive that is registered again, whatever its kind. Here a registration is rejected,
and the application fails to boot, when `@endspaceless` is already another directive, when `@spaceless`
already closes another block directive, or when `@spaceless` belongs to a region. Registering
`@spaceless` over an earlier inline, function or block directive replaces it, as in PHP.

## Next steps

- Review exact whitespace rules in [The @spaceless directive](spaceless.md).
- Copy tested Rust and Blade patterns from the [Cookbook](cookbook.md).
- Look up error messages and fixes in [Troubleshooting](troubleshooting.md).
