//! Register the directives on a Blade environment.

// Provenance: translated from hedronium/spaceless-blade v3.0.0 (MIT), src/SpacelessBladeProvider.php,
// whose `boot()` registers the same two directives with `Blade::directive`.
// https://github.com/Hedronium/SpacelessBlade

use oxblade::{
    engine::EnvironmentBuilder,
    error::{Error, ErrorKind, Result},
    loader::Loader,
};

use crate::spaceless::spaceless;

/// The opening directive, without its `@`.
const DIRECTIVE: &str = "spaceless";
/// The closing directive, without its `@`.
const END_DIRECTIVE: &str = "endspaceless";

/// Registers `@spaceless` and `@endspaceless` on a Blade environment builder.
///
/// PHP equivalent: `SpacelessBladeProvider::boot()` in hedronium/spaceless-blade, which registers the
/// same two directives with `Blade::directive`. Here they are one block directive.
///
/// Everything between the two directives renders first; then the whitespace between `>` and `<` is
/// removed from the result, as [`spaceless`] does. The block must open and close in the same template,
/// branch, loop and capture; otherwise the template fails to compile.
///
/// # Errors
///
/// oxblade rejects the registration when `@endspaceless` is already another directive (an inline or
/// function directive, an include alias, a region's closer), when `@spaceless` already closes another
/// block directive, or when `@spaceless` belongs to a region; the builder is consumed.
/// PHP replaces a directive that is registered again, whatever its kind. Registering `@spaceless` over
/// an earlier inline, function or block directive replaces it, as in PHP. Another block directive may
/// close with `@endspaceless` too; each block then keeps its own handler, where PHP would keep one
/// handler for the name.
///
/// ```
/// use oxblade::engine::Environment;
/// use oxblade::loader::MemoryLoader;
///
/// let views = MemoryLoader::new().view("page", "@spaceless('ignored')\n<p>a</p> <p>b</p>\n@endspaceless\n");
/// let env = oxblade_spaceless::blade::register(Environment::builder(views))
///     .expect("the directive names are free")
///     .build();
/// assert_eq!(env.render_json("page", &serde_json::json!({})).unwrap(), "<p>a</p><p>b</p>\n");
/// ```
pub fn register<L: Loader>(blade: EnvironmentBuilder<L>) -> Result<EnvironmentBuilder<L>> {
    blade.block_directive_fn(DIRECTIVE, END_DIRECTIVE, |_, body, out, cx| {
        if cx.body_has_deferred_parent() {
            return Err(parent_not_supported());
        }
        out.raw(&spaceless(body.as_str()))
    })
}

/// The error for a `@parent` written directly inside a block.
///
/// PHP keeps the parent's placeholder through its output buffer. oxblade can carry the placeholder only
/// through a body that a directive forwards unchanged, and this directive rewrites its body. A `@parent`
/// inside a section opened and closed within the block is not affected: the section resolves it.
fn parent_not_supported() -> Error {
    Error::new(
        ErrorKind::Render,
        format!("@parent is not supported inside @{DIRECTIVE}"),
        None,
    )
}
