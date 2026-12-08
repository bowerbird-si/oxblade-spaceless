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
    engine::{Environment, EnvironmentBuilder},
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
    /// `blade::register` fails with a message holding this, because another directive owns a name.
    Rejected(&'static str),
    /// A second block directive closes with `@endspaceless` too, registered after (`other_last` is
    /// true) or before the package. The registration is accepted and the template renders `html`.
    SharedCloser { other_last: bool, html: &'static str },
}

/// A case in `differences` and what the port does with it.
struct Difference {
    id: &'static str,
    expected: Expected,
}

/// PHP leaves its output buffers unbalanced; here the template fails to compile.
const UNCLOSED: &[Difference] = &[
    // A missing closer is reported at the end of the view, with the opener's position as help.
    Difference {
        id: "unclosed-at-end",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:4:1"),
    },
    Difference {
        id: "unclosed-with-text-after",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:5:1"),
    },
    Difference {
        id: "nested-unclosed-inner",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:5:1"),
    },
    // The closer sits in the branch that never runs: the error is at the branch's boundary.
    Difference {
        id: "closed-in-the-else-branch",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@else", "main:1:23"),
    },
];

const UNOPENED: &[Difference] = &[
    Difference {
        id: "unopened-with-text-around",
        expected: Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:2:1",
        ),
    },
    Difference {
        id: "unopened-alone",
        expected: Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:1:1",
        ),
    },
];

/// PHP balances the buffers; here the block must close inside its branch or iteration.
const ACROSS_CONTROL_FLOW: &[Difference] = &[
    Difference {
        id: "opened-and-closed-in-separate-branches",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@endif", "main:1:24"),
    },
    Difference {
        id: "opened-in-a-loop-closed-after",
        expected: Expected::Error(
            ErrorKind::Parse,
            "expected @endspaceless",
            "@endforeach",
            "main:1:34",
        ),
    },
    Difference {
        id: "opened-in-each-branch-closed-after",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "@else", "main:1:25"),
    },
];

const ACROSS_VIEWS: &[Difference] = &[
    // The opener's view ends without the closer.
    Difference {
        id: "opened-and-closed-in-included-views",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "start:2:6"),
    },
];

const CROSSES_CAPTURE: &[Difference] = &[
    Difference {
        id: "crosses-a-push",
        expected: Expected::Error(
            ErrorKind::Parse,
            "expected @endpush",
            "@endspaceless",
            "main:1:52",
        ),
    },
    Difference {
        id: "crosses-a-section",
        expected: Expected::Error(
            ErrorKind::Parse,
            "expected @endsection",
            "@endspaceless",
            "main:1:37",
        ),
    },
];

const EXITED_EARLY: &[Difference] = &[
    // @break exits the loop after the directive has written what was rendered so far.
    Difference {
        id: "break-inside",
        expected: Expected::Html("before  <b>x</b><i>y</i>  after"),
    },
    // @continue advances to the next iteration the same way.
    Difference {
        id: "continue-inside",
        expected: Expected::Html("<b>1</b><i>y</i>   <b>2</b><i>y</i>  after"),
    },
];

const CLOSER_ARGUMENTS: &[Difference] = &[
    Difference {
        id: "closer-with-arguments",
        expected: Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "1, 2",
            "main:3:15",
        ),
    },
    Difference {
        id: "closer-with-space-then-arguments",
        expected: Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "1",
            "main:3:16",
        ),
    },
    Difference {
        id: "closer-empty-parentheses",
        expected: Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "",
            "main:3:15",
        ),
    },
    // PHP finds no closing parenthesis after the closer: the `(` is literal text.
    Difference {
        id: "closer-unclosed-parenthesis",
        expected: Expected::Error(ErrorKind::Lex, "unclosed directive arguments", "(", "main:3:14"),
    },
];

const UNPARSABLE_ARGUMENTS: &[Difference] = &[
    // The span is the position where an expression was expected, just after `1 `.
    Difference {
        id: "opener-argument-the-parser-rejects",
        expected: Expected::Error(ErrorKind::Syntax, "expected an expression", "", "main:1:15"),
    },
    Difference {
        id: "opener-argument-php-variable",
        expected: Expected::Error(ErrorKind::Syntax, "expected an expression", "$", "main:1:12"),
    },
    // PHP finds no closing parenthesis: the directive takes no argument and the `(` is literal text.
    Difference {
        id: "opener-unclosed-parenthesis",
        expected: Expected::Error(ErrorKind::Lex, "unclosed directive arguments", "(", "main:1:11"),
    },
];

const EVALUATED_ARGUMENTS: &[Difference] = &[
    Difference {
        id: "opener-argument-divides-by-zero",
        expected: Expected::Error(ErrorKind::Render, "division by zero", "1 / 0", "main:1:14"),
    },
    Difference {
        id: "opener-argument-missing-variable",
        expected: Expected::Error(ErrorKind::Render, "`missing`", "missing", "main:1:14"),
    },
];

const BINDING: &[Difference] = &[Difference {
    id: "binding-made-inside-the-block",
    expected: Expected::Error(ErrorKind::Render, "`msg`", "msg", "main:1:57"),
}];

const ECHO_TEXT: &[Difference] = &[Difference {
    id: "directive-text-inside-an-echo",
    expected: Expected::Html("<div>@endspaceless </div>\n"),
}];

const PARENT: &[Difference] = &[Difference {
    id: "parent-inside-the-block",
    expected: Expected::Error(
        ErrorKind::Render,
        "@parent is not supported inside @spaceless",
        "@spaceless <b>x</b> @parent <i>y</i> @endspaceless",
        "main:3:3",
    ),
}];

/// PHP replaces a directive that is registered again; here a closer owned by another directive is
/// rejected.
const REGISTRATION_CONFLICT: &[Difference] = &[Difference {
    id: "closer-registered-again",
    expected: Expected::Rejected("closing name `@endspaceless` is already a directive"),
}];

/// PHP keeps one handler per directive name, owned by whoever registered last. oxblade lets blocks share
/// a closer, and each keeps its own handler.
const SHARED_CLOSER: &[Difference] = &[
    Difference {
        id: "other-block-shares-the-closer",
        expected: Expected::SharedCloser {
            other_last: false,
            html: "[other]<p> </p>",
        },
    },
    Difference {
        id: "spaceless-shares-the-other-closer",
        expected: Expected::SharedCloser {
            other_last: true,
            html: "<p></p>",
        },
    },
];

/// Laravel removes Blade comments before it looks for directives and joins the text around them.
/// oxblade 0.4 matches that comment stripping for directives, escapes, and opener arguments; the
/// remaining differences here are that unbalanced blocks are template errors (where PHP leaves
/// buffers open or closes an unowned buffer), closer arguments are rejected, and a lone `\r` before
/// a comment is not joined with a `\n` after it.
const AFTER_COMMENT: &[Difference] = &[
    // The carriage return before the comment and the line feed after it are one newline in PHP.
    Difference {
        id: "comment-between-closer-and-its-cr-lf",
        expected: Expected::Html("<p></p>\nX"),
    },
    // Matches PHP in oxblade 0.4.
    Difference {
        id: "comment-inside-opener-arguments",
        expected: Expected::Html("A <p></p>"),
    },
    Difference {
        id: "comment-at-the-end-of-opener-arguments",
        expected: Expected::Html("<p></p>"),
    },
    Difference {
        id: "comment-inside-closer-arguments",
        expected: Expected::Error(
            ErrorKind::Parse,
            "block closing directive does not accept arguments",
            "1",
            "main:1:48",
        ),
    },
    // Opener after word character is text in both PHP and oxblade 0.4; oxblade rejects the stray closer.
    Difference {
        id: "multiline-comment-before-the-opener",
        expected: Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:3:23",
        ),
    },
    // Closer directly after @spaceless is text in both; oxblade rejects the unclosed block.
    Difference {
        id: "comment-between-the-directives",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:1:38"),
    },
    // Matches PHP in oxblade 0.4.
    Difference {
        id: "comment-splitting-the-opener",
        expected: Expected::Html("<p></p>"),
    },
    Difference {
        id: "comment-joining-an-escape",
        expected: Expected::Html("@spaceless<p> </p>"),
    },
    Difference {
        id: "comment-splitting-the-closer",
        expected: Expected::Html("<p></p>"),
    },
    Difference {
        id: "comment-splitting-both",
        expected: Expected::Html("<p></p>"),
    },
    // Escaped opener leaves the closer unmatched; oxblade reports a parse error where PHP has buffers = -1.
    Difference {
        id: "comment-joining-an-escape-block",
        expected: Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:1:36",
        ),
    },
    // Matches PHP in oxblade 0.4.
    Difference {
        id: "directive-after-a-comment",
        expected: Expected::Html("a@spaceless<p> </p>b@endspaceless"),
    },
    // Closer after word character is text in both; oxblade rejects the unclosed block.
    Difference {
        id: "closer-after-a-comment",
        expected: Expected::Error(ErrorKind::Parse, "expected @endspaceless", "", "main:1:49"),
    },
    // Opener after word character is text in both; oxblade rejects the stray closer.
    Difference {
        id: "opener-after-a-comment",
        expected: Expected::Error(
            ErrorKind::Parse,
            "unexpected directive @endspaceless",
            "@endspaceless",
            "main:1:36",
        ),
    },
];

/// Every difference, by the row of `parity.toml` it proves. The tests below and the accounting test
/// read this one table.
const DIFFERENCE_ROWS: &[&[Difference]] = &[
    UNCLOSED,
    UNOPENED,
    ACROSS_CONTROL_FLOW,
    ACROSS_VIEWS,
    CROSSES_CAPTURE,
    EXITED_EARLY,
    CLOSER_ARGUMENTS,
    UNPARSABLE_ARGUMENTS,
    EVALUATED_ARGUMENTS,
    BINDING,
    ECHO_TEXT,
    PARENT,
    REGISTRATION_CONFLICT,
    SHARED_CLOSER,
    AFTER_COMMENT,
];

fn loader(case: &Case) -> MemoryLoader {
    let mut loader = MemoryLoader::new();
    for (name, source) in sources(case) {
        loader = loader.view(name, source);
    }
    loader
}

fn assert_differences(row: &[Difference]) {
    for difference in row {
        let id = difference.id;
        let case = case(DIFFERENCES, id);
        match &difference.expected {
            Expected::Rejected(message) => {
                // Another kind of directive owns the closer before the package registers.
                let taken = Environment::builder(loader(&case))
                    .directive("endspaceless", "taken")
                    .expect("an inline directive takes the name");
                let error = oxblade_spaceless::blade::register(taken)
                    .err()
                    .unwrap_or_else(|| panic!("case {id}: the registration was accepted"));
                assert!(error.message.contains(message), "case {id}: {error}");
            }
            Expected::SharedCloser { other_last, html } => {
                // The other block keeps its body as it is and marks it.
                let register_other = |builder: EnvironmentBuilder<MemoryLoader>| {
                    builder
                        .block_directive_fn("other", "endspaceless", |_, body, out, _| {
                            out.raw("[other]")?;
                            out.raw(body.as_str())
                        })
                        .expect("the other block registers")
                };
                let builder = Environment::builder(loader(&case));
                let builder = if *other_last {
                    register_other(
                        oxblade_spaceless::blade::register(builder).expect("the package registers first"),
                    )
                } else {
                    oxblade_spaceless::blade::register(register_other(builder))
                        .expect("a shared closer is accepted")
                };
                let env = builder.build();
                match env.render_json("main", &case.data) {
                    Ok(rendered) => assert_eq!(rendered, *html, "case {id}"),
                    Err(error) => panic!("case {id}: {error}, expected {html:?}"),
                }
            }
            Expected::Html(expected) => match render(&case) {
                Ok(html) => assert_eq!(html, *expected, "case {id}"),
                Err(error) => panic!("case {id}: {error}, expected {expected:?}"),
            },
            Expected::Error(kind, message, at, location) => match render(&case) {
                Ok(html) => panic!("case {id}: rendered {html:?}, expected an error"),
                Err(error) => {
                    assert_eq!(error.kind, *kind, "case {id}: {error}");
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
                        .any(|(_, source)| source.get(range.clone()) == Some(*at));
                    assert!(found, "case {id}: {at:?} is not at the span of: {error}");
                }
            },
        }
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
    assert_differences(UNCLOSED);
}

#[test]
fn unopened_closer_is_a_template_error() {
    assert_differences(UNOPENED);
}

#[test]
fn block_across_control_flow_is_a_template_error() {
    assert_differences(ACROSS_CONTROL_FLOW);
}

#[test]
fn block_across_views_is_a_template_error() {
    assert_differences(ACROSS_VIEWS);
}

#[test]
fn block_crossing_another_capture_is_a_template_error() {
    assert_differences(CROSSES_CAPTURE);
}

#[test]
fn break_and_continue_forward_the_partial_body() {
    assert_differences(EXITED_EARLY);
}

#[test]
fn closer_arguments_are_rejected() {
    assert_differences(CLOSER_ARGUMENTS);
}

#[test]
fn unparsable_opener_arguments_are_rejected() {
    assert_differences(UNPARSABLE_ARGUMENTS);
}

#[test]
fn opener_arguments_are_checked_and_evaluated() {
    assert_differences(EVALUATED_ARGUMENTS);
}

#[test]
fn binding_made_inside_the_block_ends_with_it() {
    assert_differences(BINDING);
}

#[test]
fn directive_text_inside_an_echo_is_text() {
    assert_differences(ECHO_TEXT);
}

#[test]
fn parent_inside_the_block_is_an_error() {
    assert_differences(PARENT);
}

#[test]
fn registration_conflict_is_rejected() {
    assert_differences(REGISTRATION_CONFLICT);
}

#[test]
fn a_shared_closer_keeps_each_blocks_own_handler() {
    assert_differences(SHARED_CLOSER);
}

#[test]
fn a_directive_after_a_comment_is_recognised() {
    assert_differences(AFTER_COMMENT);
}

/// Runs every difference's assertion from the one table, then checks that the table and the fixtures
/// name the same cases, each once.
#[test]
fn every_fixture_id_is_accounted_for_once() {
    let mut stated: Vec<&str> = Vec::new();
    for row in DIFFERENCE_ROWS {
        assert_differences(row);
        stated.extend(row.iter().map(|difference| difference.id));
    }
    let unique: std::collections::BTreeSet<_> = stated.iter().copied().collect();
    assert_eq!(stated.len(), unique.len(), "a difference is stated twice");

    let fixture_rows = read::<OutcomeGroup>(&format!("conformance/fixtures/{DIFFERENCES}.json")).cases;
    let differences = outcomes(DIFFERENCES);
    assert_eq!(
        differences.len(),
        fixture_rows.len(),
        "a case id appears twice in the differences fixture"
    );
    let fixture: std::collections::BTreeSet<String> = differences.into_keys().collect();
    assert_eq!(
        unique
            .iter()
            .map(|id| id.to_string())
            .collect::<std::collections::BTreeSet<_>>(),
        fixture,
        "the differences in the fixture and in the table are not the same cases"
    );

    let mut matched = std::collections::BTreeSet::new();
    for group in MATCHED {
        let outcomes = outcomes(group);
        assert_eq!(
            outcomes.len(),
            read::<OutcomeGroup>(&format!("conformance/fixtures/{group}.json"))
                .cases
                .len(),
            "a case id appears twice in the {group} fixture"
        );
        for id in outcomes.into_keys() {
            assert!(matched.insert(id), "a case id appears in two fixtures");
        }
    }
    assert!(
        matched.is_disjoint(&fixture),
        "a case is both compared with PHP and stated as a difference"
    );
}
