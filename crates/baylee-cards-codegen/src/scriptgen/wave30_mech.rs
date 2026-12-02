//! Wave 30 pure-paper engine mechanics:
//! - Murders at Karlov Manor Cases (`CR 720.1`–`CR 720.3c`, `Solved` designation)
//! - Duskmourn Eerie / Room full-unlock (`CR 709.5i`, `CR 207.2c`, `Trigger::RoomFullyUnlocked`)
//! - Surveil triggers (`CR 701.25a–d`, `Trigger::Surveilled`)
//! - Battle for Zendikar Ingest (`CR 702.115`, `KeywordSet::INGEST`)

use super::{Params, Tx};

impl Tx<'_> {
    pub(super) fn wave30_ingest_keyword(&mut self) -> Option<()> {
        self.require_permanent_keyword("Ingest")?;
        if !self.body.keywords.iter().any(|k| k == "KeywordSet::INGEST") {
            self.body.keywords.push("KeywordSet::INGEST".to_string());
        }
        self.body.abilities.push(
            "triggered!(Trigger::DealsCombatDamageToPlayer(&Filter::This),              &[Effect::ExileTop { who: PlayerRel::DamagedPlayer, count: Amount::Fixed(1) }])"
                .to_string(),
        );
        Some(())
    }

    pub(super) fn wave30_surveil_trigger(&mut self, p: &mut Params) -> Option<String> {
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("a `Surveil` trigger for `{other}`")),
        };
        let first_this_turn = match p.take("FirstTime").as_deref() {
            None | Some("False") => false,
            Some("True") => true,
            Some(other) => return self.deny(format!("`Surveil` `FirstTime$ {other}`")),
        };
        Some(format!(
            "Trigger::Surveilled {{ who: {who}, first_this_turn: {first_this_turn} }}"
        ))
    }

    pub(super) fn wave30_fully_unlock_trigger(&mut self, p: &mut Params) -> Option<String> {
        match p.take("ValidCard").as_deref() {
            None | Some("Card.Room" | "Room") => {}
            Some(other) => return self.deny(format!("a `FullyUnlock` trigger on `{other}`")),
        }
        let who = match p.take("ValidPlayer").as_deref() {
            None | Some("Player") => "PlayerRel::EachPlayer",
            Some("You") => "PlayerRel::You",
            Some("Opponent" | "Player.Opponent") => "PlayerRel::EachOpponent",
            Some(other) => return self.deny(format!("a `FullyUnlock` trigger for `{other}`")),
        };
        Some(format!("Trigger::RoomFullyUnlocked {{ who: {who} }}"))
    }
}
