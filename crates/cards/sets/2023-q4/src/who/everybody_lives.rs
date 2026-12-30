//! Everybody Lives! — {1}{W} — Instant
//! Oracle: All creatures gain hexproof and indestructible until end of turn. Players gain hexproof until end of turn. Players can't lose life this turn and players can't lose the game or win the game this turn.
//! Set: WHO #18 — Doctor Who | Scryfall ID: 9dab0052-7f0c-4b56-847f-20552666a271 | Oracle ID: 39213de3-6a4a-4879-a7f9-70f45013765e
// IMPLEMENTED — creature hexproof+indestructible EOT, no-life-loss,
// no-lose/no-win suppression, and hexproof for every player (target
// choices leave a hexproofed opponent out).

static HEXPROOF_INDESTRUCTIBLE: KeywordSet = KeywordSet::HEXPROOF.union(KeywordSet::INDESTRUCTIBLE);

use baylee_cards_dsl::prelude::*;

card!(
    index = index::EVERYBODY_LIVES,
    oracle_id = "39213de3-6a4a-4879-a7f9-70f45013765e",
    scryfall_id = "9dab0052-7f0c-4b56-847f-20552666a271",
    faces = &[face!(
        name = "Everybody Lives!",
        mana_cost = mana!("{1}{W}"),
        types = TypeSet::INSTANT,
    )],
    color_identity = ColorSet::from_slice(&[Color::White]),
    coverage = Coverage::Implemented,
    abilities = &[spell!(&[
        Effect::continuous(
            &Filter::CREATURE,
            Modifier::AddKeyword(HEXPROOF_INDESTRUCTIBLE),
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &Filter::Any,
            Modifier::CantLoseLife {
                who: PlayerRel::EachPlayer
            },
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayersCantLose,
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayersCantWin(PlayerRel::EachPlayer),
            Duration::UntilEndOfTurn
        ),
        Effect::continuous(
            &Filter::Any,
            Modifier::PlayerHexproof {
                who: PlayerRel::EachPlayer
            },
            Duration::UntilEndOfTurn
        ),
    ])],
);
