/// A language supported by the client and Central.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Hash)]
pub enum Lang {
    /// English.
    #[default]
    En,
    /// German.
    De,
    /// French.
    Fr,
    /// Spanish.
    Es,
    /// Italian.
    It,
    /// Brazilian Portuguese.
    PtBr,
    /// Russian.
    Ru,
    /// Japanese.
    Ja,
    /// Korean.
    Ko,
    /// Simplified Chinese.
    ZhHans,
    /// Traditional Chinese.
    ZhHant,
}

#[cfg(test)]
mod tests {
    use super::Lang;

    #[test]
    fn supported_codes_round_trip_and_map_catalogue_languages() {
        for (index, lang) in Lang::SUPPORTED.into_iter().enumerate() {
            assert_eq!(lang as usize, index);
            assert_eq!(Lang::supported(lang.code()), lang);
            assert!(!lang.name().is_empty());
            assert_eq!(
                Lang::of(lang.code()),
                if Lang::ALL.contains(&lang) {
                    lang
                } else {
                    Lang::En
                }
            );
        }
        assert_eq!(Lang::PtBr.catalog_code(), "pt");
        assert_eq!(Lang::ZhHans.catalog_code(), "zhs");
        assert_eq!(Lang::ZhHant.catalog_code(), "zht");
    }

    #[test]
    fn regional_aliases_resolve_before_availability_is_checked() {
        for (code, lang) in [
            ("DE_at", Lang::De),
            ("pt-PT", Lang::PtBr),
            ("zh-CN", Lang::ZhHans),
            ("zh-Hans-CN", Lang::ZhHans),
            ("zh-TW", Lang::ZhHant),
            ("zh_HK", Lang::ZhHant),
            ("zh-Hant-HK", Lang::ZhHant),
            ("zhs", Lang::ZhHans),
            ("zht", Lang::ZhHant),
        ] {
            assert_eq!(Lang::supported(code), lang, "{code}");
            assert_eq!(
                Lang::of(code),
                if Lang::ALL.contains(&lang) {
                    lang
                } else {
                    Lang::En
                }
            );
        }
        assert_eq!(Lang::supported("unknown"), Lang::En);
    }
}

impl Lang {
    /// Locales whose interface text is ready to offer. Add a language here
    /// when its Fluent resources and fonts are shipped.
    pub const ALL: [Self; 2] = [Self::En, Self::De];
    /// All languages planned for the interface, in picker order.
    pub const SUPPORTED: [Self; 11] = [
        Self::En,
        Self::De,
        Self::Fr,
        Self::Es,
        Self::It,
        Self::PtBr,
        Self::Ru,
        Self::Ja,
        Self::Ko,
        Self::ZhHans,
        Self::ZhHant,
    ];

    /// Resolve a stored language or regional alias; unknown codes use English.
    #[must_use]
    pub fn of(code: &str) -> Self {
        let lang = Self::supported(code);
        if Self::ALL.contains(&lang) {
            lang
        } else {
            Self::En
        }
    }

    /// Resolve a supported tag, including locales not yet offered.
    #[must_use]
    pub fn supported(code: &str) -> Self {
        let mut parts = code.split(['-', '_']);
        let base = parts.next().unwrap_or_default();
        let region = parts.next().unwrap_or_default();
        if base.eq_ignore_ascii_case("zh") {
            if region.eq_ignore_ascii_case("hant")
                || region.eq_ignore_ascii_case("tw")
                || region.eq_ignore_ascii_case("hk")
                || region.eq_ignore_ascii_case("mo")
            {
                Self::ZhHant
            } else {
                Self::ZhHans
            }
        } else if base.eq_ignore_ascii_case("zhs") {
            Self::ZhHans
        } else if base.eq_ignore_ascii_case("zht") {
            Self::ZhHant
        } else if base.eq_ignore_ascii_case("de") {
            Self::De
        } else if base.eq_ignore_ascii_case("fr") {
            Self::Fr
        } else if base.eq_ignore_ascii_case("es") {
            Self::Es
        } else if base.eq_ignore_ascii_case("it") {
            Self::It
        } else if base.eq_ignore_ascii_case("pt") {
            Self::PtBr
        } else if base.eq_ignore_ascii_case("ru") {
            Self::Ru
        } else if base.eq_ignore_ascii_case("ja") {
            Self::Ja
        } else if base.eq_ignore_ascii_case("ko") {
            Self::Ko
        } else {
            Self::En
        }
    }

    /// The persisted interface language tag.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::De => "de",
            Self::Fr => "fr",
            Self::Es => "es",
            Self::It => "it",
            Self::PtBr => "pt-br",
            Self::Ru => "ru",
            Self::Ja => "ja",
            Self::Ko => "ko",
            Self::ZhHans => "zh-hans",
            Self::ZhHant => "zh-hant",
        }
    }

    /// The catalogue uses Scryfall's language codes.
    #[must_use]
    pub const fn catalog_code(self) -> &'static str {
        match self {
            Self::PtBr => "pt",
            Self::ZhHans => "zhs",
            Self::ZhHant => "zht",
            _ => self.code(),
        }
    }

    /// The language's own name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::En => "English",
            Self::De => "Deutsch",
            Self::Fr => "Français",
            Self::Es => "Español",
            Self::It => "Italiano",
            Self::PtBr => "Português (Brasil)",
            Self::Ru => "Русский",
            Self::Ja => "日本語",
            Self::Ko => "한국어",
            Self::ZhHans => "简体中文",
            Self::ZhHant => "繁體中文",
        }
    }

    /// Next available language in picker order.
    #[must_use]
    pub fn next(self) -> Self {
        let at = Self::ALL.iter().position(|l| *l == self).unwrap_or(0);
        Self::ALL[(at + 1) % Self::ALL.len()]
    }
}
