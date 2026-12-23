//! What the builder's header and its deck side say while a draft's deck is
//! built: how far the deck is, how long there is, and the way out that
//! registers it.

#[allow(clippy::wildcard_imports)] // the header module's shared vocabulary
use super::*;
use crate::lobby::drafting::{self, Action, Ask};

/// Cards a deck of the Limited formats needs at least (CR 100.2b).
const LEAST: usize = 40;

/// How far the deck is, the time left, the suggestion and Ready.
pub(super) fn controls(commands: &mut Commands, env: &Env) -> Vec<Entity> {
    let kit = env.kit;
    let deck = env.deck();
    let lang = env.lang();
    let roomy = matches!(kit.m.frame, Frame::Wide | Frame::Vast);
    let main = deck.drafted_main().len();
    let lands: usize = deck
        .entries(Zone::Main)
        .iter()
        .filter(|entry| deck.station(entry.slot))
        .map(|entry| usize::from(entry.count))
        .sum();
    let said = if roomy {
        Phrase::DraftDeckCount.fill(
            lang,
            &[
                &(main - lands).to_string(),
                &lands.to_string(),
                &main.to_string(),
                &LEAST.to_string(),
            ],
        )
    } else {
        format!("{main}/{LEAST}")
    };
    let ink = if main < LEAST {
        crate::hud::palette::ACTIVE
    } else {
        tokens::INK
    };
    let mut kids = vec![controls::label(commands, kit, &said, kit.m.text, ink)];
    kids.extend(drafting::clock(commands, env.state, kit));
    if roomy {
        kids.push(suggest(commands, env));
    }
    let short = Phrase::DraftAddMore.text_count(lang, LEAST.saturating_sub(main));
    let ready = controls::button_compact(
        commands,
        kit,
        None,
        Phrase::DraftReady.text(lang),
        Weight::Primary,
        if main < LEAST {
            Live::No(&short)
        } else {
            Live::Yes
        },
        (Press::Build(BuildPress::SaveDeck), stop("save")),
    );
    kids.push(ready);
    kids
}

/// The house's deck, in place of the player's.
fn suggest(commands: &mut Commands, env: &Env) -> Entity {
    controls::button_compact(
        commands,
        env.kit,
        None,
        Phrase::DraftAuto.text(env.lang()),
        Weight::Ghost,
        Live::Yes,
        (Press::Draft(Action::Ask(Ask::Suggest)), stop("suggest")),
    )
}

/// Over the deck: the basic lands by themselves, or that taken back, and
/// the suggestion where the header has no room for it.
pub(in crate::buildui) fn helpers(commands: &mut Commands, env: &Env) -> Entity {
    let kit = env.kit;
    let lands = controls::button_compact(
        commands,
        kit,
        None,
        if env.state.draft_undoes() {
            Phrase::ShellUndo
        } else {
            Phrase::DraftSuggestLands
        }
        .text(env.lang()),
        Weight::Secondary,
        Live::Yes,
        (Press::Draft(Action::SuggestLands), stop("lands")),
    );
    let mut kids = vec![lands];
    if !matches!(kit.m.frame, Frame::Wide | Frame::Vast) {
        kids.push(suggest(commands, env));
    }
    line(commands, kit, &kids)
}
