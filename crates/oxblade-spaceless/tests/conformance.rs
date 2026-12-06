//! Compares the directives with the fixtures PHP generated in `conformance/`.
//!
//! A case in `block`, `whitespace`, `rendered` or `directives` must render the bytes PHP rendered. A case
//! in `differences` is a deliberate difference from PHP: the tests here state its exact result, and
//! `parity.toml` names both the case and the test.
#![cfg(feature = "blade")]
// Test code may unwrap and expect.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::{collections::BTreeMap, path::PathBuf};

use oxblade::{
    engine::Environment,
    error::{ErrorKind, Result},
    loader::MemoryLoader,
    value::{Value, ValueMap},
};
use serde::Deserialize;

const MATCHED: [&str; 4] = ["block", "whitespace", "rendered", "directives"];
const DIFFERENCES: &str = "differences";

#[derive(Deserialize)]
struct Group {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    id: String,
    template: String,
    rust: Option<String>,
    #[serde(default)]
    views: BTreeMap<String, Sources>,
    #[serde(default = "no_data")]
    data: serde_json::Value,
    #[serde(default)]
    html_data: Vec<String>,
}

fn no_data() -> serde_json::Value {
    serde_json::json!({})
}

#[derive(Deserialize)]
struct Sources {
    php: String,
    rust: Option<String>,
}

#[derive(Deserialize)]
struct OutcomeGroup {
    cases: Vec<Outcome>,
}

#[derive(Deserialize)]
struct Outcome {
    id: String,
    html: Option<String>,
    buffers: Option<i32>,
    leaked: Option<String>,
    error: Option<String>,
}

fn repository(path: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn read<T: serde::de::DeserializeOwned>(path: &str) -> T {
    let text = std::fs::read_to_string(repository(path)).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("{path}: {error}"))
}

fn cases(group: &str) -> Vec<Case> {
    read::<Group>(&format!("conformance/cases/{group}.json")).cases
}

fn outcomes(group: &str) -> BTreeMap<String, Outcome> {
    read::<OutcomeGroup>(&format!("conformance/fixtures/{group}.json"))
        .cases
        .into_iter()
        .map(|outcome| (outcome.id.clone(), outcome))
        .collect()
}

fn case(group: &str, id: &str) -> Case {
    cases(group)
        .into_iter()
        .find(|case| case.id == id)
        .unwrap_or_else(|| panic!("no case {id} in {group}"))
}

/// The oxblade sources of a case, by view name.
fn sources(case: &Case) -> Vec<(String, String)> {
    let mut sources: Vec<_> = case
        .views
        .iter()
        .map(|(name, sources)| {
            (
                name.clone(),
                sources.rust.clone().unwrap_or_else(|| sources.php.clone()),
            )
        })
        .collect();
    sources.push((
        "main".to_owned(),
        case.rust.clone().unwrap_or_else(|| case.template.clone()),
    ));
    sources
}

/// Renders the case's `main` view with the directives registered.
fn render(case: &Case) -> Result<String> {
    let mut loader = MemoryLoader::new();
    for (name, source) in sources(case) {
        loader = loader.view(name, source);
    }
    let env = oxblade_spaceless::blade::register(Environment::builder(loader))
        .expect("the directive names are free")
        .build();
    if case.html_data.is_empty() {
        return env.render_json("main", &case.data);
    }
    let mut data = ValueMap::new();
    for (key, value) in case.data.as_object().expect("data is a JSON object") {
        let value = if case.html_data.contains(key) {
            Value::html(value.as_str().expect("trusted HTML is a string"))
        } else {
            Value::Json(value)
        };
        data.insert(key.clone(), value);
    }
    env.render("main", data)
}

/// What the port does with a case in `differences`.
enum Expected {
    /// The exact HTML.
    Html(&'static str),
    /// The error kind, a part of its message, the source text at the error's span, and where the
    /// message places it (`view:line:column`).
    Error(ErrorKind, &'static str, &'static str, &'static str),
}

fn assert_difference(id: &str, expected: Expected) {
    let case = case(DIFFERENCES, id);
    match (render(&case), expected) {
        (Ok(html), Expected::Html(expected)) => assert_eq!(html, expected, "case {id}"),
        (Err(error), Expected::Error(kind, message, at, location)) => {
            assert_eq!(error.kind, kind, "case {id}: {error}");
            assert!(error.message.contains(message), "case {id}: {error}");
            let placed = format!(" at {location}");
            assert!(
                error.to_string().contains(&placed),
                "case {id}: not at {location}: {error}"
            );
            let span = error
                .span
                .unwrap_or_else(|| panic!("case {id}: no source span in {error}"));
            let range = span.start as usize..span.end as usize;
            let found = sources(&case)
                .iter()
                .any(|(_, source)| source.get(range.clone()) == Some(at));
            assert!(found, "case {id}: {at:?} is not at the span of: {error}");
        }
        (Ok(html), Expected::Error(..)) => panic!("case {id}: rendered {html:?}, expected an error"),
        (Err(error), Expected::Html(expected)) => panic!("case {id}: {error}, expected {expected:?}"),
    }
}

fn assert_group_matches(group: &str) {
    let outcomes = outcomes(group);
    let cases = cases(group);
    assert_eq!(
        cases.len(),
        outcomes.len(),
        "{group}: cases and fixtures differ in number"
    );
    for case in &cases {
        let outcome = outcomes
            .get(&case.id)
            .unwrap_or_else(|| panic!("{group}: no fixture for {}", case.id));
        assert_eq!(
            outcome.buffers,
            Some(0),
            "{group}#{}: PHP left a buffer open",
            case.id
        );
        assert!(outcome.error.is_none(), "{group}#{}: PHP threw", case.id);
        assert!(outcome.leaked.is_none(), "{group}#{}: PHP leaked output", case.id);
        let expected = outcome.html.as_deref().unwrap();
        match render(case) {
            Ok(html) => assert_eq!(html, expected, "case {} in {group}", case.id),
            Err(error) => panic!("case {} in {group}: {error}", case.id),
        }
    }
}

#[test]
fn block_matches_php() {
    assert_group_matches("block");
}

#[test]
fn whitespace_matches_php() {
    assert_group_matches("whitespace");
}

#[test]
fn rendered_matches_php() {
    assert_group_matches("rendered");
}

#[test]
fn directives_matches_php() {
    assert_group_matches("directives");
}

#[test]
fn unclosed_block_is_a_template_error() {
    // A missing closer is reported at the end of the view, with the opener's position as help.
    assert_difference(
        "unclosed-at-end",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:4:1"),
    );
    assert_difference(
        "unclosed-with-text-after",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:5:1"),
    );
    assert_difference(
        "nested-unclosed-inner",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:5:1"),
    );
    // The closer sits in the branch that never runs: the error is at the branch's boundary.
    assert_difference(
        "closed-in-the-else-branch",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@else", "main:1:23"),
    );
}

#[test]
fn unopened_closer_is_a_template_error() {
    assert_difference(
        "unopened-with-text-around",
        Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:2:1",
        ),
    );
    assert_difference(
        "unopened-alone",
        Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:1:1",
        ),
    );
}

#[test]
fn block_across_control_flow_is_a_template_error() {
    // PHP balances the buffers in all three; here the block must close inside its branch or iteration.
    assert_difference(
        "opened-and-closed-in-separate-branches",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@endif", "main:1:24"),
    );
    assert_difference(
        "opened-in-a-loop-closed-after",
        Expected::Error(
            ErrorKind::Parse,
            "expected @endspaceless",
            "@endforeach",
            "main:1:34",
        ),
    );
    assert_difference(
        "opened-in-each-branch-closed-after",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@else", "main:1:25"),
    );
}

#[test]
fn block_across_views_is_a_template_error() {
    // The opener's view ends without the closer.
    assert_difference(
        "opened-and-closed-in-included-views",
        Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "start:2:6"),
    );
}

#[test]
fn block_crossing_another_capture_is_a_template_error() {
    assert_difference(
        "crosses-a-push",
        Expected::Error(
            ErrorKind::Parse,
            "expected @endpush",
            "@endspaceless",
            "main:1:52",
        ),
    );
    assert_difference(
        "crosses-a-section",
        Expected::Error(
            ErrorKind::Parse,
            "expected @endsection",
            "@endspaceless",
            "main:1:37",
        ),
    );
}

#[test]
fn break_and_continue_forward_the_partial_body() {
    // @break exits the loop after the directive has written what was rendered so far.
    assert_difference("break-inside", Expected::Html("before  <b>x</b><i>y</i>  after"));
    // @continue advances to the next iteration the same way.
    assert_difference(
        "continue-inside",
        Expected::Html("<b>1</b><i>y</i>   <b>2</b><i>y</i>  after"),
    );
}

#[test]
fn closer_arguments_are_rejected() {
    assert_difference(
        "closer-with-arguments",
        Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "1, 2",
            "main:3:15",
        ),
    );
    assert_difference(
        "closer-with-space-then-arguments",
        Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "1",
            "main:3:16",
        ),
    );
    assert_difference(
        "closer-empty-parentheses",
        Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "",
            "main:3:15",
        ),
    );
}

#[test]
fn unparsable_opener_arguments_are_rejected() {
    // The span is the position where an expression was expected, just after `1 `.
    assert_difference(
        "opener-argument-the-parser-rejects",
        Expected::Error(ErrorKind::Syntax, "expected an expression", "", "main:1:15"),
    );
    assert_difference(
        "opener-argument-php-variable",
        Expected::Error(ErrorKind::Syntax, "expected an expression", "$", "main:1:12"),
    );
}

#[test]
fn opener_arguments_are_checked_and_evaluated() {
    assert_difference(
        "opener-argument-divides-by-zero",
        Expected::Error(ErrorKind::Render, "division by zero", "1 / 0", "main:1:14"),
    );
    assert_difference(
        "opener-argument-missing-variable",
        Expected::Error(ErrorKind::Render, "`missing`", "missing", "main:1:14"),
    );
}

#[test]
fn binding_made_inside_the_block_ends_with_it() {
    assert_difference(
        "binding-made-inside-the-block",
        Expected::Error(ErrorKind::Render, "`msg`", "msg", "main:1:57"),
    );
}

#[test]
fn directive_text_inside_an_echo_is_text() {
    assert_difference(
        "directive-text-inside-an-echo",
        Expected::Html("<div>@endspaceless </div>\n"),
    );
}

#[test]
fn parent_inside_the_block_is_an_error() {
    assert_difference(
        "parent-inside-the-block",
        Expected::Error(
            ErrorKind::Render,
            "@parent is not supported inside @spaceless",
            "@spaceless <b>x</b> @parent <i>y</i> @endspaceless",
            "main:3:3",
        ),
    );
}

#[test]
fn every_fixture_id_is_accounted_for_once() {
    let all: Vec<String> = MATCHED
        .iter()
        .chain(std::iter::once(&DIFFERENCES))
        .flat_map(|group| outcomes(group).into_keys())
        .collect();
    let unique: std::collections::BTreeSet<_> = all.iter().cloned().collect();
    assert_eq!(all.len(), unique.len(), "a case id appears in two fixtures");

    let diverged = [
        "unclosed-at-end",
        "unclosed-with-text-after",
        "nested-unclosed-inner",
        "closed-in-the-else-branch",
        "unopened-with-text-around",
        "unopened-alone",
        "opened-and-closed-in-separate-branches",
        "opened-in-a-loop-closed-after",
        "opened-in-each-branch-closed-after",
        "opened-and-closed-in-included-views",
        "crosses-a-push",
        "crosses-a-section",
        "break-inside",
        "continue-inside",
        "closer-with-arguments",
        "closer-with-space-then-arguments",
        "closer-empty-parentheses",
        "opener-argument-the-parser-rejects",
        "opener-argument-php-variable",
        "opener-argument-divides-by-zero",
        "opener-argument-missing-variable",
        "binding-made-inside-the-block",
        "directive-text-inside-an-echo",
        "parent-inside-the-block",
    ];
    let mut accounted: std::collections::BTreeSet<String> = unique
        .iter()
        .filter(|id| outcomes(DIFFERENCES).contains_key(*id))
        .cloned()
        .collect();
    for group in MATCHED {
        accounted.extend(outcomes(group).into_keys());
    }
    assert_eq!(accounted, unique, "a fixture case is compared by no test");
    let stated: std::collections::BTreeSet<_> = diverged.iter().map(|id| id.to_string()).collect();
    let in_differences: std::collections::BTreeSet<_> = outcomes(DIFFERENCES).into_keys().collect();
    assert_eq!(stated, in_differences, "the differences without a stated result");
}
