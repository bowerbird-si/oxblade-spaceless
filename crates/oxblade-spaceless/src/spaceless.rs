//! The replacement `@endspaceless` applies to a rendered block.

// Provenance: translated from hedronium/spaceless-blade v3.0.0 (MIT), src/SpacelessBladeProvider.php,
// the `preg_replace('/>\s+</', '><', ob_get_clean())` of its `endspaceless` directive.
// https://github.com/Hedronium/SpacelessBlade

use std::borrow::Cow;

/// Removes the whitespace between `>` and `<`.
///
/// PHP equivalent: the `@endspaceless` directive of hedronium/spaceless-blade, whose
/// `preg_replace('/>\s+</', '><', ob_get_clean())` this reproduces on a rendered string.
///
/// PHP's `preg_replace('/>\s+</', '><', $html)`: a `>` followed by one or more of tab, newline, vertical
/// tab, form feed, carriage return or space, then a `<`, found from left to right without overlap. A
/// no-break space is not whitespace here. Nothing else changes, and nothing is trimmed: the text before
/// the first tag and after the last one is kept.
///
/// The regex does not know what the markup means. Applied to a `<pre>`, a `<textarea>`, a `<script>` or
/// two inline elements, it changes what the page shows, exactly as the PHP package does.
///
/// The input is returned borrowed when nothing matches and copied once otherwise.
///
/// ```
/// use oxblade_spaceless::spaceless;
///
/// assert_eq!(spaceless("<div>\n  <b>a</b> <i>b</i>\n</div>\n"), "<div><b>a</b><i>b</i></div>\n");
/// assert_eq!(spaceless("<p>a >\n b</p>"), "<p>a >\n b</p>");
/// assert_eq!(spaceless("  <i>a</i>\u{00a0}<i>b</i>  "), "  <i>a</i>\u{00a0}<i>b</i>  ");
/// ```
pub fn spaceless(html: &str) -> Cow<'_, str> {
    let bytes = html.as_bytes();
    // The part of the input before `kept_from` is already in `out`; `i` is the position being examined.
    let (mut kept_from, mut i) = (0, 0);
    let mut out: Option<String> = None;
    while i < bytes.len() {
        if bytes[i] == b'>' {
            let mut j = i + 1;
            while j < bytes.len() && is_space(bytes[j]) {
                j += 1;
            }
            if j > i + 1 && j < bytes.len() && bytes[j] == b'<' {
                let out = out.get_or_insert_with(|| String::with_capacity(html.len()));
                out.push_str(&html[kept_from..=i]);
                kept_from = j;
            }
            // Whitespace cannot start a match, and a `>` just met is examined next, as in `> > <`.
            i = j;
        } else {
            i += 1;
        }
    }
    match out {
        None => Cow::Borrowed(html),
        Some(mut out) => {
            out.push_str(&html[kept_from..]);
            Cow::Owned(out)
        }
    }
}

/// The bytes PCRE's `\s` matches without the `u` flag: `[\x09-\x0D\x20]`.
fn is_space(byte: u8) -> bool {
    matches!(byte, b'\t' | b'\n' | 0x0B | 0x0C | b'\r' | b' ')
}

#[cfg(test)]
mod tests {
    use super::spaceless;
    use std::borrow::Cow;

    fn owned(html: &str) -> String {
        spaceless(html).into_owned()
    }

    #[test]
    fn every_whitespace_byte_of_the_set_is_removed() {
        let bytes: [u8; 6] = [0x09, 0x0A, 0x0B, 0x0C, 0x0D, 0x20];
        for byte in bytes {
            let html = format!("<a>{}<b>", byte as char);
            assert_eq!(owned(&html), "<a><b>", "byte {byte:#04x}");
        }
        assert_eq!(owned("<a> \t\r\n\u{0B}\u{0C}<b>"), "<a><b>");
        assert_eq!(owned("<a>    <b>"), "<a><b>");
    }

    #[test]
    fn no_other_byte_is_treated_as_whitespace() {
        for byte in (0u8..=255).filter(|byte| !matches!(byte, 0x09..=0x0D | 0x20)) {
            let html = String::from_utf8_lossy(&[b'<', b'a', b'>', byte, b'<', b'b', b'>']).into_owned();
            let expected = html.clone();
            assert_eq!(owned(&html), expected, "byte {byte:#04x}");
        }
        for html in [
            "<i>a</i>\u{00a0}<i>b</i>",
            "<i>a</i>\u{2028}<i>b</i>",
            "<i>a</i>\u{3000}<i>b</i>",
            "<i>a</i>\u{200b}<i>b</i>",
            "<i>a</i>&nbsp;<i>b</i>",
        ] {
            assert_eq!(owned(html), html, "{html:?}");
        }
    }

    #[test]
    fn needs_a_gt_a_whitespace_run_and_a_lt_in_that_order() {
        assert_eq!(owned("<a><b>"), "<a><b>");
        assert_eq!(owned("a < b > c"), "a < b > c");
        assert_eq!(owned("5 > 3 and 2 < 4"), "5 > 3 and 2 < 4");
        assert_eq!(owned("<p>a >\n b</p>"), "<p>a >\n b</p>");
        assert_eq!(owned("<a> <  <b>"), "<a><  <b>");
    }

    #[test]
    fn scans_from_left_to_right_and_reconsiders_the_next_byte() {
        assert_eq!(owned("<a> > <b>"), "<a> ><b>");
        assert_eq!(owned("<a> <i> > <b>"), "<a><i> ><b>");
        assert_eq!(owned("<a><b>   <c>   <d>"), "<a><b><c><d>");
    }

    #[test]
    fn trims_nothing_and_keeps_what_is_not_between_tags() {
        assert_eq!(owned("  <a>\n<b>  "), "  <a><b>  ");
        assert_eq!(
            owned("<div>\n  text\n</div>\n  trailing\n"),
            "<div>\n  text\n</div>\n  trailing\n"
        );
        assert_eq!(owned(""), "");
        assert_eq!(owned("   "), "   ");
        assert_eq!(owned("<> <"), "<><");
    }

    #[test]
    fn borrows_the_input_when_nothing_matches() {
        assert!(matches!(
            spaceless("<div> x</div>"),
            Cow::Borrowed("<div> x</div>")
        ));
        assert!(matches!(spaceless(""), Cow::Borrowed("")));
        assert!(matches!(spaceless("<a> x"), Cow::Borrowed("<a> x")));
    }

    #[test]
    fn one_pass_over_a_large_block() {
        let html = "<ul>\n".to_owned() + &"<li>x</li>\n".repeat(100_000) + "</ul>\n";
        let expected = format!("<ul>{}<li>x</li></ul>\n", "<li>x</li>".repeat(99_999));
        assert_eq!(owned(&html), expected);
        let plain = "x".repeat(1 << 20);
        assert!(matches!(spaceless(&plain), Cow::Borrowed(_)));
    }
}
