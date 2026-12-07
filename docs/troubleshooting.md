# Troubleshooting

Diagnose directive conflicts, `@parent` and scope errors, missing inline or `<pre>` spaces, output limits, plain-text renders and comment edge cases.

## Error reference (`oxblade::error::ErrorKind`)

| `ErrorKind` | Typical message or trigger | Cause | Fix |
| --- | --- | --- | --- |
| `ErrorKind::Compile` | ``closing name `@endspaceless` is already a directive`` | `@endspaceless` is already an inline/function directive, include alias, or region closer | Rename or remove the conflicting directive before calling `blade::register` / adding `SpacelessServiceProvider` |
| `ErrorKind::Compile` | `` `@spaceless`: this name closes a block directive `` | Another block directive already uses `@spaceless` as its closer | Rename the conflicting block closer |
| `ErrorKind::Compile` | `` `@spaceless`: this name belongs to a region `` | An oxblade region already owns `@spaceless` | Rename the conflicting region |
| `ErrorKind::Compile` | Unbalanced `@spaceless` / `@endspaceless`, argument on `@endspaceless(...)`, unclosed `(`, or invalid expression | Structural pairing or expression parsing failed | Pair every block in the same template/branch/loop/capture and remove arguments from `@endspaceless` |
| `ErrorKind::Render` | `@parent is not supported inside @spaceless` | `@parent` appears directly inside a `@spaceless` block | Move `@parent` outside `@spaceless`, or place it inside a section opened and closed within the block |
| `ErrorKind::Render` | Plain-text render failure | Template rendered with `.plain_text(true)` | Remove `@spaceless` from plain-text templates (directives that capture HTML cannot run in plain-text mode) |
| `ErrorKind::Render` | Missing binding or evaluation failure in `@spaceless(...)` | Opener argument evaluated at render time and failed (e.g. `@spaceless(missing)` or `@spaceless(1 / 0)`) | Drop unused arguments from `@spaceless` or fix the oxblade expression |
| `ErrorKind::Limit` | Output limit exceeded | Captured body + rewritten output exceeded `Limits::output` (default 8 MiB) | Wrap smaller sections in `@spaceless` or raise `Limits::output` |

## Common symptoms and fixes

### `@spaceless` and `@endspaceless` appear literally in the HTML

- **Cause:** Neither `SpacelessServiceProvider` (in Laravel for Rust) nor `oxblade_spaceless::blade::register` (in standalone oxblade) was registered—Laravel for Rust has no package auto-discovery. Alternatively, the directive was written with wrong casing (`@Spaceless`), escaped as `@@spaceless`, or placed inside `@verbatim`.
- **Fix:** Enable `features = ["laravel"]` and add `providers.add(SpacelessServiceProvider)` next to `BladeServiceProvider`, or wrap your `EnvironmentBuilder` with `oxblade_spaceless::blade::register(...)`. Write lowercase `@spaceless` and `@endspaceless` outside `@verbatim`.

### Application fails to boot or `blade::register` returns `ErrorKind::Compile`

- **Symptom:** Boot or `blade::register` stops with ``closing name `@endspaceless` is already a directive``, `` `@spaceless`: this name closes a block directive ``, or `` `@spaceless`: this name belongs to a region ``.
- **Cause:** Unlike PHP Blade (which silently overwrites any directive name regardless of kind), oxblade refuses registrations that collide with existing closers, regions, or non-block uses of `@endspaceless`.
- **Fix:** Check earlier providers and `EnvironmentBuilder` calls for conflicting directives or aliases using `spaceless` or `endspaceless`. Note that registering `@spaceless` over an earlier inline, function, or block `@spaceless` directive replaces it cleanly, and another block directive sharing `@endspaceless` as a closer is allowed.

### Unbalanced block or cross-branch error in a template ported from PHP

- **Cause:** PHP's `hedronium/spaceless-blade` pairs `ob_start()` and `ob_get_clean()` at runtime, so a block could open in one `@if` branch, `@foreach` loop, `@include` view, or `@push` capture and close in another. oxblade pairs `@spaceless` and `@endspaceless` structurally at compile time.
- **Fix:** Open and close each `@spaceless` block within the same template, `@if` branch, loop, and capture. When collapsing an entire loop, put both `@spaceless` and `@endspaceless` outside the loop. Run `cargo run -- blade:check` to catch pairing issues ahead of time.

### `@parent is not supported inside @spaceless`

- **Cause:** `@parent` was written directly inside a `@spaceless` block. oxblade can forward parent section placeholders only through directives that pass their body through unchanged, whereas `@spaceless` rewrites its body.
- **Fix:** Move `@parent` outside `@spaceless`, or wrap only the child markup after `@parent`. (`@parent` inside a `@section ... @endsection` that opens and closes wholly inside `@spaceless` still works.)

### A `@let` binding created inside `@spaceless` is missing afterwards

- **Cause:** oxblade renders a `@spaceless` block body inside a child scope, so bindings created with `@let` inside the block end at `@endspaceless`.
- **Fix:** Declare the `@let(...)` binding before `@spaceless` if later markup needs it. See [Cookbook recipe 4](cookbook.md#4-wrap-loops-while-keeping-let-bindings-in-scope).

### `@spaceless(...)` or `@endspaceless(...)` fails `blade:check` or rendering

- **Cause:** PHP discarded directive arguments without inspecting them. In oxblade, `@spaceless(...)` parses, checks, and evaluates its arguments as oxblade expressions (so `$x`, `1 +`, `1 / 0`, an unclosed `(`, or an undefined binding fails), and `@endspaceless` rejects **all** arguments including `@endspaceless()`.
- **Fix:** Remove ignored arguments: write plain `@spaceless` and `@endspaceless`.

### Visible spaces disappear between inline elements or inside `<pre>`, `<textarea>`, or `<script>`

- **Cause:** `@spaceless` runs a byte scan (`>` whitespace `<` → `><`) across the rendered HTML without understanding HTML tag semantics, matching PHP's `preg_replace('/>\s+</', '><', ...)`.
- **Fix:** Close `@endspaceless` before `<pre>`, `<textarea>`, `<script>`, or inline text runs (such as `<span>a</span> <span>b</span>`) and reopen `@spaceless` afterwards. For intentional spaces between adjacent inline tags inside a block, `&nbsp;` (`\u{00a0}`) is preserved.

### Leading or trailing spaces remain around the block

- **Cause:** `@spaceless` only collapses ASCII whitespace between a `>` and a `<`. It never trims text or whitespace before the first tag or after the last tag.
- **Fix:** Remove unwanted outer spaces directly in the template around `@spaceless` and `@endspaceless`.

### Large `@spaceless` block fails with `ErrorKind::Limit`

- **Cause:** oxblade counts every `@spaceless` block against `Limits::output` (8 MiB by default). When whitespace is collapsed, oxblade charges both the captured body and the rewritten output (for example, a 5 MB body plus its rewritten copy exceeds 8 MiB even though a single 5 MB render fits). Nested blocks charge each capture and rewrite.
- **Fix:** Wrap only the specific layout sections that need collapsing instead of the whole page, or raise `Limits::output` in `oxblade::engine::Options`.

### Blade comments touching `@spaceless` or `@endspaceless` behave differently from PHP

- **Cause:** PHP strips Blade comments and joins adjacent text before scanning directives and trailing newlines, whereas oxblade does not. Comments touching a directive name (`@space{{-- note --}}less`), placed directly before a directive (`b{{-- note --}}@endspaceless`), placed inside arguments (`@spaceless(1 {{-- note --}} + 2)`), or splitting `\r` and `\n` (`@endspaceless\r{{-- note --}}\n`) produce different parses or line endings.
- **Fix:** Put Blade comments on their own line with intact `\n` or `\r\n` line endings around them, and never inside directive argument lists.

## Next steps

- Review exact whitespace rules in [The @spaceless directive](spaceless.md).
- Compare every PHP directive behavior in [Migrating from PHP](migrating-from-php.md).
- Copy tested setup patterns from the [Cookbook](cookbook.md).
