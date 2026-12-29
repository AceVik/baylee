use super::Phrase;

impl Phrase {
    /// The phrase for a hand that has no keys: without the key its last part
    /// names. Only for one that ends in ` · ` and a key, in every language.
    #[must_use]
    pub fn without_its_key(self, lang: super::Lang) -> &'static str {
        let whole = self.text(lang);
        whole
            .rsplit_once('\u{b7}')
            .map_or(whole, |(said, _)| said.trim_end())
    }

    /// What to say about a username the rule refused, one sentence per
    /// fault, so the player is told the thing to fix.
    #[must_use]
    pub fn username_fault(fault: baylee_protocol::names::UsernameFault) -> Self {
        use baylee_protocol::names::UsernameFault;
        match fault {
            UsernameFault::Invisible => Self::UsernameInvisible,
            UsernameFault::Character => Self::UsernameCharacters,
            UsernameFault::Length => Self::UsernameLength,
            UsernameFault::Edge => Self::UsernameEdge,
            UsernameFault::Doubled => Self::UsernameDoubled,
        }
    }
}
