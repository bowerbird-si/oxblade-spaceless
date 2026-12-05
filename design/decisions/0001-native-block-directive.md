# 0001: the directives are a native oxblade block directive

Date: 2026-12-05

## Context

hedronium/spaceless-blade is a pair of Blade directives: `@spaceless` starts an output buffer and
`@endspaceless` echoes `preg_replace('/>\s+</', '><', ob_get_clean())`. A port needs the rendered body of
a block, which oxblade 0.2 could not give a package. The first design expanded the two directives into a
synthetic component tag around a guard comment. It rendered the same bytes for plain blocks, but a
component takes ownership of what is inside it: a named slot of the enclosing component declared inside the
block went to the wrong component, and `@parent` lost its placeholder.

## Decision

Register one Rust block directive, `block_directive_fn("spaceless", "endspaceless", …)`, on oxblade 0.3.2
or later. The engine lexes and pairs the directives, captures the body after it renders in the caller's
scope, and charges the capture against the render's output budget. The directive removes the whitespace
between `>` and `<` with one byte scan and writes the result.

Because the directive rewrites its body, it returns an error when its own capture contains a `@parent`
marker (`DirectiveContext::body_has_deferred_parent()`): oxblade can carry the placeholder only through a
body that is forwarded unchanged, and PHP keeps it through the buffer. That also holds for a body with
nothing to remove, so the rule is one rule. A section opened and closed inside the block captures separately
and resolves its own `@parent`.

## Consequences

- Balanced blocks render the same bytes as PHP, including named slots, stacks, sections and components
  inside the block.
- An unbalanced block is a template error at the directive's position, where PHP corrupts the response.
- A block is paired inside one template, one branch and one capture. PHP pairs the buffers at runtime.
- The crate requires oxblade 0.3.2. The public API (`spaceless`, `blade::register`,
  `SpacelessServiceProvider`) does not depend on how the engine implements the capture.
