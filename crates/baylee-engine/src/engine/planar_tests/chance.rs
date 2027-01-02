//! The planar die is a die for whoever listens to dice (CR 706.7, 901.9d).
use super::*;
use baylee_cards_dsl::KeywordAction;

const GAMBLER: u32 = 901_050;

/// "Whenever you leave something to chance, you gain 100 life."
static GAMBLES: &[AbilityDef] = &[triggered!(
    Trigger::Performs {
        action: KeywordAction::LeaveToChance,
        who: PlayerRel::You,
        filter: &Filter::Any
    },
    &[Effect::gain_life(100)]
)];

#[test]
fn rolling_the_planar_die_is_leaving_something_to_chance() {
    let gambler = card(
        GAMBLER,
        FaceDef {
            types: TypeSet::ENCHANTMENT,
            ..land_face("Gambler")
        },
        KeywordSet::EMPTY,
        GAMBLES,
    );
    let mut game = game(
        &table(&[HILL], &[GAMBLER]),
        vec![plane(HILL, "Hill", &[]), gambler],
    );
    keep_mulligans(&mut game);
    to_main(&mut game, A);
    let life = |game: &Bench, seat: PlayerId| game.state.players[usize::from(seat.get())].life;
    let (mine, theirs) = (life(&game, A), life(&game, B));

    // The special action of the turn's player.
    game.apply(A, ROLL).expect("the first roll is free");
    settle(&mut game, A);
    assert_eq!(life(&game, A) - mine, 100);
    assert_eq!(life(&game, B), theirs, "nobody else rolled");

    // An effect that has the other player roll.
    effect_roll(&mut game, B, 2);
    settle(&mut game, A);
    assert_eq!(life(&game, A) - mine, 100);
}
