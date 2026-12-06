# oxblade-spaceless: plan

Port of `hedronium/spaceless-blade` to oxblade. Linear GIN-4780. Crate and repository
`bowerbird-si/oxblade-spaceless`, first release 0.1.0. Revision 4 after three reviews and the release audit: a native block directive and
the fallible package hook of oxblade 0.3.2, with every parity claim tied to a fixture or a named test.

## 1. Upstream, pinned

- `hedronium/spaceless-blade` **v3.0.0**, commit `bab2c0d5eaf754876d0d057c6a3d81c239f4e8a9`.
  Packagist's source URL still says `Hedronium/SpacelessBlade`; GitHub redirects to `omranjamal/SpacelessBlade`.
- Licence MIT, "Copyright (c) 2015-2016 Hedronium". MIT-style, so the code may be translated; `NOTICE` keeps
  the licence text verbatim under the package name. Our code is MIT, "Bowerbird SI"; translated code
  carries a provenance header (source, version, licence).
- The package is one service provider, `SpacelessBladeProvider::boot()`, which registers two Blade
  directives. `composer.json` also lists the provider under `extra.laravel.providers`, so Laravel
  discovers it. No config keys, routes, commands, views, events or public functions. It has no tests.
  `replace: {"solidew/spaceless-blade": "*"}` is Composer metadata, not an ability.

```php
Blade::directive('spaceless', function() {
    return '<?php ob_start() ?>';
});
Blade::directive('endspaceless', function() {
    return "<?php echo preg_replace('/>\\s+</', '><', ob_get_clean()); ?>";
});
```

## 2. What PHP does, measured

PHP 8.4.27, Laravel 13.45.0, hedronium/spaceless-blade v3.0.0 loaded through package discovery. The
oracle is `conformance/`: 103 cases in five groups, each run in its own PHP process, with their recorded
outcomes in `conformance/fixtures/`. Laravel 13.39.0, the version oxblade's own suite pins, is refused by
the image's Composer for open security advisories; on all 103 cases it renders the same bytes as 13.45.0
(measured on the host with the same generator).

- **The regex.** `>\s+<` becomes `><`: a `>`, at least one whitespace byte, then a `<`, scanned left to
  right without overlap. `\s` has no `u` flag, so it is exactly `[\x09-\x0D\x20]`: tab, newline, vertical
  tab, form feed, carriage return and space. A no-break space (`\xC2\xA0`), U+2028, an ideographic space
  and a zero-width space stay. `5 > 3 and 2 < 4` stays. `> > <` becomes `> ><` and `> < > <` becomes
  `>< ><`.
- **It runs on rendered HTML, blindly.** Echoes, includes, components and `@php` output inside the block
  render first. `<pre>  <b>a</b>   <i>b</i>  </pre>` becomes `<pre><b>a</b><i>b</i></pre>`;
  `<span>a</span> <span>b</span>` loses the space between two inline elements; a JavaScript template
  literal holding `</b>` and a newline loses that newline. The port keeps this behaviour and its README
  says not to wrap `<pre>`, `<textarea>`, `<script>` or inline text in it.
- **Nothing is trimmed.** `@spaceless\n    <div>\n…\n@endspaceless\n` gives `    <div>…</div>\n`. Leading
  whitespace disappears only through Laravel's own `ltrim` of each view's output.
- **Each directive eats exactly one newline directly after it** (`\n`, `\r\n` or `\r`), because both
  compile to a whole `<?php … ?>` tag. Spaces before that newline stay, inside the block for the opener
  and outside it for the closer.
- **Arguments are discarded at compile time** on both directives, whether they parse, check or evaluate:
  `@spaceless('x')`, `@spaceless (1)`, `@endspaceless(1, 2)`, `@endspaceless()`, `@spaceless(1 +)`,
  `@spaceless($x)`, `@spaceless(1 / 0)`, `@spaceless($missing)`.
- **Lexing.** Names are case-sensitive: `@Spaceless` is text. `@@spaceless` prints `@spaceless`.
  an email whose domain starts with the directive name, `@spacelessfoo` and `a@spaceless` are text; an `@` after a non-word byte, as in
  `é@spaceless`, starts a directive. Inside `@verbatim` and Blade comments they are text.
- **Nesting** works through nested output buffers; the inner block collapses first. Three levels give the
  same bytes as one pass over the whole.
- **Inside a block** everything of Blade keeps its meaning: `<x-slot:heading>` of an enclosing component
  is captured by that component, `@push`/`@stack`, `@once`, `@section … @endsection`, `@show`, loops and
  components render as elsewhere, and `@parent` in a section keeps its parent placeholder.
- **Unbalanced buffers leave the response in an undefined state.** The directives are runtime buffer
  operations:
  - `@spaceless` without `@endspaceless` returns the block uncollapsed, and what was rendered before it
    stays in an output buffer that is never closed.
  - `@endspaceless` without `@spaceless` closes an output buffer it does not own; rendering continues with
    the buffers unbalanced (the fixture records a depth of -1).
  - A block that `@break` or `@continue` leaves open does the same: `@foreach ([1] as $item) before
    @spaceless <b>x</b> <i>y</i> @break @endspaceless @endforeach after` returns
    `<b>x</b> <i>y</i>  after` and strands ` before ` in an open buffer.
  - A block opened in one `@if` branch and closed in another, opened in each branch and closed after
    `@endif`, opened inside a `@foreach` and closed after `@endforeach`, or opened in one included view and
    closed in another, balances in PHP. An opener in a branch with its closer in the mutually exclusive
    `@else` does not: the closer never runs.
- **PHP pairs buffers across any boundary.** A block that opens, then a `@push` (or a section) opens and
  the block closes inside it, works: `A @spaceless <b>x</b> @push('s') <i>y</i> <u>u</u> @endspaceless
  <b>z</b> @endpush [@stack('s')] Z` renders `A  [ <b>x</b>  <i>y</i><u>u</u>  <b>z</b> ] Z`.
- **`@parent` resolves through a section nested in the block**: a section opened and closed inside
  `@spaceless` keeps its own placeholder and reads the layout's section, while the block's own output is
  collapsed around it.
- **PHP has no block scope.** `@spaceless @php($msg = 'new') <b>x</b> @endspaceless [{{ $msg }}]` renders
  `<b>x</b>  [new]`.
- **Blade compiles directives before it evaluates echoes.** `{{ '@endspaceless' }}` inside a balanced
  block is a PHP parse error.

## 3. Design

One crate, `oxblade-spaceless`, generated by the kit with `--kind port --no-laravel --slug oxblade-spaceless`.
The name is the exception to the `laravel-rust-<thing>` rule that the brief approves for this group.
`kit.toml` then sets `laravel = true`, so the README, the crate description (as its exact suffix) and the
docs index carry "Community package, not affiliated with Laravel." and the GitHub topics include `laravel`,
`laravel-rust` and `rust`.

### 3.1 The function

```rust
/// Removes the whitespace between `>` and `<`, as hedronium/spaceless-blade's `@endspaceless` does.
pub fn spaceless(html: &str) -> Cow<'_, str>
```

One left-to-right byte scan, no regex and no backtracking: at each `>` skip the run of `[\x09-\x0D\x20]`,
delete it when the next byte is `<`, and resume at that byte; when it is not, resume at the first
non-whitespace byte. Every byte is visited once. The input is returned borrowed when nothing matches and
copied once otherwise. No dependency. Unit tests for every byte of the set and outside it, the shapes in
section 2, and a 1 MiB input.

### 3.2 The directives: a native block directive

oxblade 0.3.0 introduced Rust block directives that receive their rendered body
(`EnvironmentBuilder::block_directive_fn`; `crates/oxblade/tests/wp41_blocks.rs`). The package registers
exactly one:

```rust
blade.block_directive_fn("spaceless", "endspaceless", |_, body, out, cx| {
    if cx.body_has_deferred_parent() {
        return Err(parent_not_supported());
    }
    out.raw(&spaceless(body.as_str()))
})?
```

`body_has_deferred_parent` exists from oxblade 0.3.2 (bowerbird-si/oxblade#71). PHP keeps a `@parent`
placeholder through the output buffer; oxblade carries it only when a block forwards its body unchanged.
The rule is about the directive's own capture: a `@parent` written directly inside the block leaves a
marker in that capture, and because this directive rewrites the body the marker could not be placed, so the
directive fails the render itself with "@parent is not supported inside @spaceless". That holds whether or
not the body had whitespace to remove: a body with nothing to remove could be forwarded as it is, but
rejecting it keeps one rule. A section opened and closed inside the block captures separately and resolves
its own `@parent`, so it renders as in PHP.

- The engine lexes and pairs the directives: W2 newline handling ("openers and closers consume the
  following newline like inline function directives"), case, `@@`, `a@spaceless`, `@verbatim` and comments
  follow its conformance-tested rules. No component, no guard, no tag prefix.
- The body is captured after it renders, in the caller's scope, untrimmed, like PHP's output buffer.
  Named slots of an enclosing component, `@push`, `@once`, sections and components inside the block behave
  as they do outside it.
- An unbalanced block is a template error at the directive's own position: `expected @endspaceless at
  page.blade.html:3:1`, `unexpected directive @endspaceless at page.blade.html:2:1`. `blade:check`
  reports the same. The app test and the checker run were measured on oxblade and oxblade-laravel 0.3.0.

Measured against PHP on oxblade 0.3.1 (`probe/upstream/compare.txt`, 72 probe templates): 58 render the
same bytes, among them named slots of an enclosing component declared inside a block and a component
whose view wraps its slot in a block, which failed with the component design. The others are the
differences in section 4.1. The conformance test in section 4 is the proof for the released floor.

### 3.3 Registration

```rust
// feature "blade", default
pub fn register<L: Loader>(blade: EnvironmentBuilder<L>) -> oxblade::error::Result<EnvironmentBuilder<L>>

// feature "laravel", optional; implies "blade"
pub struct SpacelessServiceProvider;
```

`register` is fallible: oxblade rejects exactly two registrations and consumes the builder on failure:
`@endspaceless` already registered as another kind of directive, and `@spaceless` already the closer of
another block. (Registering `@spaceless` again over an existing opener replaces it, and two blocks may
share a closer.) The provider registers through `oxblade_laravel::try_register_blade_extensions`
(oxblade-laravel 0.3.2, bowerbird-si/oxblade#67), whose callback returns `Result`, so a conflict fails
`app.boot()` with oxblade's message; an app test registers `endspaceless` as an inline directive first and
asserts that failure. No `unwrap` or `expect` anywhere in the crate.

Features: `default = ["blade"]`, `blade = ["dep:oxblade"]`,
`laravel = ["blade", "dep:oxblade-laravel", "dep:laravel-rust"]`. `spaceless` is available with
`--no-default-features`. Dependency ranges: `oxblade = "0.3.2"`, `oxblade-laravel = "0.3.2"`,
`laravel-rust = { version = "0.2", default-features = false }`. The floor is 0.3.2 for
`body_has_deferred_parent` and the fallible hook. Tests cover `--no-default-features`, the defaults and
`--no-default-features --features laravel`.

The directive is an eager block directive, so oxblade fails it with a render error when it executes in a
plain-text render (`plain_text`), where a captured body cannot be trusted as HTML. PHP has no such mode;
the docs say it.

### 3.4 Bounds

oxblade charges a rendered body once when it captures it, and charges a body again when the directive's
output differs from it. The credit belongs to the first write of the original borrowed body (the engine
compares the pointer, not the bytes), and to that one write only: each level's capture and each rewrite of
a nested subtree count, so nesting charges the intermediate writes too. A block holding `> <` charges 5
bytes (3 captured, 2 written); a body of 3 bytes with nothing to remove charges 3; and
`@spaceless()> <@spaceless()> <@endspaceless\n@endspaceless` charges 12: two literal captures of 3, an inner
rewrite of 2 and an outer rewrite of 4. The render's output limit bounds the total; the collapse itself is
one pass that never allocates more than the body's length. Tests render each of those three templates at
the exact required charge (success) and one byte below it (`ErrorKind::Limit`).

### 3.5 Scope

oxblade renders the body of a block directive in a child lexical scope: a binding made inside the block
with `@let` ends with the block. PHP has no block scope, so a variable assigned inside is still readable
after `@endspaceless`. That is a diverged row with its own fixture.

## 4. Parity

Oracle: the kit's pinned image, PHP 8.4, `laravel/framework` pinned to 13.45.0 and
hedronium/spaceless-blade v3.0.0, loaded through package discovery; the generator fails unless the
provider was discovered and registered exactly the two directives. 124 cases in five groups. Each case
runs in a fresh PHP process
and a fresh Laravel CLI application with `LC_ALL=C`, a UTC timezone and a scratch `view.compiled` path
(the provider's `boot()` resolves the compiler at boot). Views are written under a scratch location; the
view renders behind a sentinel output buffer.

Case format, `conformance/cases/<group>.json`: `id`, `template` (PHP Blade), optional `rust` (the oxblade
template when the expressions differ), optional `views` (other views, each with `php` and `rust` source),
optional `data`, optional `html_data` (keys that hold trusted HTML, echoed raw in PHP and passed as `Html`
values in Rust), optional `php_throws` (the exception class PHP must throw), optional
`php_registers_closer_again` (PHP registers the closer a second time before rendering).

Fixture output, `conformance/fixtures/<group>.json`, one entry per case with an explicit outcome:

- `id`, `html`, `buffers`: the change in output-buffer depth across the render (0 when balanced, above 0
  with `leaked` holding what the open buffers contain, below 0 when PHP closed buffers under the sentinel,
  the sentinel included);
- `id`, `error`: the exception class, for a case whose `php_throws` names that class; the regeneration
  fails when such a case renders, or throws another class.

No scratch path and no error message is recorded. Laravel salts an unresolved `@parent` marker at random,
so an unresolved marker in `html` or `leaked` is replaced by `##parent-placeholder##` where it stands.
Regeneration fails on any other exception and on a missing child result.
Provenance per file: generator, PHP version, locale, the provider class and every Composer package with
its version; `[environment.packages]` in `parity.toml` repeats the lock file's. `[fixtures] count` is the
number of case ids across all fixture files.

Fixtures come from the pinned image only, regenerated twice with identical bytes before they are
committed; on rz through a private `docker` shim that adds `--network host`, because the kit's command
does not pass it. CI runs the kit's command unchanged.

The Rust expectations for the differences live in the Rust tests, next to the row they prove, never in
the fixtures: exact HTML for `@break` and `@continue`, and for a rejected template the error kind, the
message and the source span, which is the structural boundary for a missing closer (`@endif`,
`@endforeach`, the end of the view), not the opener.

### 4.1 Rows

Rows start `planned` and are promoted only with the tests named on them or with a reviewed difference.

| Row (`parity.toml` id) | Status | Core | Proved by |
| --- | --- | --- | --- |
| `spaceless-block` | covered | yes | readme example, same line, text before and after, a body of only whitespace, two empty blocks, a block at end of file |
| `spaceless-nested` | covered | yes | two and three levels, text between inner blocks |
| `spaceless-literal-content` | covered | yes | `<pre>` (one line and several), `<textarea>`, a `<script>` template literal, inline elements, an HTML comment, text like `5 > 3 and 2 < 4`, a doctype |
| `spaceless-whitespace` | covered | no | each of the six bytes, CRLF and a lone CR, a mixed run, 100 spaces, a no-break space, U+2028, an ideographic space, a zero-width space, `> > <`, `> < > <` |
| `spaceless-rendered-content` | covered | yes | escaped and raw echoes, an include, a loop, a component, a named slot of the enclosing component, a component view wrapping its slot, `@push`/`@stack`, `@once`, `@section`, `@show`, `@if`, a layout around the block, a section with `@parent` inside the block, `@parent` outside the block |
| `directive-newlines` | covered | yes | newline, CRLF and CR after each directive, spaces then a newline, directives at end of file, directives glued to text |
| `directive-opener-arguments` | covered | no | a string, a number, two arguments, a space before the parentheses, an expression: each evaluated and ignored |
| `directive-syntax` | covered | no | case, `@@`, an email whose domain starts with the directive name, a longer name, `a@spaceless`, `é@spaceless`, `@verbatim`, Blade comments, both inside a block, inside an attribute and a script string |
| `provider-registration` | covered | yes | an app test renders through `SpacelessServiceProvider`, and `blade:check` passes the same template; the PHP fixtures come from the discovered provider |
| `registration-conflict` | diverged | no | PHP replaces a directive registered again (`closer-registered-again`); a closer that is already another directive, an opener that closes another block or belongs to a region, is rejected at registration and the application fails to boot. `@spaceless` registered over an inline, function or block directive is replaced, as in PHP |
| `package-discovery` | diverged | yes | Laravel for Rust has no package discovery: the app adds the provider |
| `directive-after-comment` | diverged | no | a comment touching a directive, its argument list or its newline: PHP removes the comment and joins the text around it, oxblade keeps the pieces apart (`directive-after-a-comment` and twelve more); bowerbird-si/oxblade#115 |
| `shared-closer` | diverged | no | a second block closing with `@endspaceless`: PHP keeps one handler per name, oxblade one per block (`other-block-shares-the-closer`, `spaceless-shares-the-other-closer`) |
| `spaceless-unclosed` | diverged | no | a missing closer, or a closer in the `@else` branch that never runs: PHP leaves its buffers unbalanced; template error |
| `endspaceless-unopened` | diverged | no | PHP closes a buffer it does not own; template error at the closer |
| `block-across-control-flow` | diverged | no | opened in one `@if` branch and closed in another, an opener in each branch and one closer after `@endif`, or opened in a `@foreach` and closed after `@endforeach`: PHP balances the buffers; template error at the boundary |
| `block-across-views` | diverged | no | opened in one included view, closed in another: PHP balances; template error |
| `block-crosses-another-capture` | diverged | no | a `@push` or a section opened inside the block and closed after it: PHP balances; template error |
| `block-exited-early` | diverged | no | `@break`/`@continue` inside: the part rendered so far is collapsed and written, then the loop continues; PHP leaves a buffer open |
| `directive-closer-arguments` | diverged | no | `@endspaceless(1, 2)`, `@endspaceless (1)`, `@endspaceless()`: template error; PHP ignores them |
| `directive-opener-arguments-unparsable` | diverged | no | `@spaceless(1 +)`, `@spaceless($x)`: template error; PHP ignores them. `@spaceless(` never closed: template error; PHP leaves the `(` as text |
| `directive-opener-arguments-fail-to-check-or-evaluate` | diverged | no | `@spaceless(1 / 0)` fails the checker and the render, `@spaceless(missing)` the render; PHP discards the expression |
| `binding-inside-block` | diverged | no | a binding made with `@let` inside the block ends with the block; PHP's variable is still readable after |
| `directive-text-inside-an-echo` | diverged | no | `{{ '@endspaceless' }}` inside a block renders as text; PHP has a parse error |
| `parent-inside-block` | diverged | no | `@parent` written directly inside a block is a render error ("@parent is not supported inside @spaceless"); PHP keeps the placeholder. In a section nested in the block it works as in PHP |

The design PR lists every row with the tests and cases that will prove it. Each fixture id is accounted for
exactly once: by the group test that compares it, or by the diverged test that states its exact HTML or
its diagnostic (kind, message and the source span). Once those tests pass the level is `full`: 9 covered,
16 diverged, 0 planned. Coverage is 9 of 25 rows (36%), under the tracker's bar.

### 4.2 Differences from PHP

Each `diverged` row, for the README and the migration guide:

- **An unbalanced block is a template error.** PHP leaves its output buffers unbalanced: the block
  comes back uncollapsed with what was rendered before it stuck in an open buffer, or a stray closer
  closes a buffer it does not own. The port fails the render and `blade:check` at the boundary.
- **A block is paired inside one template, one branch, one loop and one capture.** PHP pairs the buffers
  at runtime, so a block may open in one branch or view and close in another, or open before a `@push` and
  close inside it. oxblade pairs the directive where it is written: template error at the boundary.
- **`@break` and `@continue` inside a block** apply the directive to the part rendered so far, then the
  loop exits or advances. PHP leaves the buffer open.
- **Arguments must be oxblade expressions and the closer takes none.** The opener ignores arguments that
  parse, check and evaluate; one that fails any of the three is an error. The closer rejects any argument,
  even `()`.
- **`@parent` written directly inside a block is a render error**, whether or not the block had whitespace
  to remove. PHP keeps the parent placeholder through the buffer. Inside a section nested in the block it
  works as in PHP.
- **A binding made inside a block ends with it.** Declare it before the block.
- **A directive's name inside an echo is text.** PHP has a parse error there.
- **No package discovery.** Add `SpacelessServiceProvider` to the app's providers.
- **A registration conflict is an error.** PHP replaces a directive registered again; a closer owned by
  another kind of directive is rejected, and the application fails to boot.
- **Blocks that share a closer keep their own handlers**, where PHP keeps one handler per name.
- **A comment that touches a directive is read differently**, where PHP removes the comment and joins
  the text before it looks for directives and their newlines.
- **Blade's compiler replaces the first textual occurrence of a directive**, not the one it matched, in
  PHP and in oxblade: `a@spaceless` followed by `@spaceless` on a later line turns the earlier text into
  the directive (laravel/framework#62792).

## 5. Repository work

1. Scaffold (done: kit v0.2.8, commit 06aa672). Create the public repository, push `main`.
2. PR `feat(design)`: this plan in `design/`, decision 0001 (a native block directive), the oracle, the
   cases, the fixtures generated in the pinned image, and `parity.toml` with every row `planned`.
3. PR `feat`: `spaceless`, `blade::register`, the provider, the conformance test (every fixture compared;
   an exact expectation for each diverged case), unit, budget, feature and app tests, the quick start; rows
   promoted with those tests.
4. Docs: `index`, `getting-started`, `spaceless` (what it does, when not to use it), `laravel`,
   `migrating-from-php`. README and docs prose go to Opus; the result is reviewed here.
5. Release audit: a `review-port` audit by a new read-only Codex `gpt-6.2-sol` at `xhigh` on the
   candidate commit: the matrix against the code and fixtures, the quick start compiled and run, the parity
   claims, the tier and the bump. Fix every finding and rerun until clean; record it on the release PR.
6. Release PR `chore(release): v0.1.0`: `kit release` to propose, `kit release --apply` on the branch,
   review the changelog draft, set `status = "alpha"` and `[readme] listed = true` (the brief approves the
   listing), run `scripts/kit readme`, fast-forward after green CI.
7. `kit release --setup --apply` also checks that the crate name is free on crates.io and stops if it is
   taken; then setup again with repository admin access to confirm the effective rules and action
   permissions; freeze `main`; dispatch `release.yml`. After Verify and Tag pass, ask the orchestrator for
   the 0600 token file and bootstrap the verified archive with the kit commit the package pins
   (`python3 -I bin/kit --root <package> release bootstrap --version … --run-id <original run>
   --token-file …`), from a fresh checkout of that commit outside the package. The orchestrator switches
   the crate to trusted publishing only and revokes the token; then rerun the failed jobs; check the
   release, crates.io and docs.rs; unfreeze `main`. Team ownership and two named
   owners with a recovery path are set as first-release follow-through, before anyone outside gets write
   access.
8. Catalogue entry in `bowerbird-si/docs`, pinned to the release commit; the orchestrator deploys.
9. Report to the orchestrator with the coverage number; a tracker entry only if the coverage clears the
   bar.

Not security-sensitive: the function deletes whitespace bytes between two literal bytes of already
rendered HTML and parses nothing into code. It is not a sanitizer. `security_sensitive = false`.

## 6. Oxblade

Two engine gaps were filed and both are closed in oxblade 0.3.2: bowerbird-si/oxblade#71 (`@parent` in a
block body: kept on an unchanged forward, with `body_has_deferred_parent()` for directives that rewrite)
and bowerbird-si/oxblade#67 (`try_register_blade_extensions`, the fallible package hook). The crate
requires 0.3.2. Nothing else is needed from the engine.
