//! Recorded effects shared by the table, chat and reward screens.
//! All editing and peak normalisation happen offline in art/baylee/foley.

use baylee_client_core::cue::{Beat, Cue};
use baylee_client_core::lobby::home::step::Kind;
use baylee_client_core::lobby::home::{Place, Thing};
use baylee_client_core::social::ChatCue;
use baylee_dice::throw::Contact;

macro_rules! recordings {
    ($($(#[$attr:meta])* $name:ident => $file:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
        pub(super) enum Clip { $($(#[$attr])* $name),+ }

        impl Clip {
            #[cfg(test)]
            pub(super) const ALL: &[Self] = &[$($(#[$attr])* Self::$name),+];

            pub(super) fn wav(self) -> &'static [u8] {
                match self {
                    $($(#[$attr])* Self::$name => include_bytes!(concat!("../../../../art/baylee/foley/out/", $file, ".wav"))),+
                }
            }
        }
    };
}

recordings! {
    Cards => "cards",
    Grow => "grow",
    Shrink => "shrink",
    Clasp => "clasp",
    Clock => "clock",
    Draw => "draw",
    DungeonDone => "dungeon-done",
    FireworkA => "firework-a",
    FireworkB => "firework-b",
    FireworkC => "firework-c",
    First => "first",
    Frost => "frost",
    Gain => "gain",
    Group => "group",
    Homeward => "homeward",
    Impact => "impact",
    Invite => "invite",
    Land => "land",
    Lose => "lose",
    Loss => "loss",
    ManaBurst => "mana-burst",
    Mention => "mention",
    Priority => "priority",
    Purse => "purse",
    Refused => "refused",
    Reward => "reward",
    RingTempt => "ring-tempt",
    Rocket => "rocket",
    RoomEnter => "room-enter",
    Select => "select",
    Sent => "sent",
    Spell => "spell",
    Tab => "tab",
    Turn => "turn",
    Whisper => "whisper",
    Win => "win",
    CallBack => "call-back",
    CallJoined => "call-joined",
    CallOver => "call-over",
    CallRing => "call-ring",
    CoinRing => "coin-ring",
    CoinTap => "coin-tap",
    DieBody => "dice-body",
    DieTip => "dice-tip",
}

/// A playback instruction for one existing asset. The master never exceeds
/// unity, so the chosen gain also bounds this voice in the frame budget.
#[derive(Clone, Copy, Debug)]
pub(super) struct Voice {
    pub clip: Clip,
    pub gain: f32,
    pub speed: f32,
    pub stop_ms: Option<u64>,
}

impl Clip {
    pub(super) const fn at(self, gain: f32, speed: f32) -> Voice {
        Voice {
            clip: self,
            gain,
            speed,
            stop_ms: None,
        }
    }
}

impl Voice {
    // One recording per family. End after the count's last reflection,
    // inside the silent gap before the next gesture in the edit list.
    fn counted(mut self, count: u8, stops: &[u64]) -> Self {
        self.stop_ms = stops.get(usize::from(count.saturating_sub(1))).copied();
        self
    }
}

/// A die or a coin on the felt. A face lands fuller than a corner, a coin
/// rings where its rim strikes and taps while it settles; what lies there
/// together shares its loudness.
pub(super) fn die(contact: Contact, coin: bool, die: usize, of: usize) -> Voice {
    let clip = match (coin, contact.flat) {
        (true, _) if contact.force > 0.5 => Clip::CoinRing,
        (true, _) => Clip::CoinTap,
        (false, true) => Clip::DieBody,
        (false, false) => Clip::DieTip,
    };
    // A quieter touch is a smaller one, and sounds a little higher. No two
    // dice of a throw are quite of one size.
    let speed = [0.96, 1.06, 1.0, 1.09, 0.93, 1.03, 0.98, 1.07, 0.95, 1.01][die % 10];
    let together = (of.max(1) as f32).sqrt();
    clip.at(
        0.225 * contact.force / together,
        speed + 0.1 * (1.0 - contact.force),
    )
}

/// A peg of the turn dial. The slower the hand comes past, the fuller it
/// clicks: the last of them are the ones listened for.
pub(super) fn peg(speed: f32) -> Voice {
    let slow = 1.0 - speed.clamp(0.0, 1.0);
    Clip::DieTip.at(0.035 + 0.055 * slow, 1.5 - 0.25 * slow)
}

const CARD_STOPS: &[u64] = &[124, 247, 364, 475, 580, 680];
const COUNTER_STOPS: &[u64] = &[184, 364, 534, 694];
const TAPS: [f32; 6] = [1.0, 0.971, 1.019, 0.982, 1.032, 0.965];

pub(super) fn duel(beat: Beat, cycle: usize) -> Voice {
    let mut voice = match beat.cue {
        Cue::FirstStrike => Clip::First.at(0.31, 1.0),
        Cue::CombatStrike => Clip::Impact.at(0.38, 1.0),
        Cue::MyLifeLost => Clip::Loss.at(0.53, 1.0),
        Cue::MyLifeGained => Clip::Gain.at(0.51, 1.0),
        Cue::TheirLifeLost => Clip::Loss.at(0.22, 0.80),
        Cue::TheirLifeGained => Clip::Gain.at(0.20, 0.80),
        Cue::YourMove => Clip::Priority.at(0.18, TAPS[cycle % TAPS.len()]),
        Cue::TurnPassed => Clip::Turn.at(0.14, 1.0),
        Cue::ClockLow => Clip::Clock.at(0.32, 1.0),
        Cue::Refused => Clip::Refused.at(0.35, 1.0),
        Cue::GameWon => Clip::Win.at(0.43, 1.0),
        Cue::GameLost => Clip::Lose.at(0.40, 1.0),
        Cue::GameDrawn => Clip::Draw.at(0.38, 1.0),
        Cue::CardDrawn => Clip::Cards.at(0.13, 1.0).counted(beat.count, CARD_STOPS),
        Cue::CreatureGrew => Clip::Grow.at(0.21, 1.0).counted(beat.count, COUNTER_STOPS),
        Cue::CreatureShrank => Clip::Shrink
            .at(0.22, 1.0)
            .counted(beat.count, COUNTER_STOPS),
        Cue::LandPlayed => Clip::Land.at(0.17, 1.0),
        Cue::SpellCast => Clip::Spell.at(0.21, 1.0),
        Cue::Activated => Clip::Clasp.at(0.15, 1.15),
        Cue::Countered => Clip::Frost.at(0.23, 1.14),
        Cue::Discarded => Clip::Land.at(0.14, 0.78),
        Cue::Day => Clip::Gain.at(0.14, 1.23),
        Cue::Night => Clip::Spell.at(0.13, 0.67),
        Cue::Crowned => Clip::Reward.at(0.19, 0.88),
        Cue::Initiative => Clip::Invite.at(0.17, 0.85),
        Cue::MyRingTempts => Clip::RingTempt.at(0.16, 1.0),
        Cue::TheirRingTempts => Clip::RingTempt.at(0.10, 0.92),
        Cue::MyRoomEntered => Clip::RoomEnter.at(0.16, TAPS[cycle % TAPS.len()]),
        Cue::TheirRoomEntered => Clip::RoomEnter.at(0.10, 0.9 * TAPS[cycle % TAPS.len()]),
        Cue::MyDungeonCompleted => Clip::DungeonDone.at(0.16, 1.0),
        Cue::TheirDungeonCompleted => Clip::DungeonDone.at(0.10, 0.92),
    };
    // A one-point ping and a heavy swing should have different weight.
    // Pitch and gain fall within the original voice's peak budget.
    match beat.life {
        0 => {}
        1..=2 => {
            voice.gain *= 0.72;
            voice.speed *= 1.09;
        }
        3..=5 => voice.gain *= 0.9,
        _ => voice.speed *= 0.92,
    }
    voice
}

/// The sound of a thing on the lobby's painted tables, as far as what is
/// recorded has its material: cards, brass, paper, a clock. The Tower's page
/// has a sound of its own as it opens.
pub(super) const fn thing(thing: Thing) -> Option<Voice> {
    Some(match thing {
        Thing::Place(Place::Play) => Clip::Cards.at(0.13, 1.0),
        Thing::Place(Place::Ranked) => Clip::Clasp.at(0.12, 1.0),
        Thing::Place(Place::Adventure | Place::Profile) => Clip::Tab.at(0.12, 0.94),
        Thing::Place(Place::Tasks) => Clip::Clock.at(0.14, 1.0),
        Thing::Place(Place::Tower) => return None,
        Thing::Kind(Kind::House) => Clip::Priority.at(0.16, 1.0),
        Thing::Kind(Kind::Table | Kind::Draft) => Clip::Tab.at(0.085, 1.04),
    })
}

/// A burst of the fireworks over the tavern, soft and far off: `of` picks the
/// recording and its pitch, `large` from 0 to 1 is how much of a burst it is.
pub(super) fn burst(of: u8, large: f32) -> Voice {
    let clip = [Clip::FireworkA, Clip::FireworkB, Clip::FireworkC][usize::from(of % 3)];
    let speed = TAPS[usize::from(of / 3) % TAPS.len()];
    clip.at(0.035 + 0.045 * large.clamp(0.0, 1.0), speed)
}

/// When the chat catches up, prefer a mention to an incidental room line.
/// One sound per frame avoids adding identical waveforms at full gain.
pub(super) fn chat(cues: &[ChatCue]) -> Option<Voice> {
    let order = [
        (ChatCue::Mention, Clip::Mention.at(0.18, 1.0)),
        (ChatCue::FriendRequest, Clip::Invite.at(0.19, 1.0)),
        (ChatCue::Whisper, Clip::Whisper.at(0.16, 1.0)),
        (ChatCue::GroupLine, Clip::Group.at(0.11, 1.0)),
        (ChatCue::Sent, Clip::Sent.at(0.065, 1.0)),
    ];
    order
        .into_iter()
        .find_map(|(cue, voice)| cues.contains(&cue).then_some(voice))
}
