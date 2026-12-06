//! Register the directives from a Laravel for Rust service provider.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;
use oxblade_laravel::try_register_blade_extensions;

/// Registers `@spaceless` and `@endspaceless` with the application's Blade engine.
///
/// PHP equivalent: `SpacelessBladeProvider::boot()` in hedronium/spaceless-blade, which Composer and
/// Laravel discover by themselves. Add this provider to the application's providers; Laravel for Rust
/// has no package discovery.
///
/// # Name conflicts
///
/// PHP replaces a directive that is registered again, whatever its kind. Here the registration is
/// rejected, and the application fails to boot with oxblade's message, when `@endspaceless` is already
/// another directive (an inline or function directive, an include alias, a region's closer), when
/// `@spaceless` already closes another block directive, or when `@spaceless` belongs to a region.
/// Registering `@spaceless` over an earlier inline, function or block directive replaces it, as in PHP.
/// A block directive that closes with `@endspaceless` too is accepted, and each block keeps its own
/// handler; PHP would keep one handler for the name.
///
/// ```
/// use oxblade_laravel::{BladeEngine, BladeServiceProvider};
/// use oxblade_spaceless::laravel::SpacelessServiceProvider;
///
/// let app = laravel::Application::configure()
///     .with_providers(|providers| {
///         providers.add(SpacelessServiceProvider);
///         providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
///     })
///     .create();
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SpacelessServiceProvider;

impl ServiceProvider for SpacelessServiceProvider {
    fn config(&self, config: &mut Config, _: &Env) {
        try_register_blade_extensions(config, |blade, _| crate::blade::register(blade));
    }
}
