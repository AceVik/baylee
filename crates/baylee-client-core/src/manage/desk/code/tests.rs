use super::{Book, Language, Token, highlight};

fn check(text: &str) {
    for lang in [
        Language::Plain,
        Language::Json,
        Language::Toml,
        Language::Log,
        Language::Rust,
        Language::Sql,
        Language::Diff,
    ] {
        let source = highlight(lang, text);
        let mut start = 0;
        let mut joined = String::new();
        for span in source.spans {
            assert!(span.end > start);
            joined.push_str(&text[start..span.end]);
            start = span.end;
        }
        assert_eq!(text, joined);
    }
}

#[test]
fn every_partition_joins_back_to_the_input() {
    check("");
    check(&"a=\"\"".repeat(1_000));
    check("/* /*\n*/ */\r\n{\"λ\":\"\\\"\"}\n+++\n@@\n\u{202e}");
    let alphabet: Vec<_> = " \n\r\t\u{0}a=5.'\\\"/*-+#,:[]{}🐈ä月\u{2067}"
        .chars()
        .collect();
    let mut state = 27_usize;
    for len in 0..512 {
        let text: String = (0..len)
            .map(|_| {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                alphabet[(state >> 8) % alphabet.len()]
            })
            .collect();
        check(&text);
    }
}

#[test]
fn the_syntax_selects_the_ink() {
    for (name, s, token) in [
        ("rs", "fn run()", Token::Keyword),
        ("json", "\"foo\" : false", Token::Key),
        ("toml", "# x", Token::Comment),
        ("SQL", "seLect *", Token::Keyword),
        ("diff", "-old", Token::Alert),
        ("unknown", "+new", Token::Plain),
    ] {
        assert_eq!(highlight(Language::named(name), s).spans[0].token, token);
    }
    let log = highlight(Language::Log, "01:02 WARN gateway: pause count=13");
    assert_eq!(
        log.spans.iter().map(|s| s.token).collect::<Vec<_>>(),
        [
            Token::Number,
            Token::Plain,
            Token::Alert,
            Token::Plain,
            Token::Comment,
            Token::Plain,
            Token::Plain,
            Token::Plain,
            Token::Key,
            Token::Number
        ]
    );
}

fn book(text: &str) -> Book {
    Book::new(Language::Json, text, true, 6.0, |_| 1.0)
}

#[test]
fn limits_do_not_scan_or_split_the_tail() {
    for (s, end) in [
        ("猫".repeat(4_001), 12_000),
        ("\n".repeat(20_001), 20_000),
        (
            ("🙂".repeat(999) + "\n").repeat(300),
            (1 << 20) - ((1 << 20) % 3997) % 4,
        ),
    ] {
        check(&s);
        let b = book(&s);
        assert!(b.cut());
        assert_eq!(b.text().len(), end);
    }
}

#[test]
fn folded_strings_and_nested_hits() {
    let mut b = book("{\n [\n \"}好\",\n \"好\"\n ]\n}");
    b.fold(1);
    b.fold(0);
    assert_eq!(b.height(), 1);
    b.fold(0);
    assert_eq!(b.height(), 3);
    b.fold(0);
    assert_eq!(b.search("好"), Some(2));
    assert_eq!(b.height(), 6);
    assert_eq!(b.step(true), Some(3));
    assert_eq!(b.count(), (2, 2));
    assert_eq!(b.step(false), Some(2));
    assert!(
        b.pieces(b.row(2).unwrap())
            .iter()
            .any(|p| p.hit == Some(true) && p.text == "好")
    );
    assert_eq!(b.search(""), None);
    assert_eq!(b.step(true), None);
}

#[test]
fn windows_wrap_and_keep_source_lines() {
    let mut b = book(&"12345猫abcdef\r\n".repeat(20_000));
    assert_eq!(b.height(), 40_000);
    assert_eq!(b.visible(300_003.0, 10.0, 100.0), 30_000..30_011);
    assert_eq!(b.wrap(30_001), 15_000);
    assert!(!b.continues(b.row(15_000).unwrap()));
    b.pan(false);
    assert!(b.continues(b.row(15_000).unwrap()));
    assert_eq!(b.visible(199_940.0, 10.0, 100.0), 19_994..20_000);
    assert_eq!(b.line(19_999), Some("12345猫abcdef"));
    assert_eq!(b.search("猫a"), Some(0));
    assert_eq!(b.step(true), Some(19_999));
    assert_eq!(b.wrap(19_999), 39_998);
    for row in [39_998, 39_999] {
        assert!(
            b.pieces(b.row(row).unwrap())
                .iter()
                .any(|p| p.hit == Some(true))
        );
    }
}
