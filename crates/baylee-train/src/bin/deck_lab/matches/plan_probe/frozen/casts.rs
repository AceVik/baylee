//! Fixed legal choices between two spells. Identify them by card and
//! object even when the initial hand order is reversed.
use super::super::tests::opening_plan;
use super::{GamePreset, Plan, Session};
use anyhow::{Context as _, Result, ensure};
use baylee_cards::{decks::preset_for, ranked::registration};
use baylee_core::generated::index::{
    CENTAUR_COURSER, CYLIAN_ELF, DARKSTEEL_INGOT, FOREST, GIANT_SPIDER, GRIZZLY_BEARS,
    JAYEMDAE_TOME,
};
use baylee_core::ids::{CardIndex, PlayerId};
use baylee_core::preset::{AIProfile, ScenarioSetup, ScenarioStartStep, SeatController};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_train::features4::{EncodedCandidates4, EncodedState4};
use baylee_view::PlayerView;
use serde::Serialize;

pub(super) mod payoff;

fn setup(preset: &mut GamePreset) {
    setup_hand(preset, &[CYLIAN_ELF, GRIZZLY_BEARS]);
}

fn setup_hand(preset: &mut GamePreset, hand: &[CardIndex]) {
    preset.house_rules.starting_player = Some(0);
    preset.house_rules.scenario = Some(ScenarioSetup {
        start_step: Some(ScenarioStartStep::FirstMain),
        ..Default::default()
    });
    let seat = &mut preset.seats[0];
    // Move the cards out of the library, preserving the registered multiset.
    let mut take = |id| {
        let index = seat.deck.iter().position(|c| c.card == id).unwrap();
        seat.deck.remove(index)
    };
    seat.starting_hand = Some(hand.iter().copied().map(&mut take).collect());
    seat.starting_battlefield = vec![take(FOREST), take(FOREST)];
}

pub(super) fn paired_presets() -> [(Plan, GamePreset); 2] {
    // Neither partner has an ability. In particular a mana ability would
    // also change the deck summary passed to the frozen player.
    let [bears, elves] = ["Runeclaw Bear", "Elvish Warrior"].map(|partner| {
        let main = [
            "24 Forest".into(),
            "12 Grizzly Bears".into(),
            format!("12 {partner}"),
            "12 Cylian Elf".into(),
        ];
        registration("standard", &main, &[], &[]).unwrap().deck
    });
    // Both seats must refer to the same print table. Build it once for
    // the union of the two decks, then fix the opponent to the bear list.
    let mut elf_game = preset_for(17, &bears, &elves);
    for seat in &mut elf_game.seats {
        seat.controller = SeatController::Ai(AIProfile::EXPERT);
    }
    elf_game.seats.swap(0, 1);
    let mut bear_game = elf_game.clone();
    bear_game.seats[0] = bear_game.seats[1].clone();
    setup(&mut bear_game);
    setup(&mut elf_game);
    [
        (opening_plan(&bears), bear_game),
        (opening_plan(&elves), elf_game),
    ]
}

#[derive(Serialize)]
pub(super) struct Cast {
    candidate: usize,
    entity: usize,
}

#[derive(Clone, Copy)]
pub(super) enum Choice {
    BearElf,
    CourserSpider,
    IngotTome,
}

impl Choice {
    // E11 offers CastSpell after mana has been floated. Provide the recurrent
    // player the passive view before each setup action just as in a real game.
    pub(super) fn tap_forests(
        self,
        game: &mut Session,
        seat: PlayerId,
        mut observe: impl FnMut(&PlayerView) -> Result<()>,
    ) -> Result<()> {
        let forests = match self {
            Self::BearElf => 2,
            Self::CourserSpider | Self::IngotTome => 4,
        };
        for _ in 0..forests {
            observe(&game.observe_view_with_announcement_context(seat))?;
            let (pending, view) = game
                .view_for_with_announcement_context(seat)
                .context("mana priority")?;
            let Pending::Priority { legal, .. } = pending else {
                anyhow::bail!("expected priority before tapping");
            };
            let source = *legal
                .mana_abilities
                .first()
                .context("missing mana source")?;
            ensure!(
                view.object(source)
                    .and_then(|o| o.card)
                    .is_some_and(|c| c.index == FOREST)
            );
            game.act_slice(seat, PlayerAction::ActivateManaAbility { source }, 0)
                .map_err(|_| anyhow::anyhow!("forest activation rejected"))?;
        }
        Ok(())
    }

    pub(super) fn locate(
        self,
        pending: &Pending,
        view: &PlayerView,
        state: &EncodedState4,
        menu: &EncodedCandidates4,
    ) -> Result<[Cast; 2]> {
        let Pending::Priority { legal, .. } = pending else {
            anyhow::bail!("expected priority");
        };
        ensure!(legal.can_pass && legal.castable.len() == 2);
        let locate = |id| -> Result<Cast> {
            let obj = view
                .hand
                .iter()
                .find(|c| c.card.index == id)
                .context("spell in hand")?;
            ensure!(legal.castable.contains(&obj.id));
            let entity = state.find_entity(obj.id).context("hand row")?;
            let action = PlayerAction::CastSpell { card: obj.id };
            let (candidate, entry) = menu
                .candidates
                .iter()
                .enumerate()
                .find(|(_, c)| c.action.as_ref() == Some(&action))
                .context("cast candidate")?;
            ensure!(entry.card_id == id.get() && usize::try_from(entry.entity_idx)? == entity);
            Ok(Cast { candidate, entity })
        };
        let spells = match self {
            Self::BearElf => [locate(GRIZZLY_BEARS)?, locate(CYLIAN_ELF)?],
            Self::CourserSpider => [locate(CENTAUR_COURSER)?, locate(GIANT_SPIDER)?],
            Self::IngotTome => [locate(DARKSTEEL_INGOT)?, locate(JAYEMDAE_TOME)?],
        };
        ensure!(spells[0].entity != spells[1].entity && spells[0].candidate != spells[1].candidate);
        Ok(spells)
    }
}

#[test]
fn both_casts_are_accepted_from_the_same_position() -> Result<()> {
    let [bears, elves] = paired_presets();
    let mut check = elves.1.clone();
    check.seats[0].deck.clone_from(&bears.1.seats[0].deck);
    ensure!(check == bears.1, "only the pilot's library may differ");
    ensure!(bears.1 != elves.1);
    check_choices(bears, true)?;
    check_choices(elves, false)
}

fn check_choices((plan, preset): (Plan, GamePreset), favor_bear: bool) -> Result<()> {
    use baylee_train::features11::{encode_candidates11, encode_state11};
    let seat = PlayerId::new(0);
    for selected in 0..2 {
        let mut game = Session::new(&preset).context("two-spell scenario")?;
        ensure!(game.take_over(seat));
        Choice::BearElf.tap_forests(&mut game, seat, |_| Ok(()))?;
        let (pending, view) = game
            .view_for_with_announcement_context(seat)
            .context("spell choice")?;
        let state = encode_state11(&view, Some(&pending), None, &[None, None]);
        let menu = encode_candidates11(&state, &view, &pending);
        let spells = Choice::BearElf.locate(&pending, &view, &state, &menu)?;
        let frame = super::project(&plan, &view, &state);
        let [bear, elf] = spells
            .each_ref()
            .map(|cast| frame.entities[cast.entity].unwrap()[2]);
        ensure!(if favor_bear { bear > elf } else { elf > bear });
        let action = menu.candidates[spells[selected].candidate]
            .action
            .clone()
            .unwrap();
        game.act_slice(seat, action, 0)
            .map_err(|_| anyhow::anyhow!("cast rejected"))?;
    }
    Ok(())
}
