//! Quick start: the README shows this program, and CI builds and runs it.

use oxblade::engine::Environment;
use oxblade::loader::MemoryLoader;

fn main() -> oxblade::error::Result<()> {
    let views = MemoryLoader::new().view(
        "page",
        "@spaceless\n<nav>\n    <a href=\"/\">Home</a>\n    <a href=\"/about\">About</a>\n</nav>\n@endspaceless\n",
    );
    let env = oxblade_spaceless::blade::register(Environment::builder(views))?.build();
    print!("{}", env.render_json("page", &serde_json::json!({}))?);
    Ok(())
}
