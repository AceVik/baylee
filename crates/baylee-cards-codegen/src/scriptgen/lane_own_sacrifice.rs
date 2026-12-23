//! A permanent that is sacrificed when its last counter comes: "sacrifice
//! it. If you do, exile the top four cards of your library. You may cast any
//! number of spells from among them without paying their mana costs. Put the
//! rest into your hand."; and the counter it gets with another permanent.

use super::chains::LineFlags;
use super::wave27c::CaptureScope;
use super::{Chain, Params, Tx};

impl Tx<'_> {
    /// The step `name` where it is a `wanted` one, with `IsImprinted` said
    /// as the word for the cards an instruction has just moved.
    fn own_sacrifice_step(&self, name: &str, wanted: &str) -> Option<Params> {
        let body = self
            .svars
            .get(name.trim())?
            .replace("IsImprinted", "IsRemembered");
        let (api, mut p) = Params::parse(&body)?;
        p.drop_prose();
        (api == wanted).then_some(p)
    }

    /// `Sacrifice | Defined$ Self` before an exile that happens only if it
    /// was sacrificed (CR 608.2c), whose cards are cast or come to the hand.
    pub(super) fn sacrificed_for_free_spells(
        &mut self,
        p: &mut Params,
        sub: &mut Option<String>,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        if targets_here || self.on_a_spell {
            return None;
        }
        let mut own = p.clone();
        if own.take("Defined").as_deref() != Some("Self")
            || own.take("RememberSacrificed").as_deref() != Some("True")
            || !own.exhausted()
        {
            return None;
        }
        let mut dig = self.own_sacrifice_step(sub.as_deref()?, "Dig")?;
        let says = |p: &mut Params, words: &[(&str, &str)]| {
            words
                .iter()
                .all(|(key, value)| p.take(key).as_deref() == Some(*value))
        };
        let count: u8 = dig.take("DigNum")?.parse().ok()?;
        let play = dig.take("SubAbility")?;
        if !says(
            &mut dig,
            &[
                ("ConditionDefined", "Remembered"),
                ("ConditionPresent", "Card"),
                ("Defined", "You"),
                ("ChangeNum", "All"),
                ("DestinationZone", "Exile"),
                ("Imprint", "True"),
            ],
        ) || !dig.exhausted()
        {
            return None;
        }
        let mut play = self.own_sacrifice_step(&play, "Play")?;
        let mut rest = self.own_sacrifice_step(&play.take("SubAbility")?, "ChangeZone")?;
        if !says(
            &mut rest,
            &[
                ("Defined", "Imprinted"),
                ("Origin", "Exile"),
                ("Destination", "Hand"),
            ],
        ) {
            return None;
        }
        let mut cleanup = self.own_sacrifice_step(&rest.take("SubAbility")?, "Cleanup")?;
        if !rest.exhausted()
            || !says(
                &mut cleanup,
                &[("ClearRemembered", "True"), ("ClearImprinted", "True")],
            )
            || !cleanup.exhausted()
        {
            return None;
        }
        let (_, mut rest) = Params::parse(
            "DB$ ChangeZoneAll | ChangeType$ Card.IsRemembered | Origin$ Exile | \
             Destination$ Hand",
        )?;
        let scope = self.capture_scope.replace(CaptureScope {
            single_object: count == 1,
            guaranteed_valid: None,
            from_battlefield: false,
            you_own_only: true,
            multi_player: false,
            captured_zone: Some("ZoneSel::ExileAll"),
            dest_hand_you: false,
        });
        let then = self
            .wave28d_capture_play_step(
                &mut play,
                None,
                LineFlags {
                    targets_here: false,
                    targets_a_player: false,
                    single_target: false,
                    prior_target_used: false,
                },
            )
            .filter(|_| play.exhausted())
            .and_then(|mut then| {
                then.extend(self.wave28d_capture_change_zone_all_exile(&mut rest)?);
                Some(then)
            });
        self.capture_scope = scope;
        let then = then?.join(", ");
        *p = own;
        *sub = None;
        Some(vec![format!(
            "Effect::SacrificeSelfThen {{ then: &[Effect::CaptureAffected {{ \
             first: &[Effect::ExileTop {{ who: PlayerRel::You, count: Amount::Fixed({count}) }}], \
             then: &[{then}] }}] }}"
        )])
    }

    /// `PutCounterAll` for the permanent a trigger is about and this one:
    /// "put a +1/+1 counter on that creature and a plan counter on this".
    pub(super) fn counters_on_the_event_and_this(
        &mut self,
        p: &mut Params,
        targets_here: bool,
    ) -> Option<Vec<String>> {
        let mut own = p.clone();
        if targets_here
            || own.take("ValidCards").as_deref() != Some("Card.TriggeredCard")
            || own.take("ValidCards2").as_deref() != Some("Card.Self")
            || !matches!(own.take("CounterNum").as_deref(), None | Some("1"))
            || !matches!(own.take("CounterNum2").as_deref(), None | Some("1"))
        {
            return None;
        }
        let (that, this) = (own.take("CounterType")?, own.take("CounterType2")?);
        if !own.exhausted() {
            return None;
        }
        let mut chain = Chain::default();
        for (defined, kind) in [("TriggeredCard", that), ("Self", this)] {
            self.chain(
                &format!(
                    "DB$ PutCounter | Defined$ {defined} | CounterType$ {kind} | CounterNum$ 1"
                ),
                &mut chain,
            )?;
        }
        *p = own;
        Some(chain.effects)
    }
}
