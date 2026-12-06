//! The service provider in a Laravel for Rust application.
#![cfg(feature = "laravel")]
// Test code may unwrap and expect.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::fs;

use laravel::{
    Application,
    config::{Config, Env},
    foundation::ServiceProvider,
    testing::MakesConsoleRequests,
    view::view,
};
use oxblade_laravel::{BladeEngine, BladeServiceProvider, register_blade_extensions};
use oxblade_spaceless::laravel::SpacelessServiceProvider;

fn write_page(root: &tempfile::TempDir, page: &str) {
    let views = root.path().join("resources/views");
    fs::create_dir_all(&views).unwrap();
    fs::write(views.join("page.blade.html"), page).unwrap();
}

fn app(root: &tempfile::TempDir, page: &str) -> Application {
    write_page(root, page);
    Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(SpacelessServiceProvider);
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .create()
}

async fn render(app: &Application) -> laravel::Result<String> {
    app.scope(async || view("page", ()).render().map(|html| html.into_string()))
        .await
}

#[tokio::test]
async fn provider_registers_the_directives() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let app = app(
        &root,
        "@spaceless\n<nav>\n    <a href=\"/\">Home</a>\n    <a href=\"/about\">About</a>\n</nav>\n@endspaceless\n",
    );
    app.boot().await.map_err(|error| error.to_string())?;
    let html = render(&app).await.map_err(|error| error.to_string())?;
    assert_eq!(
        html,
        "<nav><a href=\"/\">Home</a><a href=\"/about\">About</a></nav>\n"
    );
    app.command("blade:check").await.assert_successful();
    Ok(())
}

/// Registers `@endspaceless` as an inline directive before the package's provider runs.
struct TakenCloser;

impl ServiceProvider for TakenCloser {
    fn config(&self, config: &mut Config, _: &Env) {
        register_blade_extensions(config, |blade, _| {
            blade.directive("endspaceless", "taken").expect("free")
        });
    }
}

#[tokio::test]
async fn registration_conflict_fails_boot() {
    let root = tempfile::tempdir().unwrap();
    write_page(&root, "@spaceless<p> </p>@endspaceless");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(TakenCloser);
            providers.add(SpacelessServiceProvider);
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .create();
    let error = app.boot().await.expect_err("the conflict stops boot");
    let message = error.to_string();
    assert!(
        message.contains("closing name `@endspaceless` is already a directive"),
        "{message}"
    );
}

#[tokio::test]
async fn nothing_is_registered_without_the_provider() -> Result<(), Box<dyn std::error::Error>> {
    let root = tempfile::tempdir()?;
    let page = "@spaceless <b> </b> @endspaceless";
    write_page(&root, page);
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .create();
    app.boot().await.map_err(|error| error.to_string())?;
    // Without the provider the names are plain text: nothing was discovered or registered.
    assert_eq!(render(&app).await.map_err(|error| error.to_string())?, page);
    Ok(())
}

#[tokio::test]
async fn the_checker_rejects_an_opener_argument_that_divides_by_zero() {
    let root = tempfile::tempdir().unwrap();
    write_page(&root, "@spaceless(1 / 0)<p> </p>@endspaceless");
    let app = Application::configure()
        .for_testing(root.path())
        .with_providers(|providers| {
            providers.add(SpacelessServiceProvider);
            providers.add(BladeServiceProvider::new(|_| BladeEngine::new()));
        })
        .create();
    app.boot().await.unwrap();
    app.command("blade:check").await.assert_failed();
}
