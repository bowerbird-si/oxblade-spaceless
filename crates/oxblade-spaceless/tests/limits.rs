//! The output budget bounds a block: oxblade charges the captured body once and a rewritten body again.
#![cfg(feature = "blade")]
// Test code may unwrap and expect.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use oxblade::{
    engine::{Environment, Limits, Options},
    error::{ErrorKind, Result},
    loader::MemoryLoader,
};

fn render(template: &str, output: usize) -> Result<String> {
    let limits = Limits {
        output,
        ..Limits::default()
    };
    let env = oxblade_spaceless::blade::register(
        Environment::builder(MemoryLoader::new().view("page", template)).options(Options {
            limits,
            ..Options::default()
        }),
    )
    .expect("the directive names are free")
    .build();
    env.render_json("page", &serde_json::json!({}))
}

/// The template renders at exactly `charged` bytes and exceeds the budget one byte below.
fn assert_charge(template: &str, charged: usize, html: &str) {
    assert_eq!(render(template, charged).unwrap(), html, "at the exact charge");
    let error = render(template, charged - 1).expect_err("one byte below the charge");
    assert_eq!(error.kind, ErrorKind::Limit);
    assert!(error.span.is_some(), "{error}");
}

#[test]
fn a_rewritten_body_is_charged_with_the_capture_and_the_result() {
    // Three captured bytes and two written.
    assert_charge("@spaceless()> <@endspaceless", 5, "><");
}

#[test]
fn an_unchanged_body_is_forwarded_for_the_capture_alone() {
    assert_charge("@spaceless()<p>@endspaceless", 3, "<p>");
}

#[test]
fn nested_blocks_charge_every_capture_and_rewrite() {
    // Two literal captures of three bytes, an inner rewrite of two and an outer rewrite of four.
    assert_charge(
        "@spaceless()> <@spaceless()> <@endspaceless\n@endspaceless",
        12,
        "><><",
    );
}

/// A block whose body is `tags` times ten bytes, each line losing one byte to the directive.
fn block(tags: usize) -> String {
    format!("@spaceless{}@endspaceless", "<i>x</i>\n".repeat(tags))
}

#[test]
fn a_large_block_stops_at_the_limit() {
    // oxblade's default output limit is 8 MiB. A 2 MB body and its 1.8 MB rewrite both fit.
    let default = Limits::default().output;
    let html = render(&block(200_000), default).expect("within the default budget");
    assert_eq!(html, format!("{}\n", "<i>x</i>".repeat(200_000)));
    // A 5 MB body and its rewrite do not: the capture and the rewrite are both charged.
    let error = render(&block(500_000), default).expect_err("above the default budget");
    assert_eq!(error.kind, ErrorKind::Limit);
}
