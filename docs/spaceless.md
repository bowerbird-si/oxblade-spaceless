# The @spaceless directive

This page explains exactly what `@spaceless` removes, what it keeps, and when you should not use it.

## What it does

Everything between `@spaceless` and `@endspaceless` renders first. Then every `>` that is followed by
one or more whitespace bytes and then a `<` loses that whitespace: `>` whitespace `<` becomes `><`.

```blade
@spaceless
<ul>
    <li>a</li>
    <li>b</li>
</ul>
@endspaceless
```

renders:

```html
<ul><li>a</li><li>b</li></ul>
```

This is the PHP package's `preg_replace('/>\s+</', '><', …)`, applied to the rendered block.

## Which whitespace

Exactly six bytes count as whitespace: tab, newline, vertical tab, form feed, carriage return and
space. That is PCRE's `\s` without the `u` flag, which the PHP package uses.

These are not whitespace here and stay:

- a no-break space, written as `&nbsp;` or as the character U+00A0
- U+2028 (line separator)
- an ideographic space (U+3000)
- a zero-width space (U+200B)

So `<i>a</i>&nbsp;<i>b</i>` keeps its `&nbsp;`.

## How the scan works

The scan runs from left to right and needs at least one whitespace byte between the `>` and the `<`.

| Rendered text | Result |
| --- | --- |
| `<a> <b>` | `<a><b>` |
| `> > <` | `> ><` |
| `> < > <` | `>< ><` |
| `<a><b>` | `<a><b>` |
| `5 > 3 and 2 < 4` | `5 > 3 and 2 < 4` |

Text such as `5 > 3 and 2 < 4` is unchanged, because a word sits between the `>` and the `<`.

## Nothing is trimmed

Whitespace before the first tag and after the last one stays, because it is not between a `>` and a `<`.

```blade
<p>@spaceless <b>a</b> <i>b</i> @endspaceless</p>
```

renders:

```html
<p> <b>a</b><i>b</i> </p>
```

The space after `@spaceless` and the space before `@endspaceless` are part of the block, and the block
keeps them.

## Pre, textarea, script and inline elements

The directive works on the rendered HTML without regard for what the markup means, exactly as the PHP
package does. Inside `<pre>`, `<textarea>`, a `<script>` template literal or between two inline
elements, it removes whitespace that the page displays.

```blade
@spaceless
<p><span>a</span> <span>b</span></p>
@endspaceless
```

renders:

```html
<p><span>a</span><span>b</span></p>
```

The visible space between the two words is gone. PHP gives the same result.

Do not wrap `<pre>`, `<textarea>`, `<script>` or inline text in `@spaceless`. Close the block before
them and open a new one after.

## Nesting

Blocks can be nested. The inner block collapses first, and the result is the same as one pass over the
whole outer block.

```blade
@spaceless
<div>
@spaceless
<span>a</span>
@endspaceless
</div>
@endspaceless
```

renders:

```html
<div><span>a</span></div>
```

## Newlines after the directives

Each directive drops exactly one newline directly after it: `\n`, `\r\n` or a lone `\r`. A directive
that compiles to a whole PHP tag does the same in Blade. Spaces before that newline stay.

```blade
A
@spaceless
<ul>
<li>a</li>
<li>b</li>
</ul>
@endspaceless
B
```

renders:

```html
A
<ul><li>a</li><li>b</li></ul>
B
```

The newline after `</ul>` is part of the block and stays; the newlines after `@spaceless` and
`@endspaceless` are dropped.

## Arguments

The opener accepts arguments and ignores them:

```blade
@spaceless('x')
@spaceless(1, 2)
@spaceless(n + 1)
```

The arguments must be oxblade expressions, the Rust-style expressions oxblade templates use, and each is
checked and evaluated:

- one that does not parse, such as `@spaceless(1 +)` or `@spaceless($x)`, is a template error, and so
  is a `(` that is never closed;
- in PHP, an unclosed `(` gives the directive no argument and stays in the output as text;
- one the checker rejects, such as `@spaceless(1 / 0)`, fails `blade:check` and the render;
- one that names a binding that does not exist, such as `@spaceless(missing)`, fails the render;
  `blade:check` reports it as unchecked.

PHP discards the expression without looking at it.

The closer takes no arguments. `@endspaceless(1)`, `@endspaceless (1)` and `@endspaceless()` are
template errors.

A `(` that is never closed, after the opener or the closer, is a template error as well. PHP gives the
directive no argument and leaves the parenthesis in the output as text.

## When it is text

- Directive names are case-sensitive: `@Spaceless` is text.
- `@@spaceless` prints `@spaceless`.
- An `@` right after an ASCII letter, digit or underscore does not start a directive, so `a@spaceless`
  on its own is text. After any other character, including a letter outside ASCII such as the `é` in
  `é@spaceless`, it does. Do not rely on the first rule in running text: Blade's compiler replaces the
  first occurrence of a directive's text, so when `@spaceless` appears later in the template directly
  before a newline, an earlier `a@spaceless` becomes the directive. PHP's Blade does the same.
- Inside `@verbatim` both directives are text, and the text is rendered. Inside a Blade comment they
  are text too, and the comment is discarded, as any comment is.
- Keep comments clear of the directives: on their own line, with whole line endings (`\n` or
  `\r\n`) before and after the comment, and never inside an argument list. PHP removes a Blade
  comment and joins the text around it before it looks for directives and their newlines; oxblade
  does not. So, in PHP:
  - `b{{-- note --}}@endspaceless` is text and the block stays open; oxblade sees the directive;
  - `@space{{-- note --}}less` is the directive, and `@{{-- note --}}@spaceless` is an escaped `@`
    followed by text; oxblade sees broken pieces, which can be literal text or a template error;
  - in `@endspaceless\r{{-- note --}}\n` the two newlines around the comment join into one line
    ending, which is dropped; oxblade keeps the `\n` and adds a line. The same template with `\n`
    or an intact `\r\n` before the comment agrees in both;
  - `@spaceless(1 {{-- note --}} + 2)` is `@spaceless(1 + 2)`; oxblade reports a syntax error.
- Inside an echo, the name is text: `{{ '@endspaceless' }}` inside a block renders `@endspaceless`.

## Blade inside a block

Everything of Blade keeps its meaning inside a block: components and their slots, `@include`, loops,
`@if`, `@push` and `@stack`, `@once`, and sections opened and closed inside the block. The directive is
applied to what they render.

A block must open and close in the same template, the same `@if` branch, the same loop and the same
capture (a `@push` or a section). A block that opens in one of them and closes outside it is a template
error, and so is a missing or a stray `@endspaceless`.

`@break` and `@continue` inside a block apply the directive to the part of the body rendered before
them; then the loop exits or advances.

### Bindings

The body renders in a child scope. A binding made inside the block with `@let` is not readable after
`@endspaceless`. Declare it before the block:

```blade
@let(title = 'Home')
@spaceless
<h1>{{ title }}</h1>
@endspaceless
<p>{{ title }}</p>
```

### @parent

`@parent` written directly inside a block is a render error: "@parent is not supported inside
@spaceless". A `@parent` inside a section that is opened and closed within the block works as usual.

## Errors and limits

- An error inside the block, such as an unknown variable or a division by zero, fails the render with
  oxblade's usual message and position.
- In oxblade's plain-text mode the block is a render error, as for every directive that captures HTML.
- The block counts against the render's output limit. oxblade charges the captured body once and a
  rewritten body again; a body forwarded unchanged is not charged twice. The collapse itself is one
  pass over the body.

## When not to use it

- Around `<pre>`, `<textarea>` or `<script>`: their whitespace is content.
- Around inline text, where the space between two elements is the space between two words.
- Around a block that you need to open in one branch, loop, view or capture and close in another: that is
  a template error here.

## Next steps

- Copy worked templates and Rust setup examples from the [Cookbook](cookbook.md).
- Compare every PHP behavior in [Migrating from PHP](migrating-from-php.md).
- Diagnose common template, scope and limit errors in [Troubleshooting](troubleshooting.md).
