//! Register the directives from a Laravel for Rust service provider.

use laravel::config::{Config, Env};
use laravel::foundation::ServiceProvider;
use oxblade_laravel::try_register_blade_extensions;

/// Registers `@spaceless` and `@endspaceless` with the application's Blade engine.
///
/// Add it to the application's providers, as you add any provider; Laravel for Rust has no package
/// discovery. A registration that oxblade rejects, because another registration owns one of the two
/// directive names, stops the application from booting with oxblade's message.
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
