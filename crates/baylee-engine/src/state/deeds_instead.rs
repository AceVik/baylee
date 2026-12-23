//! What a player does or suffers another way ([`Modifier::DoesInstead`];
//! CR 614.1a), asked where the deed is done, and the turns and upkeeps that
//! do not begin (CR 614.10).

use super::GameState;
use baylee_cards_dsl::{DeedInstead, Modifier, PlayerRel};
use baylee_core::ids::{ObjectId, PlayerId};

impl GameState {
    /// How many effects have `player` do what `means` names another way.
    pub(crate) fn deeds_instead(
        &self,
        player: PlayerId,
        means: impl Fn(DeedInstead) -> Option<PlayerRel>,
    ) -> u32 {
        self.modifiers_about(player, |modifier| match modifier {
            Modifier::DoesInstead(deed) => means(deed),
            _ => None,
        })
    }

    /// How many effects whose modifier names whom it is about are about
    /// `player`.
    fn modifiers_about(
        &self,
        player: PlayerId,
        who: impl Fn(Modifier) -> Option<PlayerRel>,
    ) -> u32 {
        if !self.effects.may_change_player_or_sba_rules() {
            return 0;
        }
        let about = self.effects.iter().filter(|fx| {
            who(fx.modifier)
                .and_then(|who| {
                    crate::eval::players_for_source(who, self, fx.controller, fx.source)
                })
                .is_some_and(|players| players.contains(&player))
        });
        u32::try_from(about.count()).unwrap_or(u32::MAX)
    }

    /// The life `player` loses where they would lose `loss`.
    pub(crate) fn life_lost_instead(&self, player: PlayerId, loss: i32) -> i32 {
        let twice = self.deeds_instead(player, |deed| match deed {
            DeedInstead::LoseTwiceTheLife { who } => Some(who),
            _ => None,
        });
        (0..twice.min(31)).fold(loss, |loss, _| loss.saturating_mul(2))
    }

    /// Whether damage dealt to `player` costs them no life.
    pub(crate) fn damage_costs_no_life(&self, player: PlayerId) -> bool {
        self.deeds_instead(player, |deed| match deed {
            DeedInstead::DamageCostsNoLife { who } => Some(who),
            _ => None,
        }) > 0
    }

    /// How many cards `player` scries where they would scry `count`, or
    /// `None` where they have drawn that many instead. Where one effect adds
    /// to the number and another one makes it a draw, the number is added to
    /// first (CR 616.1).
    pub(crate) fn scries_instead(&mut self, player: PlayerId, count: u32) -> Option<u32> {
        let more = self
            .effects
            .may_change_player_or_sba_rules()
            .then(|| {
                self.effects
                    .iter()
                    .filter(|fx| fx.controller == player)
                    .filter_map(|fx| match fx.modifier {
                        Modifier::DoesInstead(DeedInstead::ScryMore(n)) => Some(u32::from(n)),
                        _ => None,
                    })
                    .sum::<u32>()
            })
            .unwrap_or(0);
        let count = count.saturating_add(more);
        let draws = self.deeds_instead(player, |deed| {
            (deed == DeedInstead::DrawInsteadOfScry).then_some(PlayerRel::You)
        });
        if draws == 0 {
            return Some(count);
        }
        self.draw_cards(player, count as usize);
        None
    }

    /// How many effects have this creature explore again.
    pub(crate) fn explores_again(&self, creature: ObjectId) -> u32 {
        if !self.effects.may_change_player_or_sba_rules() {
            return 0;
        }
        let Some(creature) = self.object_or_departed(creature) else {
            return 0;
        };
        let again = self.effects.iter().filter(|fx| {
            fx.modifier == Modifier::DoesInstead(DeedInstead::ExploreTwice)
                && crate::effects::applies_to(self, fx, creature)
        });
        u32::try_from(again.count()).unwrap_or(u32::MAX)
    }

    /// Whether `player` skips an extra turn they would begin.
    pub(crate) fn skips_extra_turns(&self, player: PlayerId) -> bool {
        self.modifiers_about(player, |modifier| match modifier {
            Modifier::SkipExtraTurns { who } => Some(who),
            _ => None,
        }) > 0
    }

    /// Whether `player` skips their upkeep steps.
    pub(crate) fn skips_upkeep_step(&self, player: PlayerId) -> bool {
        self.modifiers_about(player, |modifier| match modifier {
            Modifier::SkipUpkeepStep { who } => Some(who),
            _ => None,
        }) > 0
    }
}
