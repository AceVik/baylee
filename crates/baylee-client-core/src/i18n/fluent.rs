//! Parse each language on demand and cache only templates actually shown.
//!
//! A message a language lacks reads in English (and the parity test refuses
//! the build that would ship it). Placeables are not wrapped in Unicode
//! isolation marks: the client draws left-to-right languages only, and the
//! marks would reach every label as two invisible characters.

use std::sync::OnceLock;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentResource, FluentValue};

use super::Lang;

/// One table of phrases: its files, ids and argument names, loaded on first
/// use.
pub(crate) struct Table {
    /// The file stem (`interface`, `replay`, `chat`), for messages.
    name: &'static str,
    /// Each language's code and Fluent source.
    sources: &'static [(&'static str, &'static str)],
    /// The message ids, by variant.
    ids: &'static [&'static str],
    /// Each message's argument names, in the order they are passed.
    args: &'static [&'static [&'static str]],
    loaded: [OnceLock<Loaded>; Lang::SUPPORTED.len()],
}

struct Loaded {
    bundle: Option<FluentBundle<FluentResource>>,
    texts: Box<[OnceLock<String>]>,
}

impl Table {
    pub(crate) const fn new(
        name: &'static str,
        sources: &'static [(&'static str, &'static str)],
        ids: &'static [&'static str],
        args: &'static [&'static [&'static str]],
    ) -> Self {
        Self {
            name,
            sources,
            ids,
            args,
            loaded: [const { OnceLock::new() }; Lang::SUPPORTED.len()],
        }
    }

    /// Each language's code and Fluent source.
    #[cfg(test)]
    pub(crate) const fn sources(&self) -> &'static [(&'static str, &'static str)] {
        self.sources
    }

    /// What this table says in `lang`, piece by piece, without the ids and
    /// the arguments. It reads the source and renders no phrase.
    pub(crate) fn said(&self, lang: Lang) -> impl Iterator<Item = &'static str> + Clone {
        let source = self.sources.iter().find(|(code, _)| *code == lang.code());
        let lines = source.map_or("", |(_, source)| *source).lines();
        lines
            .filter(|line| !line.starts_with('#'))
            .flat_map(|line| {
                let text = if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    line.split_once('=').map_or("", |(_, text)| text)
                } else {
                    line
                };
                text.split(['{', '}']).step_by(2)
            })
    }

    /// Each message's argument names, by variant.
    #[cfg(test)]
    pub(crate) const fn args(&self) -> &'static [&'static [&'static str]] {
        self.args
    }

    /// The message ids, by variant.
    #[cfg(test)]
    pub(crate) const fn ids(&self) -> &'static [&'static str] {
        self.ids
    }

    fn loaded(&self, lang: Lang) -> &Loaded {
        self.loaded[lang_index(lang)].get_or_init(|| Loaded {
            bundle: self
                .sources
                .iter()
                .find(|(code, _)| *code == lang.code())
                .map(|(_, source)| bundle(lang, source)),
            texts: (0..self.ids.len()).map(|_| OnceLock::new()).collect(),
        })
    }

    /// Phrase `index` in `lang`, its arguments as `{0}`, `{1}`, ….
    pub(crate) fn text(&self, index: usize, lang: Lang) -> &str {
        self.loaded(lang).texts[index].get_or_init(|| self.render(index, lang, &[], None))
    }

    /// Phrase `index` in `lang` with `args` in their order; a missing one is
    /// left as `{N}`, so a forgotten argument is seen rather than swallowed.
    pub(crate) fn fill(&self, index: usize, lang: Lang, args: &[&str]) -> String {
        self.render(index, lang, args, None)
    }

    /// As [`Self::fill`], with the argument named `count` set to `count`
    /// as a number, which is what picks a plural form.
    pub(crate) fn count(&self, index: usize, lang: Lang, count: usize, args: &[&str]) -> String {
        self.render(index, lang, args, Some(count))
    }

    /// As [`Self::text`], with `$count` set to `count`: the form a counted
    /// phrase takes for that number, its other arguments as `{0}`, `{1}`, …
    pub(crate) fn count_text(&self, index: usize, lang: Lang, count: usize) -> String {
        self.render(index, lang, &[], Some(count))
    }

    fn render(&self, index: usize, lang: Lang, args: &[&str], count: Option<usize>) -> String {
        let id = self.ids[index];
        let names = self.args[index];
        let mut fluent = FluentArgs::new();
        for (i, name) in names.iter().enumerate() {
            let value = match (count, *name) {
                (Some(n), "count") => FluentValue::from(n),
                _ => args
                    .get(i)
                    .map_or_else(|| FluentValue::from(format!("{{{i}}}")), |a| value(a)),
            };
            fluent.set(*name, value);
        }
        let found = [lang, Lang::En].into_iter().find_map(|at| {
            let bundle = self.loaded(at).bundle.as_ref()?;
            let pattern = bundle.get_message(id)?.value()?;
            Some((bundle, pattern))
        });
        let Some((bundle, pattern)) = found else {
            return format!("{}::{id}", self.name);
        };
        let mut errors = Vec::new();
        bundle
            .format_pattern(pattern, Some(&fluent), &mut errors)
            .into_owned()
    }
}

/// An argument as Fluent should see it: a whole number written the way
/// Rust writes one (`3`, `-2`, never `03` or `+3`) is a number, so a
/// selector on it picks its plural form however the caller passed it, and
/// it formats back to the same digits; anything else is text.
fn value(arg: &str) -> FluentValue<'static> {
    let digits = arg.strip_prefix('-').unwrap_or(arg);
    let canonical = !digits.is_empty()
        && digits.len() <= 15
        && digits.bytes().all(|b| b.is_ascii_digit())
        && (digits == "0" || !digits.starts_with('0'))
        && arg != "-0";
    match arg.parse::<i64>() {
        Ok(n) if canonical => FluentValue::from(n),
        _ => FluentValue::from(arg.to_owned()),
    }
}

const fn lang_index(lang: Lang) -> usize {
    // A supported language may not yet be selectable. Never initialise
    // English's OnceLock with a missing bundle for that other language.
    lang as usize
}

#[test]
fn templates_are_lazy_and_fallback_cannot_overwrite_the_selected_language() {
    let table = Table::new(
        "example",
        &[
            ("de", "First = Hallo { $name }\n"),
            ("en", "First = Hello { $name }\nSecond = Ready\n"),
        ],
        &["First", "Second"],
        &[&["name"], &[]],
    );
    assert_eq!(table.text(0, Lang::De), "Hallo {0}");
    assert!(table.loaded[lang_index(Lang::En)].get().is_none());
    assert!(table.loaded(Lang::De).texts[1].get().is_none());
    assert_eq!(table.text(1, Lang::Ja), "Ready");
    assert_eq!(table.text(1, Lang::De), "Ready");
    assert_eq!(table.fill(0, Lang::De, &["X"]), "Hallo X");
    assert_eq!(table.text(0, Lang::En), "Hello {0}");
    assert_eq!(table.text(0, Lang::De), "Hallo {0}");
}

/// A language's bundle of one table.
fn bundle(lang: Lang, source: &'static str) -> FluentBundle<FluentResource> {
    let id: unic_langid::LanguageIdentifier = lang.code().parse().unwrap_or_default();
    let mut bundle = FluentBundle::new_concurrent(vec![id]);
    bundle.set_use_isolating(false);
    // A file that does not parse is refused by the parity test; at runtime
    // its messages fall back to English rather than taking the client down.
    let resource =
        FluentResource::try_new(source.to_owned()).unwrap_or_else(|(partial, _)| partial);
    // A repeated id keeps its first message; the parity test refuses it.
    let _ = bundle.add_resource(resource);
    bundle
}
