//! The throws of a game on its table: the dice and coins of cards, and the
//! roll for who goes first.
//!
//! Everything here happens beside the game. A throw is a picture of a result
//! the log already holds: it takes no click, stands under every question and
//! every sheet, keeps off the cards ([`super::spot`]) and is gone after a
//! moment, sooner where the next one waits.

use baylee_client_core::{
    Lang,
    dice::{
        Thrown, What,
        first::{self, FirstRoll},
    },
    i18n::{Phrase, seat_name},
    prefs::DiceThrows,
};
use baylee_core::ids::PlayerId;
use baylee_dice::{group, look::Paint, throw::Ask};
use bevy::prelude::*;

use super::{
    caption::{self, Captions, Under, Words},
    cast::{self, Part},
    flight::{self, Die, Flight, Piece, Pieces, Place},
    floor::Things,
    kit::Workshop,
    ring::{self, Ring},
    spot::{Floor, Need, Wish, spots},
    stage::{Seen, Stage},
};
use crate::{
    Duel, DuelPhase, hud::UiFonts, outside::Behind, prefs::Prefs, settings::ClientSettings,
    sound::Effects, table,
};

/// How long dice lie before they go: time to look over and read a number.
const HOLD: f32 = 1.7;
/// The same where the player wants it short.
const HOLD_SHORT: f32 = 0.95;
/// What is left of it where another throw waits.
const HOLD_BUSY: f32 = 0.45;
/// The last round of the roll for the first turn, which everybody waits for.
const HOLD_FIRST: f32 = 2.3;
/// How much of a throw is left where it is short: its last tumble.
const SHORT: f32 = 0.5;
/// A throw waits this long, so that what the game asks along with its result
/// is laid out and the dice can lie beside it.
const SETTLED: f32 = 0.12;
/// The room for a name in the first roll: up to eight stand round one dial.
const NAME: f32 = 110.0;
/// The table is given this long to be looked at before the first roll.
const FIRST_AFTER: f32 = 0.7;

/// What is on the table, and what of the opening is still to come.
#[derive(Resource, Default)]
pub struct Show {
    scene: Vec<Cast>,
    next: Option<Thrown>,
    /// How long that has waited for the table to settle.
    waited: f32,
    /// How many throws the game had told of when last looked.
    told: u64,
    numbered: u64,
    first: First,
}

/// The roll for the first turn: once a game.
#[derive(Default)]
struct First {
    /// The game it was shown in, or was not to be shown in.
    done: Option<String>,
    waited: f32,
    roll: Option<FirstRoll>,
    round: usize,
}

/// One player's dice on the table.
struct Cast {
    planar: bool,
    flight: Flight,
    place: Place,
    /// Where on the felt its caption hangs while they roll, and once they
    /// lie.
    feet: [Vec3; 2],
    /// What it says while they roll, and once they lie.
    rolling: Words,
    rest: Words,
    /// Where it is heard from: 0 at the left of the window, 1 at its right.
    side: f32,
    /// What it covered of the window when it was thrown, and of that the
    /// dice and the words.
    covers: Rect,
    #[cfg(any(test, feature = "dev-control"))]
    parts: [Rect; 2],
    /// Whether no card lay there then.
    clear: bool,
    /// How large its dice are, in the HUD's own units.
    #[cfg(feature = "dev-control")]
    pixels: f32,
}

impl Show {
    /// Keep the front at the horizon until the face has been readable for
    /// the same interval a busy table gives every other result.
    pub(crate) fn reading_plane(&self, duel: &Duel) -> bool {
        duel.throws.planar_waits()
            || self
                .next
                .as_ref()
                .is_some_and(|t| matches!(t.what, What::Planar(_)))
            || self
                .scene
                .iter()
                .any(|c| c.planar && c.flight.seconds < c.flight.still + HOLD_BUSY)
    }

    /// Whether anything is thrown or about to be.
    pub(super) fn busy(&self) -> bool {
        !self.scene.is_empty() || self.next.is_some() || self.first.roll.is_some()
    }

    /// The dice on the table as JSON, for the dev-control harness, with
    /// lengths in the window's pixels: `ui` of them to one of the HUD's.
    #[cfg(feature = "dev-control")]
    #[must_use]
    pub fn diagnostic(&self, ui: f32) -> serde_json::Value {
        let casts = self.scene.iter().map(|cast| {
            let told = |it: Rect| [it.min.x, it.min.y, it.width(), it.height()].map(|n| n * ui);
            serde_json::json!({
                "number": cast.flight.number,
                "dice": cast.flight.dice.len(),
                "rolling": cast.flight.rolling(),
                "seconds": cast.flight.seconds,
                "radius": cast.pixels * ui,
                "who": cast.rolling.who,
                "what": cast.rest.what,
                "note": cast.rest.note,
                "rect": told(cast.covers),
                "parts": cast.parts.map(told),
            })
        });
        serde_json::json!({
            "thrown": self.numbered,
            "table": casts.collect::<Vec<_>>(),
        })
    }

    /// What each player's dice cover of the window.
    #[cfg(test)]
    pub(super) fn covered(&self) -> impl Iterator<Item = Rect> {
        self.scene.iter().map(|cast| cast.covers)
    }

    /// The same, and whose they are.
    #[cfg(test)]
    pub(super) fn casts(&self) -> impl Iterator<Item = ([Rect; 2], String)> {
        let whose = |cast: &Cast| (cast.parts, cast.rolling.who.clone());
        self.scene.iter().map(whose)
    }

    fn clear(&mut self) {
        self.scene.clear();
        self.next = None;
        self.waited = 0.0;
        self.first.roll = None;
    }
}

/// Everything the table was told to throw, one at a time.
pub(super) fn fetch(mut duel: ResMut<Duel>, mut show: ResMut<Show>, prefs: Res<Prefs>) {
    let told = duel.throws.told();
    if told < show.told {
        show.clear();
    }
    if told != show.told {
        show.told = told;
    }
    // Looked at before it is touched: a table without a throw is not changed.
    if !duel.throws.waits() {
        return;
    }
    if prefs.all().dice.throws == DiceThrows::Off {
        duel.throws.clear();
    } else if !show.busy() {
        show.next = duel.throws.take();
    }
}

/// A new table: nothing of the last one lies on it.
pub(super) fn tidy(mut show: ResMut<Show>) {
    show.clear();
}

/// Works out who rolled what for the first turn, as the game begins and only
/// then: a table somebody joins later, and one where the first player was
/// given, begins without.
pub(super) fn first(
    duel: Res<Duel>,
    mut show: ResMut<Show>,
    prefs: Res<Prefs>,
    behind: Option<Res<Behind>>,
    time: Res<Time>,
) {
    let (Some(statics), Some(view)) = (&duel.statics, &duel.view) else {
        return;
    };
    let game = &statics.game_id;
    if show.first.done.as_ref() == Some(game) {
        return;
    }
    let given = behind.is_some_and(|b| b.starter_given) || duel.starter_given;
    let begun = view.turn > 1 || {
        use baylee_view::LogEvent::TurnStarted;
        let mut told = duel.log.entries().iter();
        told.any(|entry| matches!(entry.event, TurnStarted { .. }))
    };
    if given || begun || prefs.all().dice.throws == DiceThrows::Off {
        show.first.done = Some(game.clone());
        return;
    }
    show.first.waited += time.delta_secs();
    if show.first.waited < FIRST_AFTER {
        return;
    }
    show.first = First {
        done: Some(game.clone()),
        roll: first::roll(statics, view.active),
        ..default()
    };
}

/// What is known about whoever throws.
struct Thrower {
    name: String,
    paint: Paint,
    /// The turn of their side of the table against the first seat's.
    facing: f32,
    /// Where their dice should lie: between the table's middle and their
    /// board.
    wish: Wish,
}

/// How far from the middle of the table towards a board's a throw wants to
/// lie.
const TOWARDS: f32 = 0.46;

struct Reader<'a> {
    duel: &'a Duel,
    prefs: &'a Prefs,
    lang: Lang,
    seen: &'a Seen,
}

impl Reader<'_> {
    fn me(&self) -> Option<PlayerId> {
        let view = self.duel.view.as_ref()?;
        (!self.duel.watching).then_some(view.seat)
    }

    fn name(&self, player: PlayerId) -> String {
        if self.me() == Some(player) {
            return Phrase::You.text(self.lang).to_string();
        }
        seat_name(self.lang, self.duel.display_statics(), player)
    }

    /// Several players are one side.
    fn names(&self, players: &[PlayerId]) -> String {
        let names: Vec<String> = players.iter().map(|player| self.name(*player)).collect();
        names.join(" + ")
    }

    fn thrower(&self, player: PlayerId, coin: bool) -> Thrower {
        let slot = self.duel.layout.as_ref().and_then(|it| it.shown(player));
        let accent = slot.map_or(Color::WHITE, table::seat_accent).to_srgba();
        let middle = self.seen.size * Vec2::new(0.5, 0.45);
        Thrower {
            name: self.name(player),
            paint: if self.me() == Some(player) {
                cast::own(self.prefs.all().dice, coin)
            } else {
                cast::theirs([accent.red, accent.green, accent.blue], coin)
            },
            facing: slot.map_or(0.0, |slot| slot.facing),
            wish: Wish {
                by: player,
                at: slot
                    .and_then(|slot| self.seen.lens.project(slot.center * TOWARDS))
                    .unwrap_or(middle),
            },
        }
    }
}

/// How large dice are drawn, in the HUD's own units: they have to be read on
/// a phone and must not fill a desk.
fn pixels(size: Vec2, count: usize) -> f32 {
    let one = (size.y * 0.055).min(size.x * 0.045).clamp(17.0, 60.0);
    let many = match count {
        0..=2 => 1.0,
        3..=5 => 0.86,
        _ => 0.76,
    };
    (one * many).max(16.0)
}

/// What is thrown at once by one player.
struct Throw {
    parts: Vec<Part>,
    by: Thrower,
    /// The way to it from the dial, and how wide what is said under it may
    /// become, for the roll for the first turn.
    ring: Option<(Vec2, f32)>,
    rolling: Words,
    rest: Words,
    hold: f32,
}

impl Throw {
    /// The room for whatever is written under it.
    fn wide(&self) -> f32 {
        self.rolling.wide().max(self.rest.wide())
    }

    /// How its rows are turned against the reader.
    fn turn(&self, seen: &Seen) -> f32 {
        -self.by.facing - seen.yaw
    }
}

/// Makes the dice of one player, to lie at `at` on the screen.
fn cast_one(
    number: u64,
    throw: Throw,
    seen: &Seen,
    (ring::Place { at, aside }, pixels): (ring::Place, f32),
    need: &Need,
    workshop: &mut Workshop,
) -> Option<Cast> {
    let count = throw.parts.len();
    let turn = throw.turn(seen);
    let mut place = seen.under(at, pixels)?;
    place.heading = Quat::from_rotation_y(-throw.by.facing);
    // The reader's own way up, seen from where the dice come from.
    let upright = Quat::from_rotation_y(-turn);
    let mut places = group::places(count);
    // They are read as anybody reads: along the rows, the far one first. The
    // row is a whole number, so the order holds however the table is turned.
    let to_reader = |at: &Vec2| {
        let on = upright.inverse() * Vec3::new(at.x, 0.0, -at.y);
        ((on.z / (group::APART * 0.8)).round() as i32, on.x)
    };
    places.sort_by(|a, b| {
        let (a, b) = (to_reader(a), to_reader(b));
        a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
    });
    let mut dice = Vec::with_capacity(count);
    for (index, (part, at)) in throw.parts.iter().zip(places).enumerate() {
        let model = workshop.model(part.shape, part.marks, throw.by.paint)?;
        let variant = (number as u32)
            .wrapping_mul(0x9e37_79b9)
            .wrapping_add(index as u32 * 2_654_435);
        // Never quite straight: nobody lays dice down with a ruler.
        let askew = ((variant >> 9) % 97) as f32 / 97.0 - 0.5;
        let shown = part.marks.shown(model.body.solid(), part.result);
        let ask = Ask {
            target: upright * Quat::from_rotation_y(askew * 0.24) * shown,
            side: if (variant >> 5) & 1 == 0 { 1.0 } else { -1.0 },
            variant,
            late: group::late(index),
        };
        dice.push(Die {
            path: baylee_dice::throw::Path::new(&model.body, &ask),
            foot: Vec2::new(at.x, -at.y),
            model,
        });
    }
    // What it says at the end stands where the most it might have said does.
    let more = throw.rest.wide() > throw.rolling.wide_with("20");
    let planar = throw.parts[0].marks == baylee_dice::Marks::Planar;
    let [die, words] = need.parts(at, pixels);
    let aside = [aside[0], aside[usize::from(more)]];
    let foot = need.foot(at, pixels);
    let feet = [
        seen.under(foot + aside[0], pixels)?.origin,
        seen.under(foot + aside[1], pixels)?.origin,
    ];
    let words = Rect::from_center_size(words.center() + aside[1], words.size());
    Some(Cast {
        planar,
        flight: Flight::new(number, dice, throw.hold),
        place,
        feet,
        rolling: throw.rolling,
        rest: throw.rest,
        side: (at.x / seen.size.x).clamp(0.0, 1.0),
        covers: die.union(words),
        #[cfg(any(test, feature = "dev-control"))]
        parts: [die, words],
        clear: true,
        #[cfg(feature = "dev-control")]
        pixels,
    })
}

/// What a throw came to, in words and figures.
fn came_to(lang: Lang, what: &What, shown: usize) -> (String, String) {
    let more = cast::left_out(what, shown);
    let left_out = || {
        if more == 0 {
            String::new()
        } else {
            Phrase::DiceMore.fill(lang, &[&more.to_string()])
        }
    };
    match what {
        What::Dice(dice) if dice.count == 1 => {
            let named = baylee_dice::Shape::of_sides(dice.sides).is_some() || dice.sides == 100;
            let kind = if named {
                String::new()
            } else {
                format!("d{}", dice.sides)
            };
            (dice.sum.to_string(), kind)
        }
        What::Dice(dice) => (format!("= {}", dice.sum), left_out()),
        What::Coins(coins) if coins.count == 1 => {
            let said = if coins.wins == 1 {
                Phrase::FlipWon
            } else {
                Phrase::FlipLost
            };
            (said.text(lang).to_string(), String::new())
        }
        What::Coins(coins) => (
            Phrase::DiceCoinsWon.fill(lang, &[&coins.wins.to_string(), &coins.count.to_string()]),
            left_out(),
        ),
        What::Planar(face) => (
            String::new(),
            baylee_client_core::planeworld::face_name(*face)
                .text(lang)
                .to_owned(),
        ),
    }
}

/// Starts what is to be thrown next.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub(super) fn start(
    mut commands: Commands,
    duel: Res<Duel>,
    mut show: ResMut<Show>,
    mut workshop: Workshop,
    stage: Stage,
    things: Things,
    prefs: Res<Prefs>,
    settings: Res<ClientSettings>,
    time: Res<Time>,
) {
    if !show.scene.is_empty() || !show.busy() || !workshop.ready() {
        return;
    }
    // Asked before it is counted: one frame passes however long it takes.
    if show.waited < SETTLED {
        let dt = time.delta_secs();
        #[cfg(feature = "dev-control")]
        let dt = duel.glass.dice_delta(dt);
        show.waited += dt;
        return;
    }
    show.waited = 0.0;
    let Some(seen) = stage.seen() else {
        return;
    };
    let reader = Reader {
        duel: &duel,
        prefs: &prefs,
        lang: Lang::of(&settings.lang),
        seen: &seen,
    };
    let short = prefs.all().dice.throws == DiceThrows::Short;
    let mut throws = Vec::new();
    // The first turn is rolled for before anything a card throws.
    if show.first.roll.is_some() {
        throws = first_round(&mut show.first, &reader, short);
    } else if let Some(thrown) = show.next.take() {
        let small = seen.size.min_element() < 500.0;
        let most = if small {
            group::MOST_SMALL
        } else {
            group::MOST
        };
        let parts = cast::parts(&thrown.what, most);
        let by = reader.thrower(thrown.player, matches!(thrown.what, What::Coins(_)));
        let (what, note) = came_to(reader.lang, &thrown.what, parts.len());
        let rolling = Words {
            who: by.name.clone(),
            ..default()
        };
        let rest = Words {
            what,
            note,
            ..rolling.clone()
        };
        let hold = if short { HOLD_SHORT } else { HOLD };
        throws.push(Throw {
            parts,
            by,
            ring: None,
            rolling,
            rest,
            hold,
        });
    }
    // Everybody throws as many: only the first turn is rolled for together.
    let Some(first) = throws.first() else {
        return;
    };
    let count = first.parts.len();
    let turn = first.turn(&seen);
    let need = |wide: f32| Need::of(count, turn, Vec2::new(wide, caption::HIGH));
    let floor = (things.floor(&duel, &seen), ring::rim(&duel));
    let (places, size) = lay_out(&mut throws, &seen, floor, pixels(seen.size, count), need);
    for (throw, place) in throws.into_iter().zip(places) {
        show.numbered += 1;
        let number = show.numbered;
        let need = need(throw.wide());
        let Some(mut cast) = cast_one(number, throw, &seen, (place, size), &need, &mut workshop)
        else {
            continue;
        };
        if short {
            cast.flight.begin_at(cast.flight.still - SHORT);
        }
        cast.clear = !things.card_under(&seen.lens, cast.covers);
        let Workshop { kit, materials, .. } = &mut workshop;
        cast.flight.spawn(&mut commands, kit, materials);
        show.scene.push(cast);
    }
}

/// Where each of `throws` lies and how large they are, `radius` in size or
/// smaller: the roll for the first turn on its ring round the dial, which
/// reaches as far as `rim`, everything else near its player.
fn lay_out(
    throws: &mut [Throw],
    seen: &Seen,
    (mut floor, rim): (Floor, f32),
    radius: f32,
    need: impl Fn(f32) -> Need,
) -> (Vec<ring::Place>, f32) {
    let seats: Option<Vec<ring::Seat>> = throws
        .iter()
        .map(|throw| {
            let (way, most) = throw.ring?;
            let needs = [throw.rolling.wide_with("20"), most].map(&need);
            Some(ring::Seat { way, needs })
        })
        .collect();
    if let Some(seats) = &seats {
        let lens = &seen.lens;
        if let Some(places) = (Ring { lens, rim, seats }).places(&floor, radius) {
            return places;
        }
    }
    if let [throw] = throws
        && throw.parts[0].marks == baylee_dice::Marks::Planar
    {
        let place = |t: &Throw| super::spot::planar(&floor, &need(t.wide()), radius);
        let landing = place(throw).or_else(|| {
            // A sliver of glass can fit the two words in succession:
            // whose die it is in flight, then the face it landed on.
            throw.rolling.who = caption::shortened(std::mem::take(&mut throw.rolling.who), 80.);
            throw.rest.who.clear();
            place(throw)
        });
        let Some((at, size, offset)) = landing else {
            #[cfg(test)]
            eprintln!("no planar landing {floor:?} for {:?}", need(throw.wide()));
            return (Vec::new(), radius);
        };
        return (
            vec![ring::Place {
                at,
                aside: [offset; 2],
            }],
            size,
        );
    }
    let need = need(throws.iter().map(Throw::wide).fold(0.0, f32::max));
    let wishes: Vec<Wish> = throws.iter().map(|throw| throw.by.wish).collect();
    let (mut places, mut size) = spots(&floor, &need, &wishes, radius);
    // As on the ring: over the phase tracks before too small to be read.
    if seats.is_some() && size < radius * 0.5 {
        floor.tracks.clear();
        (places, size) = spots(&floor, &need, &wishes, radius);
    }
    let under = |at| ring::Place {
        at,
        aside: [Vec2::ZERO; 2],
    };
    (places.into_iter().map(under).collect(), size)
}

/// The dice of the next round, and what stands under each.
fn first_round(first: &mut First, reader: &Reader, short: bool) -> Vec<Throw> {
    let Some(roll) = &first.roll else {
        return Vec::new();
    };
    let Some(round) = roll.rounds.get(first.round) else {
        first.roll = None;
        return Vec::new();
    };
    let last = first.round + 1 == roll.rounds.len();
    let highest = round.iter().map(|(_, n)| *n).max().unwrap_or_default();
    let casts = round
        .iter()
        .filter_map(|(side, result)| {
            let players = &roll.sides.get(*side)?.players;
            let by = reader.thrower(*players.first()?, false);
            let names = reader.names(players);
            let rolling = Words {
                who: caption::shortened(names, NAME * players.len() as f32),
                even: true,
                ..default()
            };
            let mine = reader.me().is_some_and(|me| players.contains(&me));
            let begins = |number: u8| Words {
                who: String::new(),
                what: number.to_string(),
                note: if mine {
                    Phrase::DiceBeginsYou.text(reader.lang).to_string()
                } else {
                    Phrase::DiceBegins.fill(reader.lang, &[&rolling.who])
                },
                gilt: true,
                even: true,
            };
            let tied = |number: u8| Words {
                what: number.to_string(),
                note: Phrase::DiceTied.text(reader.lang).to_string(),
                ..rolling.clone()
            };
            let most = begins(20).wide().max(tied(20).wide());
            let rest = if last && *side == roll.begins {
                begins(*result)
            } else if !last && *result == highest {
                tied(*result)
            } else {
                Words {
                    what: result.to_string(),
                    ..rolling.clone()
                }
            };
            let hold = match (last, short) {
                (true, false) => HOLD_FIRST,
                (true, true) => HOLD,
                (false, _) => HOLD_SHORT,
            };
            let part = Part {
                shape: baylee_dice::Shape::D20,
                marks: baylee_dice::Marks::Numbers,
                result: *result,
            };
            let layout = reader.duel.layout.as_ref();
            Some(Throw {
                parts: vec![part],
                by,
                ring: layout
                    .and_then(|layout| ring::towards(layout, players))
                    .map(|way| (way, most)),
                rolling,
                rest,
                hold,
            })
        })
        .collect();
    first.round += 1;
    if last {
        first.roll = None;
    }
    casts
}

/// A card that comes to lie under resting dice sends them off: somebody may
/// want to read it.
pub(super) fn make_way(mut show: ResMut<Show>, things: Things, stage: Stage) {
    if show.scene.is_empty() {
        return;
    }
    let Some(lens) = stage.lens() else {
        return;
    };
    let hurry = show
        .scene
        .iter()
        .any(|cast| cast.clear && !cast.flight.rolling() && things.card_under(&lens, cast.covers));
    if hurry {
        for cast in &mut show.scene {
            cast.flight.hold = cast.flight.hold.min(HOLD_BUSY);
        }
    }
}

/// Lets time pass for the dice on the table, with their sounds, and takes
/// them away when they have been seen.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub(super) fn roll(
    mut commands: Commands,
    duel: Res<Duel>,
    mut show: ResMut<Show>,
    time: Res<Time>,
    prefs: Res<Prefs>,
    mut effects: Effects,
    pieces: Query<(Entity, &Piece)>,
) {
    if show.scene.is_empty() && pieces.is_empty() {
        return;
    }
    let prefs = prefs.all();
    let hurry = duel.throws.waits();
    let count: usize = show.scene.iter().map(|cast| cast.flight.dice.len()).sum();
    for cast in &mut show.scene {
        if hurry {
            cast.flight.hold = cast.flight.hold.min(HOLD_BUSY);
        }
        let speed = if cast.flight.rolling() {
            prefs.motion_speed.factor()
        } else {
            1.0
        };
        let side = cast.side;
        let dice = &cast.flight.dice;
        let coin = dice
            .first()
            .is_some_and(|die| die.model.body.solid().shape == baylee_dice::Shape::Coin);
        let dt = time.delta_secs();
        #[cfg(feature = "dev-control")]
        let dt = duel.glass.dice_delta(dt);
        cast.flight
            .step(dt * speed, prefs.reduce_motion, |die, _, contact| {
                effects.die_contact(contact, coin, (die, count), side);
            });
    }
    // Thrown together, gone together.
    if show.scene.iter().all(|cast| cast.flight.over()) {
        show.scene.clear();
    }
    let scene = &show.scene;
    flight::clear(&mut commands, &pieces, |number| {
        number < flight::PREVIEW && !scene.iter().any(|cast| cast.flight.number == number)
    });
}

/// Puts the dice and what is written under them where they are this frame.
#[allow(clippy::too_many_arguments)] // a Bevy system
pub(super) fn stand(
    mut commands: Commands,
    show: Res<Show>,
    stage: Stage,
    prefs: Res<Prefs>,
    fonts: Option<Res<UiFonts>>,
    mut materials: ResMut<Assets<baylee_dice::render::DiceMaterial>>,
    mut pieces: Pieces,
    mut captions: Captions,
) {
    if show.scene.is_empty() && captions.is_empty() {
        return;
    }
    let reduced = prefs.all().reduce_motion;
    let lens = stage.lens();
    let mut under = Vec::new();
    for cast in &show.scene {
        cast.flight
            .stand(&cast.place, reduced, &mut materials, &mut pieces);
        let foot = cast.feet[usize::from(!cast.flight.rolling())];
        let Some(at) = lens.as_ref().and_then(|lens| lens.project_world(foot)) else {
            continue;
        };
        // The words go as the dice do.
        if !cast.flight.leaving() {
            under.push(Under {
                flight: cast.flight.number,
                at,
                words: if cast.flight.rolling() {
                    cast.rolling.clone()
                } else {
                    cast.rest.clone()
                },
            });
        }
    }
    if let Some(fonts) = fonts {
        caption::write(&mut commands, &fonts, &mut captions, &under);
    }
}

/// Whether there is a table to throw on, and whether it can be seen: nothing
/// is thrown behind the cover the players come in on.
pub(super) fn on(
    phase: Res<State<DuelPhase>>,
    kit: Option<Res<super::kit::Kit>>,
    journey: Option<Res<crate::journey::Journey>>,
) -> bool {
    *phase.get() == DuelPhase::Playing
        && kit.is_some()
        && !journey.is_some_and(|journey| journey.active())
}
