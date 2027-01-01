use super::{DEPTH, Language, PARTS, Part, read};

fn inline(text: &str) -> Vec<super::Run> {
    let doc = read(text);
    let Part::Words { runs, .. } = doc.parts.into_iter().next().unwrap() else {
        panic!("words")
    };
    runs
}

#[test]
fn paragraphs_and_decorations_end_at_their_block() {
    let words = inline("A **bold *and italic* word**, ~~gone~~ and `**raw**`\nnext.");
    assert!(
        words
            .iter()
            .any(|r| r.style.bold() && r.style.italic() && r.text == "and italic")
    );
    assert!(words.iter().any(|r| r.style.struck() && r.text == "gone"));
    assert!(words.iter().any(|r| r.style.code() && r.text == "**raw**"));
    assert!(words.last().unwrap().text.ends_with(" next."));
    let doc = read("**never closed\n\nsafe");
    let Part::Words { runs, .. } = &doc.parts[1] else {
        panic!()
    };
    assert_eq!(runs[0].style, super::Style::default());
}

#[test]
fn lists_tables_quotes_rules_and_fenced_code() {
    let doc = read(
        "# Title\n\n> note\n1. first\n  - [x] second\n\n---\n\nA | B\n:-- | --:\na | b\n\n```json\n{\"a\":2}\n```",
    );
    assert!(!doc.cut);
    let p = &doc.parts;
    assert!(matches!(p[0], Part::Words { level: 1, .. }));
    assert!(matches!(p[1], Part::Words { quote: 1, .. }));
    assert!(matches!(&p[2], Part::Words { marker, .. } if marker == "1."));
    assert!(matches!(&p[3], Part::Words { marker, indent: 1, .. } if marker == "[✓]"));
    assert!(matches!(p[4], Part::Rule));
    assert!(matches!(&p[5], Part::Table(t) if t.len() == 2 && t[1][1][0].text == "b"));
    assert!(matches!(&p[6], Part::Code(Language::Json, s) if s == "{\"a\":2}\n"));
}

#[test]
fn a_link_always_carries_the_destination_and_a_picture_only_its_link() {
    for s in [
        "[example.org](https://other.example/a(b))",
        "![example.org](https://other.example/a(b))",
    ] {
        let v = inline(s);
        let link = v[0].link.as_ref().unwrap();
        assert_eq!(link.host(), "other.example");
        assert_eq!(link.url(), "https://other.example/a(b)");
        assert_eq!(v[0].text, "example.org");
    }
    for target in [
        "//host",
        "file:///tmp/x",
        "javascript:alert(1)",
        "https://",
        "https://user@other.example",
        "http://host\\x",
        "https://host/\u{202e}",
    ] {
        let s = format!("[read]({target})");
        assert!(inline(&s).iter().all(|run| run.link.is_none()), "{s}");
    }
    let html = "<img src=\"https://other.example/a\">";
    assert_eq!(inline(html)[0].text, html);
    let bare = inline("See (https://example.org/a(b)).");
    assert_eq!(
        bare[1].link.as_ref().unwrap().url(),
        "https://example.org/a(b)"
    );
    assert_eq!(bare[2].text, ").");
    assert!(
        inline("`https://example.org`")
            .iter()
            .all(|r| r.link.is_none())
    );
    assert_eq!(
        inline("<http://example.org>")[0]
            .link
            .as_ref()
            .unwrap()
            .host(),
        "example.org"
    );
}

#[test]
fn hostile_text_is_bounded_and_cannot_reach_the_next_document() {
    for unit in [
        "**x** ",
        ">",
        "[",
        "](",
        "\u{202e}a\u{0}\u{2069}",
        "|",
        "\n- x\n",
        "`",
    ] {
        let doc = read(&unit.repeat(80_000));
        assert!(doc.cut);
        assert!(doc.parts.len() <= PARTS);
        for part in &doc.parts {
            if let Part::Words { quote, runs, .. } = part {
                assert!(*quote <= DEPTH && runs.len() <= 2048);
                assert!(
                    runs.iter()
                        .all(|r| !r.text.contains(['\u{202e}', '\u{0}', '\u{2069}']))
                );
            }
        }
        assert_eq!(inline("safe")[0].style, super::Style::default());
    }
}

#[test]
fn arbitrary_delimiters_and_unicode_end_cleanly() {
    let alphabet: Vec<_> = " []\n()!!_~*`|:<>#-+1.\\'好😌\u{0}\r\u{2066}"
        .chars()
        .collect();
    let mut n = 31_usize;
    for len in 1..1024 {
        let s: String = (0..len)
            .map(|_| {
                n = n.wrapping_mul(22_695_477).wrapping_add(1);
                alphabet[(n >> 9) % alphabet.len()]
            })
            .collect();
        assert!(read(&s).parts.len() <= PARTS);
    }
}
