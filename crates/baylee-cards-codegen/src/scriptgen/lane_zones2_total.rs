//! "… with total mana value 4 or less", "… with total power 4 or less": a
//! choice of cards that a sum bounds, whatever zone it is made in.
use super::{Chain, Params, Tx};

/// The effects that ask one question, and that question is the choice.
const ONE_CHOICE: &[&str] = &[
    "Effect::ChooseCard {",
    "Effect::ChooseCardEx {",
    "Effect::SearchLibraryFor {",
    "Effect::SearchLibraryUpTo {",
];

/// Players choose what they keep and the rest is sacrificed.
const ALL_BUT_THE_CHOSEN: &str = "Creature.!ChosenCard";

impl Tx<'_> {
    /// Whether a line bounds what the cards chosen add up to.
    pub(super) fn zones2_has_a_total(p: &Params) -> bool {
        p.has("WithTotalCMC") != p.has("WithTotalPower")
    }

    /// The bound itself, `ChosenTotal` and amount.
    pub(super) fn zones2_total(&mut self, p: &mut Params) -> Option<String> {
        let (total, words, raw) = match p.take("WithTotalCMC") {
            Some(raw) => ("ManaValue", "with total mana value ", raw),
            None => ("Power", "with total power ", p.take("WithTotalPower")?),
        };
        if !self.zones2_prints(&[words]) {
            return None;
        }
        let amount = self.amount_or_count_ext(&raw)?;
        Some(format!("(ChosenTotal::{total}, {amount})"))
    }

    /// Reads the line without its bound, which has to leave one choice, and
    /// bounds that.
    pub(super) fn zones2_within_total(
        &mut self,
        api: &str,
        p: &mut Params,
        chain: &Chain,
    ) -> Option<Vec<String>> {
        if !self.zones2_prints(&["any number of ", "up to "]) {
            return None;
        }
        let most = self.zones2_total(p)?;
        let mut alone = chain.clone();
        alone.effects.clear();
        self.chain(&p.to_node_spec(api), &mut alone)?;
        let [choice] = alone.effects.as_slice() else {
            return None;
        };
        if alone.target != chain.target
            || !ONE_CHOICE.iter().any(|effect| choice.starts_with(effect))
        {
            return None;
        }
        p.entries.clear();
        Some(vec![format!(
            "Effect::ChooseWith {{ by: PlayerRel::You, count: None, most: Some({most}), \
             effect: &{choice} }}"
        )])
    }

    /// "Each player chooses any number of creatures they control with total
    /// power 4 or less, then sacrifices all other creatures they control":
    /// everybody chooses before anything is sacrificed (CR 101.4).
    pub(super) fn zones2_keep_within_total(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
    ) -> Option<Vec<String>> {
        let most = self.zones2_total(p)?;
        if p.take("Defined")? != "Player"
            || p.take("Reveal")? != "True"
            || !p.exhausted()
            || !self.zones2_prints(&[
                "each player chooses any number of creatures they control with total ",
            ])
            || !self.zones2_prints(&["then sacrifices all other creatures they control"])
        {
            return None;
        }
        let (api, mut rest) = self.named_step(sub.take().as_deref())?;
        if api != "SacrificeAll" || rest.take("ValidCards")? != ALL_BUT_THE_CHOSEN {
            return None;
        }
        *sub = rest.take("SubAbility");
        if !rest.exhausted() {
            return None;
        }
        let theirs = self.body.filter_static(
            "KEPT",
            "Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::EventPlayer)])",
        );
        let others = self.body.filter_static(
            "OTHERS",
            "Filter::And(&[Filter::CREATURE, Filter::NotRemembered])",
        );
        Some(vec![format!(
            "Effect::CaptureAffected {{ first: &[Effect::ForEachPlayer {{ players: \
             PlayerRel::EachPlayer, effects: &[Effect::ChooseWith {{ by: PlayerRel::You, \
             count: None, most: Some({most}), effect: &Effect::ChooseCard {{ chooser: \
             PlayerRel::EventPlayer, zone: ChooseZone::Battlefield, filter: &{theirs}, min: 0, \
             max: Amount::Fixed(u32::MAX), movement: ChooseMove::None, then: &[] }} }}] }}], \
             then: &[Effect::SacrificeAll {{ filter: &{others} }}] }}"
        )])
    }
}
