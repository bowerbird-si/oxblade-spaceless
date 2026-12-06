//! The directives on their own, without fixtures.
#![cfg(feature = "blade")]
// Test code may unwrap and expect.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use oxblade::{
    engine::Environment,
    error::{ErrorKind, Result},
    loader::MemoryLoader,
    region::Registration,
};

fn environment(views: &[(&str, &str)]) -> Result<Environment<MemoryLoader>> {
    let mut loader = MemoryLoader::new();
    for (name, source) in views {
        loader = loader.view(*name, *source);
    }
    Ok(oxblade_spaceless::blade::register(Environment::builder(loader))?.build())
}

#[test]
fn a_taken_closing_name_is_rejected() {
    let error = oxblade_spaceless::blade::register(
        Environment::builder(MemoryLoader::new())
            .directive("endspaceless", "taken")
            .unwrap(),
    )
    .err()
    .expect("the closing name is already a directive");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("closing name `@endspaceless` is already a directive"),
        "{error}"
    );
}

#[test]
fn a_closer_owned_by_a_function_directive_is_rejected() {
    let builder = Environment::builder(MemoryLoader::new())
        .directive_fn("endspaceless", |_, out, _| out.raw("taken"))
        .unwrap();
    let error = oxblade_spaceless::blade::register(builder)
        .err()
        .expect("`@endspaceless` is a function directive");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("closing name `@endspaceless` is already a directive"),
        "{error}"
    );
}

#[test]
fn a_closer_owned_by_an_include_alias_is_rejected() {
    let builder = Environment::builder(MemoryLoader::new().view("partial", "<p>"))
        .alias_include("partial", "endspaceless")
        .unwrap();
    let error = oxblade_spaceless::blade::register(builder)
        .err()
        .expect("`@endspaceless` is an include alias");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("closing name `@endspaceless` is already a directive"),
        "{error}"
    );
}

#[test]
fn an_opener_that_closes_another_block_is_rejected() {
    let error = oxblade_spaceless::blade::register(
        Environment::builder(MemoryLoader::new())
            .block_directive_fn("wrap", "spaceless", |_, body, out, _| out.raw(body.as_str()))
            .expect("`spaceless` is free"),
    )
    .err()
    .expect("`@spaceless` closes another block");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("`@spaceless`: this name closes a block directive"),
        "{error}"
    );
}

#[test]
fn registering_again_replaces_the_directive() {
    // A different block directive owns both names first. Its marker must be gone afterwards.
    let builder = Environment::builder(MemoryLoader::new().view("page", "@spaceless <b> </b> @endspaceless"))
        .block_directive_fn("spaceless", "endspaceless", |_, body, out, _| {
            out.raw("[first]")?;
            out.raw(body.as_str())
        })
        .unwrap();
    let env = oxblade_spaceless::blade::register(builder).unwrap().build();
    assert_eq!(
        env.render_json("page", &serde_json::json!({})).unwrap(),
        "<b></b> "
    );
}

#[test]
fn an_opener_owned_by_a_region_is_rejected() {
    let builder = Environment::builder(MemoryLoader::new())
        .region_fn("spaceless", "endregion", Registration::new("demo", "1"), |_| {
            Ok(())
        })
        .unwrap();
    let error = oxblade_spaceless::blade::register(builder)
        .err()
        .expect("`@spaceless` belongs to a region");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("`@spaceless`: this name belongs to a region"),
        "{error}"
    );
}

#[test]
fn a_closer_owned_by_a_region_is_rejected() {
    let builder = Environment::builder(MemoryLoader::new())
        .region_fn("region", "endspaceless", Registration::new("demo", "1"), |_| {
            Ok(())
        })
        .unwrap();
    let error = oxblade_spaceless::blade::register(builder)
        .err()
        .expect("`@endspaceless` is a region's closer");
    assert_eq!(error.kind, ErrorKind::Compile);
    assert!(
        error
            .message
            .contains("closing name `@endspaceless` is already a directive"),
        "{error}"
    );
}

#[test]
fn the_body_is_rendered_in_the_callers_data() {
    let env = environment(&[(
        "page",
        "@let(component = 'kept')\n@spaceless {{ component }}:{{ n + 1 }} <b> </b>@endspaceless\n",
    )])
    .unwrap();
    let html = env.render_json("page", &serde_json::json!({ "n": 1 })).unwrap();
    assert_eq!(html, "kept:2 <b></b>");
}

#[test]
fn a_block_is_an_error_in_a_plain_text_render() {
    let env = oxblade_spaceless::blade::register(
        Environment::builder(MemoryLoader::new().view("page", "@spaceless<p> </p>@endspaceless"))
            .plain_text(true),
    )
    .unwrap()
    .build();
    let error = env.render_json("page", &serde_json::json!({})).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Render);
}
