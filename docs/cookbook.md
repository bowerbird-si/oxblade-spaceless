# Cookbook

Worked, test-backed recipes for standalone oxblade environments, Laravel for Rust, feature-free HTML collapsing, loops, `@let` scope and safe inline markup.

The Rust examples mirror [`examples/quickstart.rs`](https://github.com/bowerbird-si/oxblade-spaceless/blob/main/crates/oxblade-spaceless/examples/quickstart.rs) and the integration tests in [`tests/blade.rs`](https://github.com/bowerbird-si/oxblade-spaceless/blob/main/crates/oxblade-spaceless/tests/blade.rs), [`tests/laravel.rs`](https://github.com/bowerbird-si/oxblade-spaceless/blob/main/crates/oxblade-spaceless/tests/laravel.rs), and [`tests/limits.rs`](https://github.com/bowerbird-si/oxblade-spaceless/blob/main/crates/oxblade-spaceless/tests/limits.rs).

## 1. Standalone oxblade environment

Call `oxblade_spaceless::blade::register` on your `EnvironmentBuilder` before calling `.build()`:

```rust
use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn render_nav() -> oxblade::error::Result<String> {
    let views = MemoryLoader::new().view(
        "page",
        "@spaceless\n<nav>\n    <a href=\"/\">Home</a>\n    <a href=\"/about\">About</a>\n</nav>\n@endspaceless\n",
    );
    let env = oxblade_spaceless::blade::register(Environment::builder(views))?.build();
    env.render_json("page", &serde_json::json!({}))
}
```

`register` returns `oxblade::error::Result<EnvironmentBuilder<L>>`. It fails with `ErrorKind::Compile` if `@endspaceless` is already registered as another directive, if `@spaceless` closes another block directive, or if `@spaceless` belongs to a region.

## 2. Laravel for Rust app with `blade:check`

Enable the `laravel` feature in `Cargo.toml` (`oxblade-spaceless = { version = "0.3", features = ["laravel"] }`) and add `SpacelessServiceProvider` next to `BladeServiceProvider`:

```rust
use laravel::{Application, testing::MakesConsoleRequests, view::view};
use oxblade_laravel::{BladeEngine, BladeServiceProvider};
use oxblade_spaceless::laravel::SpacelessServiceProvider;

async fn verify_blade_views(root: &std::path::Path) -> laravel::Result<String> {
    let app = Application::configure()
        .for_testing(root)
        .with_providers(|providers| {
            providers.add(SpacelessServiceProvider);
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .create();

    app.boot().await?;
    app.command("blade:check").await.assert_successful();

    app.scope(async || view("page", ()).render().map(|html| html.into_string())).await
}
```

Because Laravel for Rust has no package auto-discovery, omitting `SpacelessServiceProvider` leaves `@spaceless` and `@endspaceless` rendered literally as plain text.

## 3. Collapse rendered HTML without a template

With `default-features = false`, `oxblade_spaceless::spaceless` has zero external dependencies and returns `Cow<'_, str>`:

```rust
use std::borrow::Cow;
use oxblade_spaceless::spaceless;

// Copies once when ASCII whitespace sits between `>` and `<`.
let collapsed = spaceless("<ul>\n    <li>a</li>\n    <li>b</li>\n</ul>\n");
assert_eq!(collapsed, "<ul><li>a</li><li>b</li></ul>\n");
assert!(matches!(collapsed, Cow::Owned(_)));

// Borrows unchanged input without allocating.
let unchanged = spaceless("<i>a</i>\u{00a0}<i>b</i>");
assert!(matches!(unchanged, Cow::Borrowed("<i>a</i>\u{00a0}<i>b</i>")));
```

Only the six ASCII whitespace bytes (`\t`, `\n`, `\x0B`, `\x0C`, `\r`, and space) are removed between `>` and `<`. No-break spaces (`&nbsp;` or `\u{00a0}`), U+2028, U+3000, and U+200B stay intact, and leading or trailing whitespace outside tag boundaries is never trimmed.

## 4. Wrap loops while keeping `@let` bindings in scope

Because `@spaceless` renders its body in a child scope, declare any `@let` binding you need afterwards **before** the block. Keep `@foreach` and any `@if` branches wholly inside the block (or place `@spaceless ... @endspaceless` wholly inside one branch):

```blade
@let(section_title = 'Navigation')
@spaceless
<nav aria-label="{{ section_title }}">
    <ul>
        @foreach(links as link)
            <li><a href="{{ link.href }}">{{ link.label }}</a></li>
        @endforeach
    </ul>
</nav>
@endspaceless
<p>Rendered {{ section_title }}.</p>
```

If a loop runs `@break` or `@continue` inside a `@spaceless` block, the portion rendered before the break is still collapsed before the loop exits or advances.

## 5. Preserve visible spaces around inline tags, `<pre>`, `<textarea>`, and `<script>`

`@spaceless` operates on rendered HTML bytes without parsing tag semantics, matching PHP's `preg_replace('/>\s+</', '><', ...)`. Close the block before `<pre>`, `<textarea>`, `<script>`, or inline prose where spaces between adjacent tags are visible, then reopen after:

```blade
@spaceless
<article class="card">
    <header>
        <h2>{{ title }}</h2>
    </header>
@endspaceless
    <p><span>{{ author }}</span> <span>{{ published_at }}</span></p>
    <pre><code>{{ snippet }}</code></pre>
@spaceless
    <footer>
        <a href="{{ back_url }}">Back</a>
    </footer>
</article>
@endspaceless
```

## 6. Budget `Limits::output` for large collapsed blocks

When a `@spaceless` block removes whitespace, oxblade charges the captured body once and the rewritten output again against `Limits::output` (8 MiB by default). An unchanged body is forwarded for the capture charge alone. Raise `Limits::output` explicitly if a single large collapsed block exceeds half the default budget:

```rust
use oxblade::engine::{Environment, Limits, Options};
use oxblade::loader::MemoryLoader;

let options = Options {
    limits: Limits {
        output: 16 * 1024 * 1024,
        ..Limits::default()
    },
    ..Options::default()
};

let env = oxblade_spaceless::blade::register(
    Environment::builder(MemoryLoader::new().view("big", "@spaceless\n<ul><li>ok</li></ul>\n@endspaceless"))
        .options(options),
)?
.build();
```

Prefer splitting very large pages into smaller `@spaceless` blocks around navigation bars, grids, or tables rather than wrapping the entire document.

## Next steps

- Check every whitespace rule and edge case in [The @spaceless directive](spaceless.md).
- Review template differences from PHP in [Migrating from PHP](migrating-from-php.md).
- Diagnose registration, scope, `@parent`, and limit errors in [Troubleshooting](troubleshooting.md).
