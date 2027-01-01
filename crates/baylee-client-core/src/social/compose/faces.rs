//! Unicode signs, drawn through the bundled Noto Emoji face. The order here
//! pairs each sign with its name in the language files. Messages use the
//! character itself, so a later rearrangement cannot change a reaction.
use super::{COMPOSE_LIMIT, ChatPhrase as P, Composer, Kind, Suggest, SuggestItem, picker::Choice};
use crate::{Lang, social::Reaction};

const SIGNS: &str = "😀🙂😆😂😉😍😎🥳😊😇😮🤔🙁😭😡😱😴😅😜😘👍👎👋👏🙏👌✌✊💪👉❤🧡💛💚💙💜🖤🤍💔💖🐱🐶🦊🐻🐸🦉🐉🦄🐭🐢🎲🃏🏆🎯🔥⭐✨⚡🚀🎁";
const HANDS: &str = "👍👎👋👏🙏👌✌✊💪👉";
const TONES: &str = "🏻🏼🏽🏾🏿";
const RECENT: usize = 16;

/// A device preference. Only indices into the fixed tone palette are valid.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Favorites {
    recent: Vec<char>,
    tone: u8,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Faces {
    lang: Lang,
    prefs: Favorites,
    literal: bool,
    pub(super) undo: Option<(String, usize, usize, &'static str)>,
}

pub(in crate::social) fn valid(sign: char, tone: u8) -> bool {
    SIGNS.contains(sign) && (tone == 0 || (HANDS.contains(sign) && tone <= 5))
}

pub(in crate::social) fn show(sign: char, tone: u8) -> String {
    let mut text = sign.to_string();
    if let Some(t) = tone
        .checked_sub(1)
        .and_then(|i| TONES.chars().nth(usize::from(i)))
        && HANDS.contains(sign)
    {
        text.push(t);
    } else if matches!(sign, '❤' | '✌') {
        text.push('\u{fe0f}');
    }
    text
}

/// Only a short message consisting entirely of signs gets a display size.
pub fn large(text: &str) -> bool {
    let mut n = 0;
    let mut chars = text.trim().chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            continue;
        }
        if n == 3 || !SIGNS.contains(c) {
            return false;
        }
        n += 1;
        chars.next_if_eq(&'\u{fe0f}');
        if HANDS.contains(c) {
            chars.next_if(|t| TONES.contains(*t));
        }
    }
    n > 0
}

fn short(word: &str) -> Option<(&'static str, char)> {
    const SHORT: &[(&str, char)] = &[
        (":)", '🙂'),
        (":-)", '🙂'),
        (";)", '😉'),
        (";-)", '😉'),
        (":D", '😀'),
        (":-D", '😀'),
        (":d", '😀'),
        (":(", '🙁'),
        (":-(", '🙁'),
        (":P", '😜'),
        (":p", '😜'),
        (":o", '😮'),
        (":O", '😮'),
        (":'(", '😭'),
        (":*", '😘'),
        ("8)", '😎'),
        ("<3", '❤'),
        ("</3", '💔'),
    ];
    SHORT.iter().copied().find(|(w, _)| *w == word)
}

impl Faces {
    fn mark(&self, sign: char) -> Reaction {
        Reaction::Face {
            sign,
            tone: if HANDS.contains(sign) {
                self.prefs.tone
            } else {
                0
            },
        }
    }

    fn remember(&mut self, sign: char) {
        self.prefs.recent.retain(|c| *c != sign);
        self.prefs.recent.insert(0, sign);
        self.prefs.recent.truncate(RECENT);
    }

    pub(super) fn choices(&self, s: &mut Suggest) -> Vec<SuggestItem> {
        let lang = self.lang;
        let local = P::FaceNames.text(lang);
        let english = P::FaceNames.text(Lang::En);
        let groups = P::FaceGroups.text(lang);
        let en_groups = P::FaceGroups.text(Lang::En);
        let query = crate::prose::sort_key(s.query.text().trim().trim_end_matches(':'));
        let mut order = Vec::new();
        s.choices.clear();
        let names = local.split('|').zip(english.split('|'));
        for (i, (sign, (name, en))) in SIGNS.chars().zip(names).enumerate() {
            let group = groups.split('|').nth(i / 10).unwrap_or_default();
            let extra = en_groups.split('|').nth(i / 10).unwrap_or_default();
            let recent = self.prefs.recent.iter().position(|c| *c == sign);
            let section = if recent.is_some() && query.is_empty() {
                P::FaceRecent.text(lang)
            } else {
                group
            };
            let glyph = self.mark(sign).text();
            s.choices.push(Choice {
                label: format!("{glyph}  {name}"),
                section: section.to_owned(),
                ..Choice::default()
            });
            let words = crate::prose::sort_key(&format!("{name} {en} {group} {extra} {glyph}"));
            if query.split_whitespace().all(|word| words.contains(word)) {
                let local = crate::prose::sort_key(name);
                let rank = if query == local || query == en {
                    0
                } else if local.starts_with(&query) || en.starts_with(&query) {
                    1
                } else {
                    2
                };
                order.push((rank, recent.unwrap_or(RECENT), i, 0));
            }
        }
        if query.is_empty() && !s.inline {
            // The tone closes the line of hands it changes.
            let hand = SIGNS.chars().position(|c| c == '👉').unwrap_or_default();
            order.push((1, RECENT, hand, 1));
            s.choices.push(Choice {
                label: format!("{}  {}", self.mark('👋').text(), P::FaceTone.text(lang)),
                section: groups
                    .split('|')
                    .nth(hand / 10)
                    .unwrap_or_default()
                    .to_owned(),
                ..Choice::default()
            });
        }
        order.sort_unstable();
        let tone = SIGNS.chars().count();
        order
            .into_iter()
            .map(|(.., i, last)| SuggestItem::Choice(if last == 1 { tone } else { i }))
            .collect()
    }
}

impl Composer {
    /// Keep a reaction tied to a visible message until the picker closes.
    pub fn react_to(&mut self, key: crate::social::LineKey) {
        if let Some(s) = self.suggest.as_mut().filter(|s| s.kind == Kind::Face) {
            s.reacting = Some(key);
        }
    }

    /// Account-local picker state, suitable for device storage.
    pub fn favorites(&self) -> &Favorites {
        &self.faces.prefs
    }

    /// Apply a saved, bounded list when the local account changes.
    pub fn load_faces(&mut self, mut prefs: Favorites) {
        prefs.tone = prefs.tone.min(5);
        prefs.recent.retain(|c| SIGNS.contains(*c));
        prefs.recent.truncate(RECENT);
        self.faces.prefs = prefs;
    }

    /// The interface language and whether to substitute at a word boundary.
    pub fn face_settings(&mut self, lang: Lang, automatic: bool) {
        self.faces.lang = lang;
        self.faces.literal = !automatic;
        if self.suggest.as_ref().is_some_and(|s| s.kind == Kind::Face) {
            self.refresh();
        }
    }

    /// A reaction shares the picker's palette and recent list.
    pub fn reaction(&mut self, index: usize) -> Option<Reaction> {
        let sign = SIGNS.chars().nth(index)?;
        self.faces.remember(sign);
        Some(self.faces.mark(sign))
    }

    pub(super) fn insert_face(&mut self, index: usize) -> bool {
        let Some(s) = self.suggest.as_ref().filter(|s| s.kind == Kind::Face) else {
            return false;
        };
        let Some(sign) = SIGNS.chars().nth(index) else {
            if index != SIGNS.chars().count() {
                return false;
            }
            self.faces.prefs.tone = (self.faces.prefs.tone + 1) % 6;
            self.refresh();
            return true;
        };
        let at = s.at.clone();
        let glyph = self.faces.mark(sign).text();
        let mut text = self.text().to_owned();
        if text.get(at.clone()).is_none() {
            return false;
        }
        let caret = at.start + glyph.len();
        text.replace_range(at, &glyph);
        if text.chars().count() > COMPOSE_LIMIT {
            return false;
        }
        self.buffer.set(&text, caret, None);
        self.faces.remember(sign);
        self.dismiss();
        self.after_edit();
        true
    }

    pub(super) fn substitute(&mut self, end: bool) {
        self.faces.undo = None;
        if self.faces.literal || self.buffer.selection().is_some() || self.suggest.is_some() {
            return;
        }
        let caret = self.buffer.cursor();
        let Some(before) = self.text().get(..caret) else {
            return;
        };
        let left = before.trim_end();
        if !end && left.len() == before.len() {
            return;
        }
        let Some(word) = left.split_whitespace().next_back() else {
            return;
        };
        let Some((original, sign)) = short(word) else {
            return;
        };
        let start = left.len() - word.len();
        let glyph = show(sign, 0);
        let mut text = self.text().to_owned();
        text.replace_range(start..left.len(), &glyph);
        if text.chars().count() > COMPOSE_LIMIT {
            return;
        }
        let cursor = caret - word.len() + glyph.len();
        self.buffer.set(&text, cursor, None);
        self.faces.undo = Some((text, start, cursor, original));
    }

    pub(super) fn undo_face(&mut self) -> bool {
        let Some((mut text, start, cursor, original)) = self.faces.undo.take() else {
            return false;
        };
        if self.text() != text
            || self.buffer.cursor() != cursor
            || self.buffer.selection().is_some()
        {
            return false;
        }
        text.replace_range(start..cursor, original);
        self.buffer.set(&text, start + original.len(), None);
        self.after_edit();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn each_language_names_the_catalogue() {
        for lang in Lang::ALL {
            assert_eq!(P::FaceGroups.text(lang).split('|').count(), 6);
            assert_eq!(
                P::FaceNames.text(lang).split('|').count(),
                SIGNS.chars().count(),
                "{lang:?}"
            );
        }
    }
    #[test]
    fn two_letters_in_either_language_and_one_tone_for_the_hands() {
        let mut c = Composer::new();
        c.face_settings(Lang::De, true);
        c.typed(":s");
        assert!(c.suggestions().is_none());
        c.typed("mile");
        assert!(c.choose(0));
        assert_eq!(c.text(), "🙂");
        c.typed(" :winke");
        assert!(c.choose(0));
        assert_eq!(c.text(), "🙂 👋");
        c.browse(Kind::Face, Vec::new());
        let tone = SuggestItem::Choice(SIGNS.chars().count());
        let at = c
            .suggestions()
            .unwrap()
            .items
            .iter()
            .position(|i| *i == tone);
        assert!(c.choose(at.unwrap()));
        assert_eq!(c.reaction(20).unwrap().text(), "👍🏻");
        assert_eq!(c.reaction(22).unwrap().text(), "👋🏻");
        assert!(large("👍🏻 🙂 👋🏻"));
        assert!(!large("🙂🙂🙂🙂"));
        assert!(!large("🙂 hi"));
    }
    #[test]
    fn the_arrows_keep_their_column_across_the_headings() {
        use crate::social::ComposerKey as K;
        let mut c = Composer::new();
        c.face_settings(Lang::En, true);
        c.browse(Kind::Face, Vec::new());
        let s = c.suggestions().unwrap();
        let names: Vec<_> = P::FaceGroups.text(Lang::En).split('|').collect();
        assert_eq!(
            s.sections,
            [(0, 10), (1, 10), (2, 11), (3, 10), (4, 10), (5, 10)]
                .map(|(i, n)| (names[i].to_owned(), n))
        );
        // Ten signs make a line of eight and a line of two.
        for (key, to) in [
            (K::Right, 1),
            (K::Right, 2),
            (K::Down, 9),
            (K::Down, 11),
            (K::Up, 9),
            (K::Left, 8),
            (K::Up, 0),
            (K::Up, 59),
            (K::Down, 0),
            (K::PageDown, 18),
            (K::PageUp, 0),
        ] {
            c.picker_key(&key);
            assert_eq!(c.suggestions().unwrap().highlight, to, "{key:?}");
        }
        // A search has no headings, and one typed in the draft keeps rows.
        c.typed("heart");
        assert_eq!(c.suggestions().unwrap().sections.len(), 1);
        let mut c = Composer::new();
        c.typed(":smi");
        assert_eq!(c.suggestions().unwrap().columns(), 1);
    }
    #[test]
    fn shortcuts_need_a_word_boundary_and_can_be_undone() {
        let mut c = Composer::new();
        c.typed("a:) :)");
        assert_eq!(c.text(), "a:) :)");
        c.typed(" ");
        assert_eq!(c.text(), "a:) 🙂 ");
        assert!(c.undo_face());
        assert_eq!(c.text(), "a:) :)");
        c.face_settings(Lang::En, false);
        c.typed(" <3 ");
        assert_eq!(c.text(), "a:) :) <3 ");
    }
}
