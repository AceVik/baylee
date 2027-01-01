//! What Central writes in one word, in the reader's own.
use super::{Cx, Fact, Phrase as P, Tone};
use crate::i18n::Lang;
use crate::manage::desk::form::Offer;
use crate::ranks::league_name;
use central_api::ranked::{Format, League};
use serde_json::{Value, json};

/// The formats an AI player is rated in.
pub(super) const FORMATS: [Format; 3] = [Format::Standard, Format::Highlander, Format::Commander];

/// The leagues that have places for language models.
pub(super) const UPPER: [League; 5] = [
    League::Platinum,
    League::Diamond,
    League::Master,
    League::Grandmaster,
    League::Champion,
];

/// The makers of language models, as they write themselves.
pub(super) const PROVIDERS: [(&str, &str); 5] = [
    ("anthropic", "Anthropic"),
    ("openai", "OpenAI"),
    ("google", "Google"),
    ("deepseek", "DeepSeek"),
    ("mistral", "Mistral"),
];

pub(super) const EFFORTS: [(&str, P); 3] = [
    ("low", P::DeskEffortLow),
    ("medium", P::DeskEffortMedium),
    ("high", P::DeskEffortHigh),
];

pub(super) const PATHS: [(&str, P); 2] =
    [("subscription", P::DeskPathPlan), ("key", P::DeskPathKey)];

pub(super) const SCOPES: [(&str, P); 4] = [
    ("file", P::DeskMayFile),
    ("read", P::DeskMayRead),
    ("triage", P::DeskMayTriage),
    ("purge", P::DeskMayPurge),
];

/// The five colours and what each is called.
pub(super) const COLOURS: [(&str, P); 5] = [
    ("W", P::ColorWhite),
    ("U", P::ColorBlue),
    ("B", P::ColorBlack),
    ("R", P::ColorRed),
    ("G", P::ColorGreen),
];

/// `words` as something to choose from.
pub(super) fn offers(cx: &Cx<'_>, words: &[(&str, P)]) -> Vec<Offer> {
    words
        .iter()
        .map(|(code, name)| Offer::new(cx.text(*name), *code))
        .collect()
}

pub(super) fn providers() -> Vec<Offer> {
    PROVIDERS.map(|(code, name)| Offer::new(name, code)).into()
}

pub(super) fn formats(cx: &Cx<'_>) -> Vec<Offer> {
    FORMATS
        .map(|f| Offer::new(crate::ranks::format_name(f, cx.lang), json!(f)))
        .into()
}

pub(super) fn leagues(cx: &Cx<'_>) -> Vec<Offer> {
    UPPER
        .map(|l| Offer::new(league_name(l, cx.lang), json!(l)))
        .into()
}

/// The word of a code; the code itself where there is none for it.
pub(super) fn word(cx: &Cx<'_>, code: &Value, words: &[(&str, P)]) -> String {
    let Some(code) = code.as_str().filter(|code| !code.is_empty()) else {
        return "—".into();
    };
    words
        .iter()
        .find(|(of, _)| *of == code)
        .map_or_else(|| code.to_owned(), |(_, name)| cx.text(*name))
}

/// Several of them in one line.
pub(super) fn all(cx: &Cx<'_>, codes: &Value, words: &[(&str, P)]) -> String {
    let named: Vec<String> = super::records::items(codes)
        .iter()
        .map(|code| word(cx, code, words))
        .collect();
    if named.is_empty() {
        "—".into()
    } else {
        named.join(", ")
    }
}

pub(super) fn provider(code: &Value) -> String {
    let code = code.as_str().unwrap_or("—");
    PROVIDERS
        .iter()
        .find(|(of, _)| *of == code)
        .map_or_else(|| code.to_owned(), |(_, name)| (*name).to_owned())
}

pub(super) fn league(cx: &Cx<'_>, code: &Value) -> String {
    serde_json::from_value::<League>(code.clone()).map_or_else(
        |_| code.as_str().unwrap_or("—").to_owned(),
        |league| league_name(league, cx.lang).to_owned(),
    )
}

pub(super) fn format(cx: &Cx<'_>, code: &Value) -> String {
    super::format(cx.lang, code.as_str())
}

/// A language in itself, where the client speaks it, otherwise its code.
pub(super) fn language(code: &Value) -> String {
    let Some(code) = code.as_str().filter(|code| !code.is_empty()) else {
        return "—".into();
    };
    let base = code.split('-').next().unwrap_or(code);
    Lang::ALL
        .iter()
        .find(|lang| lang.code().eq_ignore_ascii_case(code))
        .or_else(|| {
            Lang::ALL
                .iter()
                .find(|lang| lang.code().eq_ignore_ascii_case(base))
        })
        .map_or_else(|| code.to_owned(), |lang| lang.name().to_owned())
}

/// Every language the client speaks, to choose from.
pub(super) fn languages() -> Vec<Offer> {
    Lang::ALL
        .map(|lang| Offer::new(lang.name(), lang.code()))
        .into()
}

/// Where somebody heard of Baylee.
pub(super) fn source(cx: &Cx<'_>, code: &str) -> String {
    let name = match code {
        "youtube" => "YouTube",
        "twitch" => "Twitch",
        "reddit" => "Reddit",
        "discord" => "Discord",
        "tiktok" => "TikTok",
        "instagram" => "Instagram",
        "x" => "X",
        "github" => "GitHub",
        other => {
            return word(
                cx,
                &json!(other),
                &[
                    ("search", P::DeskFromSearch),
                    ("friend", P::DeskFromFriend),
                    ("forum", P::DeskFromForum),
                    ("news", P::DeskFromNews),
                    ("event", P::DeskFromEvent),
                    ("other", P::DeskFromOther),
                ],
            );
        }
    };
    name.into()
}

pub(super) fn system(code: &str) -> String {
    match code.to_ascii_lowercase().as_str() {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        "android" => "Android",
        "ios" => "iOS",
        _ => code,
    }
    .to_owned()
}

/// What signed in, or registered, an account.
pub(super) fn door(cx: &Cx<'_>, code: &Value) -> String {
    word(
        cx,
        code,
        &[
            ("native", P::ManageDoorClient),
            ("client", P::ManageDoorClient),
            ("page", P::DeskWebPlay),
            ("play", P::DeskWebPlay),
            ("browser", P::SignedInWebsite),
            ("website", P::SignedInWebsite),
            ("unknown", P::ManageNotRecorded),
        ],
    )
}

/// What kind of machine a client runs on.
pub(super) fn machine(cx: &Cx<'_>, code: &Value) -> String {
    let words = [
        ("desktop", P::DeskDesktop),
        ("phone", P::DeskPhone),
        ("tablet", P::DeskTablet),
        ("console", P::DeskConsole),
        ("other", P::DeskFromOther),
    ];
    word(cx, code, &words)
}

/// How far a check, a case or a move has come.
pub(super) fn standing(cx: &Cx<'_>, code: &Value) -> String {
    word(
        cx,
        code,
        &[
            ("waiting", P::DeskCheckWaiting),
            ("passed", P::DeskCheckPassed),
            ("refused", P::DeskCheckRefused),
            ("open", P::ManageReportNew),
            ("pending", P::ManageIsPending),
            ("approved", P::ManageIsApproved),
            ("disabled", P::ManageIsDisabled),
            ("kept", P::KeepIt),
            ("removed", P::ManageRemove),
            ("unstarted", P::ManageAccountPending),
            ("reserved", P::ManageIsPending),
            ("enrolled", P::ManageAccountEnrolled),
            ("restored", P::ManageAccountUsed),
        ],
    )
}

pub(super) fn picture_reason(cx: &Cx<'_>, code: &Value) -> String {
    word(cx, code, &PICTURE_REASONS)
}

pub(super) const PICTURE_REASONS: [(&str, P); 7] = [
    ("sexual", P::PictureSexual),
    ("violence", P::PictureViolence),
    ("hate", P::PictureHate),
    ("harassment", P::PictureHarassment),
    ("impersonation", P::PictureImpersonation),
    ("private", P::PicturePrivate),
    ("other", P::PictureOther),
];

/// On in the good tone, off in the quiet one.
pub(super) fn on(cx: &Cx<'_>, name: String, on: bool) -> Fact {
    let (word, tone) = if on {
        (P::ManageIsOn, Tone::Good)
    } else {
        (P::ManageIsOff, Tone::Quiet)
    };
    Fact::new(name, cx.text(word)).meant(tone)
}
