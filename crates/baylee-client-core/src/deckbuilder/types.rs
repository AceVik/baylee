//! Reuse the catalog's checked-in vocabulary when a printing lacks translated types.
pub use crate::type_names::type_line as translated;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::i18n::Lang;
    #[test]
    fn complete_type_and_subtype_lines_use_the_shared_dictionary() {
        assert_eq!(
            translated("Creature — Human Soldier Ally", Lang::De),
            "Kreatur — Mensch, Soldat, Verbündeter"
        );
        assert_eq!(
            translated("Land — Forest Island", Lang::De),
            "Land — Wald, Insel"
        );
        assert_eq!(
            translated("Legendary Creature — Human Wizard", Lang::De),
            "Legendäre Kreatur — Mensch, Zauberer"
        );
        assert_eq!(
            translated("Kreatur — Mensch, Zauberer", Lang::De),
            "Kreatur — Mensch, Zauberer"
        );
        assert_eq!(translated("Creature — Human", Lang::En), "Creature — Human");
    }
}
