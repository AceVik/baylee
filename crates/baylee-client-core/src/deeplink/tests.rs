use super::*;

#[test]
fn tower_links_only_open_a_canonical_public_identity() {
    let id = "019b4050750070008000000000000001";
    assert!(matches!(
        read(&format!("baylee://tower/{id}"), Origins::Public),
        Some(Link::Tower(_))
    ));
    for tail in ["?play=1", "#upgrade", "/", "?token=secret"] {
        assert!(read(&format!("baylee://tower/{id}{tail}"), Origins::Public).is_none());
    }
    assert!(
        read(
            "baylee://tower/019b4050750040008000000000000001",
            Origins::Public
        )
        .is_none()
    );
}

#[test]
fn challenge_link_is_only_a_canonical_v7_identity() {
    let text = "baylee://challenge/019a774b346e70008000000000000001";
    assert!(matches!(
        read(text, Origins::Public),
        Some(Link::Challenge(_))
    ));
    for bad in [
        "baylee://challenge/019a774b346e40008000000000000001",
        "baylee://challenge/019a774b346e70008000000000000001/",
        "baylee://challenge/019A774B346E70008000000000000001",
        "baylee://challenge/019a774b-346e-7000-8000-000000000001",
        "baylee://challenge/019a774b346e70008000000000000001?play=true",
        "baylee://challenge/019a774b346e70008000000000000001#hint",
        "baylee://evil@challenge/019a774b346e70008000000000000001",
        "baylee://challenge/%3019a774b346e70008000000000000001",
    ] {
        assert_eq!(read(bad, Origins::Public), None, "{bad}");
    }
}

fn add(origin: &str) -> Link {
    Link::AddGateway(origin.into())
}

#[test]
fn the_three_links_are_read() {
    assert_eq!(read("baylee://open", Origins::Public), Some(Link::Open));
    assert_eq!(read("baylee://open/", Origins::Public), Some(Link::Open));
    assert_eq!(read("baylee://signin", Origins::Public), Some(Link::SignIn));
    // A scheme is read in any case (RFC 3986 §3.1); the rest is exact.
    assert_eq!(read("Baylee://open", Origins::Public), Some(Link::Open));
    assert_eq!(
        read(
            "baylee://gateway/add?origin=https%3A%2F%2Fgateway.example.org",
            Origins::Public
        ),
        Some(add("https://gateway.example.org"))
    );
    // The website's encodeURIComponent, a port, a trailing slash.
    assert_eq!(
        read(
            "baylee://gateway/add?origin=https%3A%2F%2Fplay.example.org%3A8443%2F",
            Origins::Public
        ),
        Some(add("https://play.example.org:8443"))
    );
    // An origin left unencoded still reads as the same origin.
    assert_eq!(
        read(
            "baylee://gateway/add?origin=https://gateway.example.org",
            Origins::Public
        ),
        Some(add("https://gateway.example.org"))
    );
}

#[test]
fn a_saved_address_is_spelled_the_way_the_typed_one_is() {
    // Upper case and the default port fall away, an IDN reads as its
    // ASCII form: what the player is asked about is what is saved.
    assert_eq!(
        gateway_origin("HTTPS://Gateway.Example.ORG:443/", Origins::Public).as_deref(),
        Some("https://gateway.example.org")
    );
    assert_eq!(
        gateway_origin("https://bücher.example", Origins::Public).as_deref(),
        Some("https://xn--bcher-kva.example")
    );
}

#[test]
fn anything_else_is_no_link() {
    for text in [
        "",
        "baylee:",
        "baylee://",
        "baylee://OPEN",
        "https://open",
        "baylee://open?x=1",
        "baylee://open/more",
        "baylee://open#top",
        "baylee://signin?username=someone",
        "baylee://user@open",
        "baylee://open:1",
        "baylee://gateway/add",
        "baylee://gateway/add/",
        "baylee://gateway/remove?origin=https%3A%2F%2Fa.example",
        "baylee://gateway/add?origin=",
        "baylee://gateway/add?url=https%3A%2F%2Fa.example",
        "baylee://gateway/add?origin=https%3A%2F%2Fa.example&name=Official",
        "baylee://gateway/add?origin=https%3A%2F%2Fa.example&origin=https%3A%2F%2Fb.example",
        "baylee://gateway/add?name=x&origin=https%3A%2F%2Fa.example",
        "baylee://gateway/add?origin=https%3A%2F%2Fa.example#x",
        "baylee://gateway/add?origin=https%3A%2F%2Fa.example\u{e9}",
        " baylee://open",
        "baylee://open\n",
        "baylee://sign\tin",
    ] {
        assert_eq!(read(text, Origins::AlsoLoopback), None, "{text}");
    }
    let long = format!(
        "baylee://gateway/add?origin=https%3A%2F%2F{}.example",
        "a".repeat(MAX_LEN)
    );
    assert_eq!(read(&long, Origins::Public), None);
}

#[test]
fn a_gateway_link_names_a_public_https_name_and_nothing_more() {
    for origin in [
        "http://gateway.example.org",
        "https://gateway.example.org/base",
        "https://gateway.example.org/?q=1",
        "https://gateway.example.org/#x",
        "https://user:pass@gateway.example.org",
        "https://user@gateway.example.org",
        "https://203.0.113.7",
        "https://[2001:db8::1]",
        "https://localhost",
        "https://printer",
        "https://gateway.example.org.",
        "ftp://gateway.example.org",
        "javascript:alert(1)",
        "file:///etc/passwd",
        "http://127.0.0.1:28766",
    ] {
        assert_eq!(gateway_origin(origin, Origins::Public), None, "{origin}");
    }
}

#[test]
fn a_dev_build_also_takes_a_numeric_loopback_gateway() {
    assert_eq!(
        gateway_origin("http://127.0.0.1:28766", Origins::AlsoLoopback).as_deref(),
        Some("http://127.0.0.1:28766")
    );
    assert_eq!(
        gateway_origin("http://[::1]:28766/", Origins::AlsoLoopback).as_deref(),
        Some("http://[::1]:28766")
    );
    for origin in ["http://localhost:28766", "http://192.168.1.5:28766"] {
        assert_eq!(
            gateway_origin(origin, Origins::AlsoLoopback),
            None,
            "{origin}"
        );
    }
}

#[test]
fn the_log_names_a_link_by_its_kind_only() {
    let link = read(
        "baylee://gateway/add?origin=https%3A%2F%2Fsecret-name.example",
        Origins::Public,
    )
    .expect("a link");
    assert!(!link.kind().contains("secret-name"));
    let link = read(&pair_text(&HANDLE, &SECRET), Origins::Public).expect("a link");
    assert_eq!(link.kind(), "a pairing link");
}

const HANDLE: [u8; 32] = [0xa5; 32];
/// Two `0xff` at a group's end write `_`, which only URL-safe base64 has.
const SECRET: [u8; 32] = [
    1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
    27, 28, 0xff, 0xff, 31, 250,
];

/// The link as the page writes it.
fn pair_text(handle: &[u8; 32], secret: &[u8; 32]) -> String {
    let (h, s) = (b64(handle), b64(secret));
    format!("baylee://pair?h={h}&s={s}")
}

fn b64(bytes: &[u8]) -> String {
    baylee_seal::b64::url::encode(bytes)
}

#[test]
fn a_pairing_link_is_read_exactly_as_the_page_writes_it() {
    let text = pair_text(&HANDLE, &SECRET);
    assert_eq!(
        text.len(),
        "baylee://pair?h=&s=".len() + 2 * PAIR_VALUE_CHARS
    );
    let Some(Link::Pair(link)) = read(&text, Origins::Public) else {
        panic!("a pairing link");
    };
    assert_eq!(link.handle(), &HANDLE);
    assert_eq!(link.secret(), &SECRET);
    assert_eq!(link, PairLink::new(HANDLE, SECRET));
    // As the other links: a root path and the scheme in any case.
    let (h, s) = (b64(&HANDLE), b64(&SECRET));
    for text in [
        format!("baylee://pair/?h={h}&s={s}"),
        format!("Baylee://pair?h={h}&s={s}"),
    ] {
        assert_eq!(
            read(&text, Origins::Public),
            Some(Link::Pair(PairLink::new(HANDLE, SECRET))),
            "{text}"
        );
    }
}

#[test]
fn a_pairing_link_takes_its_two_values_spelled_one_way_only() {
    let (h, s) = (b64(&HANDLE), b64(&SECRET));
    // The last character of a 32-byte value carries two bits past the
    // last byte, which the encoder leaves clear.
    let mut loose = s.clone();
    loose.pop();
    loose.push('B');
    let percent = format!("%{:02X}{}", s.as_bytes()[0], &s[1..]);
    let standard = s.replace('-', "+").replace('_', "/");
    for text in [
        format!("baylee://pair?s={s}&h={h}"),
        format!("baylee://pair?h={h}"),
        format!("baylee://pair?s={s}"),
        format!("baylee://pair?h={h}&s={s}&x=1"),
        format!("baylee://pair?h={h}&s={s}&s={s}"),
        format!("baylee://pair?h={h}&h={h}&s={s}"),
        format!("baylee://pair?x=1&h={h}&s={s}"),
        format!("baylee://pair?H={h}&S={s}"),
        format!("baylee://pair?h={h}&s={s}="),
        format!("baylee://pair?h={h}=&s={s}"),
        format!("baylee://pair?h={h}&s={}", &s[1..]),
        format!("baylee://pair?h={}&s={s}", &h[1..]),
        format!("baylee://pair?h={h}&s={s}A"),
        format!("baylee://pair?h={h}&s={loose}"),
        format!("baylee://pair?h={h}&s={percent}"),
        format!("baylee://pair?h={h}&s={standard}"),
        format!("baylee://pair?h=&s={s}"),
        format!("baylee://pair?h={h}&s="),
        format!("baylee://pair?h={h}&s={s}#x"),
        format!("baylee://pair/x?h={h}&s={s}"),
        format!("baylee://PAIR?h={h}&s={s}"),
        format!("baylee://user@pair?h={h}&s={s}"),
        format!("baylee://pair:1?h={h}&s={s}"),
        format!("baylee://pair?h={h}%26s={s}"),
        format!("baylee://pair?h= {h}&s={s}"),
        // A URL parser strips tabs and line breaks and trims spaces;
        // the reader takes none of them.
        format!(" baylee://pair?h={h}&s={s}"),
        format!("baylee://pair?h={h}&s={s} "),
        format!("baylee://pair?h={h}\n&s={s}"),
        format!("baylee://pair?h={}\t{}&s={s}", &h[..20], &h[20..]),
        format!("baylee://pair?h={h}&s={s}\r\n"),
        format!("baylee://open?h={h}&s={s}"),
        "baylee://pair".to_string(),
        "baylee://pair?".to_string(),
    ] {
        assert_eq!(read(&text, Origins::AlsoLoopback), None, "{text}");
    }
    assert_ne!(
        standard, s,
        "the sample has a character only URL-safe base64 writes"
    );
}

#[test]
fn a_pairing_link_never_prints_its_values() {
    let link = read(&pair_text(&HANDLE, &SECRET), Origins::Public).expect("a link");
    let printed = format!("{link:?}");
    assert_eq!(printed, "Pair(PairLink([REDACTED]))");
    for value in [b64(&HANDLE), b64(&SECRET)] {
        assert!(!printed.contains(&value));
    }
}

#[test]
fn ten_links_a_minute_are_read_and_the_rest_dropped() {
    let mut pace = Pace::default();
    let second = |s: u64| Duration::from_secs(s);
    for n in 0..10 {
        assert!(pace.admit(second(n)), "link {n}");
    }
    assert!(!pace.admit(second(10)));
    assert!(!pace.admit(second(59)));
    // The first one is a minute old: one more is read.
    assert!(pace.admit(second(60)));
    assert!(!pace.admit(second(60)));
}

/// Every byte string a link could be is answered without a panic, and
/// whatever is read as a gateway names an origin that reads again as
/// itself, and whatever is read as a pairing is the one spelling of its
/// values (a deterministic sweep standing in for a fuzzer).
#[test]
fn no_text_upsets_the_reader() {
    let (h, s) = (b64(&HANDLE), b64(&SECRET));
    let pieces = [
        "pair",
        "?h=",
        "&s=",
        h.as_str(),
        s.as_str(),
        &s[..42],
        "baylee://",
        "gateway",
        "/add",
        "?origin=",
        "https%3A%2F%2F",
        "https://",
        "a.example",
        "%2F",
        "%00",
        "%",
        "&",
        "=",
        "#",
        "@",
        ":",
        "[",
        "]",
        "..",
        "%E2%80%AE",
        "open",
        "signin",
        "\\",
        " ",
        "+",
    ];
    let mut seed = 0x9e37_79b9_u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        usize::try_from(seed).expect("a u32 fits")
    };
    for _ in 0..20_000 {
        let mut text = String::new();
        for _ in 0..next() % 7 {
            text.push_str(pieces[next() % pieces.len()]);
        }
        match read(&text, Origins::AlsoLoopback) {
            Some(Link::AddGateway(origin)) => assert_eq!(
                gateway_origin(&origin, Origins::AlsoLoopback).as_deref(),
                Some(origin.as_str()),
                "{text}"
            ),
            Some(Link::Pair(link)) => {
                let written = pair_text(link.handle(), link.secret());
                let prefix = &written["baylee://".len()..];
                if let Some(origin) = link.gateway() {
                    assert!(text.contains(prefix), "{text}");
                    assert_eq!(
                        gateway_origin(origin, Origins::AlsoLoopback).as_deref(),
                        Some(origin),
                        "{text}"
                    );
                } else {
                    assert!(text.ends_with(prefix), "{text}");
                }
            }
            _ => {}
        }
    }
}

/// A canonical invite code: 22 characters of URL-safe base64 whose last
/// one leaves the four bits past the 16th byte clear.
const INVITE: &str = "Zm9vYmFyLWJheWxlZS0xMA";

#[test]
fn an_invite_link_is_read_with_its_code_and_never_prints_it() {
    let Some(Link::Invite(link)) = read(&format!("baylee://invite/{INVITE}"), Origins::Public)
    else {
        panic!("an invite link");
    };
    assert_eq!(link.code(), INVITE);
    let printed = format!("{:?}", Link::Invite(link.clone()));
    assert!(!printed.contains(INVITE), "{printed}");
    assert_eq!(Link::Invite(link).kind(), "an invite link");
}

#[test]
fn an_invite_link_is_only_a_canonical_code() {
    for bad in [
        "baylee://invite".to_owned(),
        "baylee://invite/".to_owned(),
        format!("baylee://invite/{INVITE}/"),
        format!("baylee://invite/{INVITE}?accept=1"),
        format!("baylee://invite/{INVITE}#x"),
        format!("baylee://invite/{INVITE}A"),
        format!("baylee://invite/{}", &INVITE[1..]),
        // A non-zero bit past the 16th byte: not how Central writes a code.
        format!("baylee://invite/{}B", &INVITE[..21]),
        format!("baylee://invite/{}=", &INVITE[..21]),
        format!("baylee://invite/%5A{}", &INVITE[1..]),
        format!("baylee://Invite/{INVITE}"),
        format!("baylee://user@invite/{INVITE}"),
        format!("baylee://invite:1/{INVITE}"),
        format!("baylee://invite/{}+{}", &INVITE[..10], &INVITE[11..]),
    ] {
        assert_eq!(read(&bad, Origins::Public), None, "{bad}");
    }
}

#[test]
fn a_pairing_link_may_carry_a_target_gateway_origin() {
    let (h, s) = (b64(&HANDLE), b64(&SECRET));
    let url = format!("baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fgateway.example.org");
    let Some(Link::Pair(link)) = read(&url, Origins::Public) else {
        panic!("a pairing link with gateway");
    };
    assert_eq!(link.handle(), &HANDLE);
    assert_eq!(link.secret(), &SECRET);
    assert_eq!(link.gateway(), Some("https://gateway.example.org"));
    assert_eq!(
        link,
        PairLink::with_gateway(HANDLE, SECRET, "https://gateway.example.org".into())
    );
    // Debug redacts everything even when a gateway origin is attached.
    let printed = format!("{link:?}");
    assert_eq!(printed, "PairLink([REDACTED])");
    assert!(!printed.contains(&h));
    assert!(!printed.contains(&s));

    // Port + trailing slash normalization and loopback in dev builds.
    let port_url =
        format!("baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fplay.example.org%3A8443%2F");
    let Some(Link::Pair(port_link)) = read(&port_url, Origins::Public) else {
        panic!("a pairing link with port");
    };
    assert_eq!(port_link.gateway(), Some("https://play.example.org:8443"));

    let loop_url = format!("baylee://pair?h={h}&s={s}&origin=http%3A%2F%2F127.0.0.1%3A28766");
    assert_eq!(read(&loop_url, Origins::Public), None);
    let Some(Link::Pair(loop_link)) = read(&loop_url, Origins::AlsoLoopback) else {
        panic!("loopback allowed in dev builds");
    };
    assert_eq!(loop_link.gateway(), Some("http://127.0.0.1:28766"));

    // Invalid origins, wrong order, malformed escapes, or extra parameters are rejected.
    for bad in [
        format!("baylee://pair?h={h}&s={s}&origin="),
        format!("baylee://pair?h={h}&s={s}&origin=http%3A%2F%2Fnot-https.example"),
        format!("baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fgateway.example.org%2Fpath"),
        format!("baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fgateway.example.org&x=1"),
        format!(
            "baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fa.example&origin=https%3A%2F%2Fb.example"
        ),
        format!("baylee://pair?origin=https%3A%2F%2Fa.example&h={h}&s={s}"),
        format!("baylee://pair?h={h}&s={s}&origin=https%3A%2F%2Fbad%ZZ.example"),
    ] {
        assert_eq!(read(&bad, Origins::AlsoLoopback), None, "{bad}");
    }
}

/// What an Android intent carries is any app's: only one of our links that
/// the player follows now is handed on, and a long text is not even copied.
#[test]
fn an_intent_gives_up_only_a_link_of_ours() {
    let given = |flags: i32, text: &str| {
        let length = i32::try_from(text.len()).expect("short");
        let mut copied = false;
        let link = of_intent(flags, length, || {
            copied = true;
            Ok::<_, ()>(text.to_owned())
        });
        (link.expect("it was read"), copied)
    };
    let link = "baylee://open".to_owned();
    // `FLAG_ACTIVITY_NEW_TASK`, as the home screen and a browser send it.
    assert_eq!(given(0x1000_0000, &link), (Some(link.clone()), true));
    assert_eq!(given(0x1010_0000, &link), (None, false), "last time's");
    for other in [
        "https://baylee.app",
        "baylee",
        "bayleex://open",
        "",
        "BAYLEE:",
    ] {
        assert_eq!(given(0, other).0, None, "{other:?}");
    }
    let longest = format!("baylee:{}", "a".repeat(MAX_LEN - 7));
    assert_eq!(given(0, &longest), (Some(longest.clone()), true));
    assert_eq!(given(0, &format!("{longest}a")), (None, false));
    assert_eq!(of_intent(0, -1, || Err(())), Ok(None), "no length at all");
    assert_eq!(of_intent(0, 5, || Err("Java threw")), Err("Java threw"));
}
