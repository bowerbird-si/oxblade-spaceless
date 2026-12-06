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
/// PHP replaces a directive that is registered again. Here, when another registration already owns
/// `@endspaceless` as another kind of directive, oxblade rejects the registration and the application
/// fails to boot with oxblade's message. A second registration of `@spaceless` replaces the first, as
/// in PHP.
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
