//! The players: one chip per seat, in the strip at the shelf's left end
//! (#264).
//!
//! *"Put the player ettiketes there where the Manazone was above the actions
//! bar at the left side. Each player is an own button with relevant
//! informations (nice styled and with icons + Teamcolored). With hover/click
//! effect, at turn effect, has prio effect — all effects animated."* (the
//! owner, 25.09.2026). The mana pool went to the right end for it, and since
//! 08.10.2026 to each seat's plate on the table (the old owed strip (`ledge::pool`, gone since 09.12.2026) keeps only
//! what is owed).
//!
//! # Two lines (the owner, 08.10.2026)
//!
//! *"Make each player a 2-liner to gain space — line 1: name and life; line
//! 2: hand, library, graveyard, exile and other details."* So a chip is
//! narrow and two lines tall, and what it says is what the seat's plate on
//! the table says, read from the same place
//! (`client_core::seatplate::SeatPlate`): a crown before the monarch's name,
//! life opposite the portrait, the hand (and ∞ where no maximum hand
//! size applies), library, graveyard and exile on the second, then poison,
//! energy and the worst commander's damage when they are not zero. The
//! chip's [`Hint`] says all of it in words.
//!
//! # What a chip says that the plate does not
//!
//! The row is the **roster**: every seat in one place that does not move
//! with the camera, which a plate cannot be at six or eight seats where the
//! far plates are small or off the felt, and a press glides the camera to
//! that seat. The design is Fable's, keyed to the lobby's blue hour: a cool
//! ground with the shelf's warm ink on it.
//!
//! # Three edges for three states
//!
//! Whose turn it is lights an ivory line along the **top** edge, wiped in
//! from the left; who the table is waiting on breathes in the **border**; and
//! the seat the reader is shown has a bar along the **bottom**, grown from
//! the middle: the seat the camera is on, or the seat an arrangement has
//! brought across ([`framed`]). Three edges on purpose, so the three can
//! show at once on the one
//! seat that is all of them, which is most of a player's own turn.
//! [`glow_the_players`] runs all three, and a player who asked for less
//! motion gets each of them standing still at its end.
//!
//! # Two lines on the top edge, for the two states a colour must not carry
//!
//! No icons (the owner, 08.10.2026: *"remove ☀ and ⌛ entirely … thin
//! coloured lines along the top border"*). The turn is the ivory line across
//! the central 64% of the top edge, three pixels. The table waiting on the seat
//! is a teal line two pixels thin, set in from both ends, just under it —
//! the dial's two hands' own colours (`felt.wesl`'s `IVORY` and `TEAL`).
//! So the two differ by place, length and weight as well as hue, and read
//! apart without colour (DESIGN-v7 §3.6, v6 §3). Both stand on one chip at
//! once, and the plate on the table wears the same pair. They are spawned
//! with the chip and shown or hidden by [`show_the_tags`], never rebuilt:
//! priority moves several times a step. The chip's [`Hint`] says both in
//! words while they hold (`hud::hint`).
//!
//! # Narrow windows
//!
//! The row degrades by [`Tier`]: a shorter name and fewer details, never a
//! third line. Eight seats on a laptop are the middle tier; eight on a phone
//! held sideways are initials, life and hand.
//!
//! # The drawer stands clear of it
//!
//! The drawer grows out of the same edge, centred, and from three seats the
//! row reaches past where the drawer's left edge would be. It used to be read
//! over the roster; but a chip is a seat to press, during an attack
//! declaration the defender the waiting creatures go to, and the sheet, its
//! folded pill and the incoming-attack line stood over three of five chips
//! on a laptop (report 01a27b892711, 15.12.2026). So the drawer narrows,
//! still centred, until it ends clear of the row, or stands on the row's top
//! line where that would leave it too narrow (`drawer::place`, [`laid_out`]).
//!
//! # A press
//!
//! Each chip is a [`PlayerTab`], so the press goes through the one road
//! `input` already has: your own seat brings the camera home, the seat it is
//! on brings it home too, and any other glides to that seat
//! (`input::navigate_to_player`). While a question can target a player, the
//! press points at that player instead.

#[allow(clippy::wildcard_imports)] // the HUD's own vocabulary
use super::*;
use crate::hud::Hint;
use crate::participant_names::AiSign;
use crate::shellkit::phone;
use crate::ui_button::UiButton;
use baylee_client_core::aiplayers::AiKind;
use baylee_client_core::board::SeatRole;
use baylee_client_core::seatplate::{Detail, SeatPlate};
use baylee_client_core::tableview::TableFrame;
use baylee_view::SeatView;

mod plate;

/// A chip's two lines, at step L: the name and life, then the details.
const LINE_1: f32 = 18.0;
const LINE_2: f32 = 15.0;

/// A chip's padding above and below its two lines.
const CHIP_PAD_Y: f32 = 3.0;

/// A chip's height at step L: two lines and their padding, and the border.
const CHIP_H: f32 = LINE_1 + LINE_2 + 2.0 * CHIP_PAD_Y + 2.0;

/// The players' strip's height at step L: a chip and the strip's padding.
/// It grows upwards out of the shelf, which is the room a second line takes
/// from the table; the width it gives back is the owner's "gain space".
const PLAYERS_STRIP_H: f32 = CHIP_H + 6.0;

/// How tall the strips standing on the shelf reach, at the largest text
/// step: what ink pinned to the table keeps clear of
/// (`seatbar::attached::clear_of_the_hud`).
pub const STRIPS_H: f32 = PLAYERS_STRIP_H * 1.125;

/// Between two chips of one team.
const GAP_IN_TEAM: f32 = 4.0;

/// Between two teams, which is how a table without teams still reads as
/// sides: in a duel it is the only thing between the two chips.
const GAP_TEAMS: f32 = 10.0;

/// What the row leaves free at the right end for the owed strip, whether a
/// payment is open or not. Fixed rather than measured, because a row that
/// changed tier every time a window opened would be a row that fidgets; it
/// is small since the pool moved to the plates.
const OWED_RESERVE: f32 = 150.0;

/// The room kept for the owed strip in a window `window_w` wide: none below
/// a laptop's width, where the row needs every pixel and the strip may stand
/// over its last chips for the few seconds a payment is open (it is drawn
/// over them, at the tray's rung) — the seat's plate still says it all.
fn owed_reserve(window_w: f32) -> f32 {
    if window_w < 1000.0 { 0.0 } else { OWED_RESERVE }
}

/// Between an icon and its number, which are one thing.
const ICON_GAP: f32 = 2.0;

/// Between two groups of an icon and a number.
const GROUP_GAP: f32 = 4.0;

/// The name, in Bold.
const NAME_PT: f32 = 12.5;

/// The life, in Bold.
const LIFE_PT: f32 = 12.5;

/// A count on the second line, in Regular.
const NUMBER_PT: f32 = 11.0;

/// An icon beside a number, and the status mark.
const ICON_PT: f32 = 9.0;
/// The Ring's emblem, a picture that needs more room than a glyph. It is laid
/// out as one and reaches into the gaps beside it, which hold no ink.
const RING_PT: f32 = 13.0;

/// The ground a chip rests on: the lobby's blue hour, a little translucent
/// so the shelf's cloth still reads through it.
const GROUND: Color = Color::srgba(0.075, 0.115, 0.165, 0.92);

/// The ground under the pointer: the lobby button's own fill.
const GROUND_HOT: Color = Color::srgb(0.14, 0.24, 0.33);

/// The border at rest: the lobby field's high tone, quietly. A seat's plate
/// wears it too.
pub(in crate::hud) const RIM: Color = Color::srgba(0.40, 0.54, 0.62, 0.45);

/// Turn line across the top between the two sockets.
pub(in crate::hud) const TURN_H: f32 = 3.0;

/// The line under it for the seat the table waits on: thinner, and set in
/// from both ends by this share of the width.
pub(in crate::hud) const PRIORITY_H: f32 = 2.0;
const PRIORITY_INSET: f32 = 22.0;

/// The bar along the bottom of the seat the camera is on.
const CAMERA_H: f32 = 2.0;

/// The camera bar's ink: the name's own, at a little over half.
const CAMERA_INK: Color = Color::srgba(0.925, 0.890, 0.816, 0.60);

/// How long the turn's line takes to wipe in, and to fade from the seat
/// that had it.
const TURN_IN: f32 = 0.24;
const TURN_OUT: f32 = 0.12;

/// How long the camera bar takes to grow, and to fade.
const CAMERA_IN: f32 = 0.16;
const CAMERA_OUT: f32 = 0.10;

/// One breath of the border of the seat the table is waiting on.
const BREATH: f32 = 1.6;

/// How fast the breath comes and goes when the wait moves to another seat.
const WAIT_IN: f32 = 0.15;

/// How far the ground of the awaited seat leans to its colour at the top of
/// a breath.
const WAIT_GROUND: f32 = 0.10;

/// How long a changed life is lit before it is ink again.
const FLASH: f32 = 0.30;

/// Life at or under this is written in danger.
const LIFE_LOW: i32 = 5;

/// How much a chip says, which is how the row fits a narrow window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::hud) enum Tier {
    /// Name, life, and every detail.
    Full,
    /// A shorter name, life; hand, library, graveyard and the counters.
    Mid,
    /// A short name, life; hand and the counters.
    Compact,
    /// Two initials, life; the hand.
    Pip,
    /// A phone's one line: a short name, the hand, life ([`plate`]).
    Plate,
}

impl Tier {
    /// Widest first, which is the order [`Tier::fitting`] tries them in.
    const ALL: [Self; 4] = [Self::Full, Self::Mid, Self::Compact, Self::Pip];

    /// How many letters of a name it keeps.
    const fn letters(self) -> usize {
        match self {
            Self::Full => 14,
            Self::Mid => 10,
            Self::Compact | Self::Plate => 7,
            Self::Pip => 2,
        }
    }

    /// Whether a detail is drawn at this tier. Counters that threaten the
    /// seat (poison, commander damage), the Ring and the hand are drawn at
    /// every tier but the narrowest, which keeps the hand alone.
    const fn shows(self, detail: Detail) -> bool {
        match (self, detail) {
            (Self::Mid, Detail::Exile(_)) => false,
            (_, Detail::Hand { .. })
            | (Self::Full | Self::Mid, _)
            | (Self::Compact, Detail::Poison(_) | Detail::Commander(_) | Detail::Ring(_)) => true,
            (Self::Compact | Self::Pip | Self::Plate, _) => false,
        }
    }

    /// Whether a detail is drawn on `plate`'s chip: what the tier shows, and
    /// never more than six. Exile gives way to the seventh, so a seat with
    /// every counter keeps the row as short as the banner beside it needs
    /// (`the_banner_lies_on_no_seat_and_no_chip`); its plate says them all.
    fn says(self, plate: &SeatPlate, detail: Detail) -> bool {
        self.shows(detail) && (plate.details.len() <= 6 || !matches!(detail, Detail::Exile(_)))
    }

    /// The widest tier whose row fits a window `window_w` wide at text step
    /// `step`: the chips `seats` say, `sides` teams of them. The narrowest
    /// when none does.
    ///
    /// Each chip is measured from what it would say ([`chip_width`]) rather
    /// than given one width per tier: a seat carrying poison, commander
    /// damage and three-digit counts is half as wide again as a quiet one,
    /// and a row priced on the quiet one ran past the window (D20).
    pub(in crate::hud) fn fitting(
        window_w: f32,
        seats: &[SeatFacts],
        sides: usize,
        step: f32,
        lang: Lang,
    ) -> Self {
        let budget = window_w - 2.0 * EDGE - owed_reserve(window_w) - 8.0;
        let breaks = sides.saturating_sub(1);
        let inside = seats.len().saturating_sub(1).saturating_sub(breaks);
        #[allow(clippy::cast_precision_loss)] // a handful of seats
        let gaps = inside as f32 * GAP_IN_TEAM + breaks as f32 * GAP_TEAMS;
        let row = |tier: Self| {
            seats
                .iter()
                .map(|facts| chip_width(facts, tier, step, lang))
                .sum::<f32>()
                + gaps
        };
        Self::ALL
            .into_iter()
            .find(|tier| row(*tier) <= budget)
            .unwrap_or(Self::Pip)
    }
}

/// About how wide a chip saying `facts` at `tier` is drawn, at `step`: the
/// two sockets, the padding, and the wider of its two lines, measured
/// with the interface's own text estimate (`hud::text_width`). An estimate,
/// as the shelf's widths are; it errs wide, so a row it lets through fits.
fn chip_width(facts: &SeatFacts, tier: Tier, step: f32, lang: Lang) -> f32 {
    let icon = ICON_PT * step;
    let words =
        |text: &str, pt: f32, bold: bool| crate::hud::text_width(text, pt * UI_SCALE * step, bold);
    let marks = usize::from(facts.plate.monarch)
        + usize::from(facts.plate.initiative)
        + usize::from(facts.attackable)
        + usize::from(facts.name_mark(tier).is_some());
    #[allow(clippy::cast_precision_loss)] // at most four marks
    let first =
        marks as f32 * (icon + ICON_GAP + 1.0) + words(&facts.short_name(tier), NAME_PT, true);
    let team = facts
        .team_label(tier, lang)
        .map_or(0.0, |label| words(&label, NUMBER_PT, false) + GROUP_GAP);
    let second = team
        + facts
            .plate
            .details
            .iter()
            .filter(|d| tier.says(&facts.plate, **d))
            .map(|d| {
                let unlimited = matches!(
                    d,
                    Detail::Hand {
                        unlimited: true,
                        ..
                    }
                );
                icon + ICON_GAP
                    + words(&d.number(), NUMBER_PT, false)
                    + if unlimited { ICON_GAP + icon } else { 0.0 }
                    + GROUP_GAP
            })
            .sum::<f32>()
        - GROUP_GAP;
    2.0 + first.max(second) + 2.0 * (socket_size(tier, step) + gutter(tier))
}

fn gutter(tier: Tier) -> f32 {
    if matches!(tier, Tier::Full | Tier::Mid) {
        1.
    } else {
        0.
    }
}

fn socket_size(tier: Tier, step: f32) -> f32 {
    if tier == Tier::Pip {
        27.0 * step
    } else {
        CHIP_H * step - 2.0
    }
}

/// What one chip says. Compared whole, as every revision here is.
#[derive(Clone, PartialEq, Debug)]
pub(in crate::hud) struct SeatFacts {
    /// Whose chip it is.
    pub(in crate::hud) player: PlayerId,
    /// What the seat is called, as its rim calls it.
    name: String,
    portrait: Option<String>,
    /// Seat colour for the highlighted rim.
    colour: Color,
    /// The side it is on, for the gap before it.
    team: Option<u8>,
    /// A named chair takes the place of the generic team number.
    side_label: Option<Phrase>,
    /// Everything the seat's plate says.
    plate: SeatPlate,
    /// Who answers for the chair.
    role: SeatRole,
    /// What Central says of the AI player, where it said the seat is one.
    ai: Option<baylee_client_core::aiplayers::AiBadge>,
    /// The kind of AI in the seat ([`Duel::ai_mark`]), whose figure stands
    /// where a person has a portrait.
    mark: Option<AiKind>,
    /// The reader's own seat.
    own: bool,
    /// The friend named in the spectator line.
    friend_mark: Option<char>,
    /// Whose turn it is. The line on top is the glow's; this is the name's
    /// ink, which changes once a turn.
    turn: bool,
    /// Also visible while the combat sheet covers the board.
    attackable: bool,
}

impl SeatFacts {
    /// Measure precisely the same words we draw. On a full table the
    /// difference between "team 3" and "squadra 3" adds up eight times.
    fn team_label(&self, tier: Tier, lang: Lang) -> Option<String> {
        if let Some(label) = self.side_label {
            return Some(label.text(lang).to_owned());
        }
        let team = self.team?;
        Some(if tier == Tier::Pip {
            format!("T{team}")
        } else {
            Phrase::SeatSide.fill(lang, &[&team.to_string()])
        })
    }

    /// Floating mana is in the hover detail and on the battlefield. It
    /// should not remove a chip's portrait or restart a life flash.
    fn same_writing(&self, next: &Self) -> bool {
        self.player == next.player
            && self.name == next.name
            && self.portrait == next.portrait
            && self.colour == next.colour
            && self.team == next.team
            && self.side_label == next.side_label
            && self.role == next.role
            && self.ai == next.ai
            && self.mark == next.mark
            && self.own == next.own
            && self.friend_mark == next.friend_mark
            && self.turn == next.turn
            && self.attackable == next.attackable
            && self.plate.life == next.plate.life
            && self.plate.monarch == next.plate.monarch
            && self.plate.initiative == next.plate.initiative
            && self.plate.lost == next.plate.lost
            && self.plate.details == next.plate.details
    }

    fn short_name(&self, tier: Tier) -> String {
        let profile = glyph::mcp_roster_profile(&self.name);
        let (name, _) = crate::rank_art::table::name_parts(
            profile.as_ref().map_or(&self.name, |(_, name)| name),
        );
        if self.role == SeatRole::House && matches!(tier, Tier::Compact | Tier::Plate) {
            // The AI type already occupies the portrait. Spend the freed
            // space on a complete short label such as "Solide 3".
            shorten(&name, Tier::Mid)
        } else {
            shorten(&name, tier)
        }
    }

    fn portrait_mark(&self) -> char {
        if let Some((icon, _)) = glyph::mcp_roster_profile(&self.name) {
            icon
        } else if glyph::model_seat(&self.name) {
            glyph::AI_MODEL
        } else if let Some(kind) = self.mark {
            crate::aibadge::glyph(kind)
        } else if self.role == SeatRole::House {
            glyph::HOUSE
        } else {
            glyph::PERSON
        }
    }

    fn name_mark(&self, tier: Tier) -> Option<char> {
        if self.friend_mark.is_some() {
            self.friend_mark
        } else if self.lost() {
            Some(glyph::SKULL)
        } else if matches!(tier, Tier::Pip | Tier::Plate) {
            None
        } else if self.role == SeatRole::Away {
            Some(glyph::AWAY)
        } else if glyph::model_seat(&self.name) || self.mark == Some(AiKind::Model) {
            Some(glyph::AI_MODEL)
        } else {
            None
        }
    }

    fn lost(&self) -> bool {
        self.plate.lost
    }

    /// The chip's hint: the plate's words, and an AI player's badge read out.
    fn describe(&self, lang: Lang) -> String {
        let words = |name: &str| self.plate.describe(lang, name);
        let badge = self.ai.as_ref();
        self.mark.map_or_else(
            || words(&self.name),
            |kind| AiSign { kind, badge }.hint(&self.name, lang, words),
        )
    }
}

/// What the strip was last drawn from.
#[derive(Resource, Default, Clone, PartialEq, Debug)]
pub struct PlayersRevision {
    seats: Vec<SeatFacts>,
    tier: Option<Tier>,
    lang: Option<Lang>,
    /// The text step's factor, which every size here is drawn at.
    step: Option<u32>,
}

/// The retained strip.
#[derive(Component)]
pub struct PlayersStrip;

/// A seat's chip, which outlives every redraw of what is written on it:
/// the hover's warmth and the three edges' movements are on this entity.
#[derive(Component)]
#[require(crate::ui_button::Reachable)]
pub struct PlayerButton {
    /// The seat.
    pub(in crate::hud) player: PlayerId,
}

/// What is written on a chip, rebuilt whenever it changes.
#[derive(Component)]
pub struct Writing;

/// The line along the top of the seat whose turn it is.
#[derive(Component)]
pub struct TurnLine;

/// The bar along the bottom of the seat the camera is on.
#[derive(Component)]
pub struct CameraBar;

/// The crown on the monarch's chip.
#[derive(Component)]
pub struct ChipCrown {
    /// Whose chip it stands on.
    pub player: PlayerId,
}

/// The compass on the chip of the player who has the initiative.
#[derive(Component)]
pub struct ChipInitiative {
    /// Whose chip it stands on.
    pub player: PlayerId,
}

/// One of a seat's two top-edge lines: whose turn it is (ivory, longer)
/// or who the table waits for (teal, inset under it), on its chip or
/// on its plate. `/state.chips` and `/state.plates` read them.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChipTag {
    /// The seat the chip is.
    pub player: PlayerId,
    /// Which of the two.
    pub kind: TagKind,
    /// On the seat's plate on the table rather than its chip.
    pub plate: bool,
}

/// The two lines.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TagKind {
    /// The longer ivory line marks this seat's turn.
    Turn,
    /// Teal, inset: the table waits for this seat — priority, or any
    /// question it alone or with others is deciding.
    Priority,
}

impl TagKind {
    /// The name `/state.chips` prints.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Turn => "turn",
            Self::Priority => "priority",
        }
    }

    /// The words a seat's hint adds while this line shows.
    #[must_use]
    pub const fn words(self) -> Phrase {
        match self {
            Self::Turn => Phrase::PlateTurn,
            Self::Priority => Phrase::PlateWaiting,
        }
    }

    /// Whether this line shows on `player`'s chip and plate in `view`.
    #[must_use]
    pub fn shows(self, view: &baylee_view::PlayerView, player: PlayerId) -> bool {
        match self {
            Self::Turn => view.is_active(player),
            Self::Priority => view.awaiting == Some(player) || view.deciding.contains(player),
        }
    }
}

/// Shows each chip's and plate's two lines while they are true and hides
/// them after; a write only where one changed. The chip's turn line is
/// [`glow_the_players`]'s, which wipes it in and fades it out. The wait's
/// line follows the seat the table shows it waiting on, settled
/// ([`crate::hud::WaitPace`]), as the mats do: shown at every pass, it
/// blinked on two chips every time the seats passed.
pub fn show_the_tags(
    duel: Res<Duel>,
    wait: Option<Res<crate::hud::WaitPace>>,
    mut tags: Query<(&ChipTag, &mut Visibility), Without<TurnLine>>,
) {
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    for (tag, mut seen) in &mut tags {
        let shows = match tag.kind {
            TagKind::Priority => crate::hud::rail::shows_awaited(view, wait.as_deref(), tag.player),
            TagKind::Turn => tag.kind.shows(view, tag.player),
        };
        let want = if shows {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
    }
}

/// The turn line's ivory (v6 §3's *am Zug*): the dial's turn hand
/// (`dial::TURN_INK`, `felt.wesl`'s `IVORY`). The priority line is
/// `palette::ACCENT`, the dial's priority hand (`TEAL`).
pub(in crate::hud) const TURN_IVORY: Color = {
    let [r, g, b] = baylee_client_core::dial::TURN_INK;
    Color::srgb(r, g, b)
};

/// A life that has just changed, lit and easing back to its ink.
#[derive(Component)]
pub struct LifeFlash {
    from: Color,
    rest: Color,
    t: f32,
}

/// The three edges' movements, and what they move between.
#[derive(Component, Default)]
pub struct SeatGlow {
    /// The turn line: 0 absent, 1 across the whole top.
    turn: f32,
    /// The camera bar, likewise.
    camera: f32,
    /// How much of the breath is showing: 0 when the table is waiting on
    /// somebody else, 1 when it is waiting on this seat.
    wait: f32,
    /// Where in its breath the border is, in seconds.
    breath: f32,
    /// The seat's colour, for the breath.
    colour: Color,
    /// The ground at rest, which an away seat has fainter.
    ground: Color,
    /// The life the chip last wrote, so a change can be lit.
    life: Option<i32>,
}

/// Spawns the strip, once, beside the shelf.
///
/// Before the drawer and at the shelf's rung: see the module doc for why the
/// drawer stands over it. Taller than the strip it shares a node with, by
/// the second line.
pub(in crate::hud) fn spawn_players_strip(commands: &mut Commands) -> Entity {
    commands
        .spawn((
            PlayersStrip,
            crate::hud::scroll::Scrolls,
            bevy::ui::ScrollPosition::default(),
            Node {
                height: px(PLAYERS_STRIP_H),
                ..strip_node(StripSide::Left)
            },
            BackgroundColor(palette::DIALOG_LIT),
            BorderColor::all(palette::DIALOG_LINE),
            palette::elevation_upward(),
            ZIndex(Z_LEDGE),
            // Hidden until there is a table to list: a strip standing empty
            // over the lobby's last frame is a box with nothing in it.
            Visibility::Hidden,
            // The chips are the controls; the strip's padding is not.
            Pickable::IGNORE,
        ))
        .id()
}

/// The strip as bevy laid it out, in UI units (a frame old, which a strip
/// standing still does not mind): what the drawer stands clear of
/// (`drawer::place`). `None` while it is hidden or not laid out yet.
pub(in crate::hud) fn laid_out(strips: &crate::hud::stack::StripQuery) -> Option<Rect> {
    strips
        .iter()
        .filter(|(computed, _, seen)| seen.get() && computed.size().x > 0.0)
        .map(|(computed, place, _)| {
            let scale = computed.inverse_scale_factor;
            Rect::from_center_size(place.translation * scale, computed.size() * scale)
        })
        .reduce(|a, b| a.union(b))
}

/// Who sits where, as the row lists them: the reader first, then the table's
/// own order, each team together and the reader's team first.
pub(in crate::hud) fn roster(duel: &Duel, lang: Lang) -> Vec<SeatFacts> {
    let (Some(view), Some(board)) = (duel.view.as_ref(), duel.board.as_ref()) else {
        return Vec::new();
    };
    let statics = duel.display_statics();
    let team =
        |player: PlayerId| statics.and_then(|s| s.seats.iter().find(|i| i.player == player)?.team);
    let mut order: Vec<PlayerId> = board.pods.iter().map(|pod| pod.player).collect();
    if let Some(at) = order.iter().position(|p| *p == view.seat) {
        order.rotate_left(at);
    }
    if let Some(layout) = duel.settled_layout() {
        order.retain(|p| layout.slot(*p).is_some());
    }
    // Teams together, each where its first member sits — the reader's first,
    // because the reader is first. A seat on no team is a side of its own,
    // where it sits, and a stable sort keeps the table's order inside a team.
    let place: Vec<(PlayerId, usize)> = order
        .iter()
        .enumerate()
        .map(|(at, player)| {
            let side = team(*player);
            let first = side.map_or(at, |side| {
                order
                    .iter()
                    .position(|p| team(*p) == Some(side))
                    .unwrap_or(at)
            });
            (*player, first)
        })
        .collect();
    order.sort_by_key(|player| {
        place
            .iter()
            .find(|(p, _)| p == player)
            .map_or(usize::MAX, |(_, first)| *first)
    });
    order
        .into_iter()
        .filter_map(|player| {
            let seat = view.seats.iter().find(|s| s.player == player)?;
            let role = crate::hud::seatbar::role_of(duel, player);
            let mut facts = facts(duel.reader(), view, statics, seat, role, team(player), lang)?;
            facts.ai = duel.ai_badge(player).cloned();
            facts.mark = duel.ai_mark(player);
            facts.friend_mark = duel
                .watching_friend
                .as_ref()
                .is_some_and(|friend| {
                    statics.is_some_and(|s| {
                        s.seats.iter().any(|seat| {
                            seat.player == player
                                && !seat.guest
                                && !seat.is_ai
                                && baylee_client_core::social::tag_of(&seat.display_name)
                                    == Some(friend.tag.as_str())
                        })
                    })
                })
                .then_some(glyph::EYE);
            facts.attackable = crate::hud::seatbar::attackable(duel, player);
            facts.portrait = facts.portrait.filter(|_| facts.mark.is_none());
            Some(facts)
        })
        .collect()
}

/// One seat's facts.
fn facts(
    reader: Option<PlayerId>,
    view: &PlayerView,
    statics: Option<&GameStatic>,
    seat: &SeatView,
    role: SeatRole,
    team: Option<u8>,
    lang: Lang,
) -> Option<SeatFacts> {
    Some(SeatFacts {
        player: seat.player,
        name: crate::hud::seatbar::called(lang, reader, statics, seat.player, role),
        portrait: portrait_of(statics, seat.player),
        side_label: view
            .archenemy()
            .map(|t| crate::hud::seatbar::role_label(t, seat.player)),
        colour: crate::hud::seat_colour(view.seat, statics, seat.player),
        team,
        plate: SeatPlate::of(view, seat.player)?,
        role,
        ai: None,
        mark: None,
        friend_mark: None,
        own: seat.player == view.seat,
        turn: view.is_active(seat.player),
        attackable: false,
    })
}

pub(in crate::hud) fn portrait_of(
    statics: Option<&GameStatic>,
    player: PlayerId,
) -> Option<String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let identity = statics?
            .seats
            .iter()
            .find(|identity| identity.player == player)?;
        (!identity.is_ai
            && !identity.guest
            && crate::shellkit::avatar::valid_handle(&identity.display_name))
        .then(|| identity.display_name.clone())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (statics, player);
        None
    }
}

/// The text step's factor as a key a revision can compare.
fn step_key(step: f32) -> u32 {
    step.to_bits()
}

/// Fills the row, or rewrites it when what its chips say has changed.
///
/// The chips are kept by seat and only what is written on them is rebuilt,
/// so the pointer's warmth and the three edges' movements run on through a
/// life total changing under them. A different set of seats is a different
/// row, and is built again whole.
///
/// It reads the roster only when something it is drawn from could have
/// changed — the duel, the settings, the window's width — so a table at rest
/// builds no names or facts at all. The width is compared, not the window's
/// change tick: bevy's winit glue writes the window on every frame.
#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // one retained row, like the pool's
pub fn sync_players(
    mut commands: Commands,
    duel: Res<Duel>,
    fonts: Res<UiFonts>,
    settings: Res<crate::settings::ClientSettings>,
    prefs: Res<crate::prefs::Prefs>,
    windows: Query<&Window>,
    ui: Option<Res<UiScale>>,
    layout: Option<Res<LedgeLayout>>,
    mut width_seen: Local<Option<u32>>,
    mut revision: ResMut<PlayersRevision>,
    mut strip: Query<(Entity, Option<&Children>, &mut Visibility, &mut Node), With<PlayersStrip>>,
    mut buttons: Query<(&PlayerButton, &mut SeatGlow, &mut Hint, &Children)>,
    writing: Query<Entity, With<Writing>>,
) {
    let window = crate::hud::scale::window_space(&windows, ui.as_deref());
    let width = window.map(|w| w.x.to_bits());
    let resized = *width_seen != width;
    *width_seen = width;
    let moved = duel.is_changed()
        || settings.is_changed()
        || resized
        || revision.tier.is_none()
        || layout.as_ref().is_some_and(DetectChanges::is_changed);
    if !moved {
        return;
    }
    let Ok((strip, kids, mut seen, mut node)) = strip.single_mut() else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    let controls = layout.as_deref().map_or_default(|s| s.controls);
    // On a phone the chips stand in a column down the window's left edge:
    // the bar under the table is the question's, end to end.
    let column = window.is_some_and(|w| TableFrame::of(w.x, w.y) == TableFrame::Phone);
    let step = if column {
        settings.text_size.factor().clamp(1.0, plate::STEP_MOST)
    } else {
        settings
            .text_size
            .factor()
            .max((controls.hit / CHIP_H).min(1.6))
    };
    let seats = roster(&duel, lang);
    // Two plates fit beside the sheet over a finger's tray and stay down. On
    // a phone the tray itself can be wider than that sheet (a payment with a
    // sentence before it), and the plates stood on its first word.
    let margin = px(if column || seats.len() <= 2 && !controls.roomy() {
        0.
    } else {
        controls.rise()
    });
    if node.margin.bottom != margin {
        node.margin.bottom = margin;
    }
    let mut sides: Vec<Option<u8>> = Vec::new();
    for seat in &seats {
        if seat.team.is_none() || !sides.contains(&seat.team) {
            sides.push(seat.team);
        }
    }
    let window_w = window.map_or(1280.0, |w| w.x);
    let fitting = if controls.gestures && seats.len() <= 2 {
        ((window_w - controls.panel_width()) / 2.).max(0.)
    } else {
        window_w
    };
    let next = PlayersRevision {
        tier: (!seats.is_empty()).then(|| {
            if column {
                Tier::Plate
            } else {
                Tier::fitting(fitting, &seats, sides.len(), step, lang)
            }
        }),
        seats,
        lang: Some(lang),
        step: Some(step_key(step)),
    };
    let drawn: Vec<PlayerId> = kids
        .into_iter()
        .flatten()
        .filter_map(|kid| buttons.get(*kid).ok().map(|(b, _, _, _)| b.player))
        .collect();
    let wanted: Vec<PlayerId> = next.seats.iter().map(|s| s.player).collect();
    if !resized && *revision == next && drawn == wanted {
        return;
    }
    let want_seen = if wanted.is_empty() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    if *seen != want_seen {
        *seen = want_seen;
    }
    let place = column.then(|| {
        // The bar rises with the hand, and nothing lies over it.
        let floor = crate::hud::hand_drawer::bar_top(window.map_or(0., |w| w.y), &duel);
        let most = (floor - phone::TOP - COLUMN_AIR).max(phone::PLATE_H);
        plate::column(most, next.seats.len(), step)
    });
    stand(&mut node, place, PLAYERS_STRIP_H * step);
    // Never past the owed strip's room: a row the narrowest tier cannot fit
    // (eight busy seats on a phone at the largest text step) is cut at the
    // window rather than run off it; every seat is still on the table.
    let widest = px((window_w - 2.0 * EDGE - owed_reserve(window_w)).max(0.0));
    let overflow = if column {
        node.overflow
    } else {
        Overflow::scroll_x()
    };
    if node.max_width != widest || node.overflow != overflow {
        node.max_width = widest;
        node.overflow = overflow;
    }
    let tier = next.tier.unwrap_or(Tier::Full);
    let still = prefs.all().reduce_motion;
    let same_step = revision.step == next.step;
    let same_teams = revision
        .seats
        .iter()
        .map(|s| s.team)
        .eq(next.seats.iter().map(|s| s.team));
    if drawn == wanted && same_step && same_teams && revision.tier == next.tier {
        // Keep the other players' portraits and ongoing life flashes.
        for kid in kids.into_iter().flatten() {
            let Ok((button, mut glow, mut hint, children)) = buttons.get_mut(*kid) else {
                continue;
            };
            let Some(facts) = next.seats.iter().find(|s| s.player == button.player) else {
                continue;
            };
            let previous = revision.seats.iter().find(|s| s.player == button.player);
            if revision.lang == next.lang && previous.is_some_and(|s| s.same_writing(facts)) {
                if previous.is_some_and(|s| s.plate.pool != facts.plate.pool) {
                    hint.set_if_neq(Hint(facts.describe(lang)));
                }
                continue;
            }
            for child in children {
                if writing.contains(*child) {
                    commands.entity(*child).try_despawn();
                }
            }
            let flash = (!still)
                .then_some(glow.life)
                .flatten()
                .filter(|was| *was != facts.plate.life)
                .map(|was| facts.plate.life > was);
            glow.life = Some(facts.plate.life);
            glow.colour = facts.colour;
            glow.ground = ground_of(facts);
            let said = Hint(facts.describe(lang));
            if *hint != said {
                *hint = said;
            }
            let words = write(&mut commands, &fonts, facts, tier, step, lang, flash);
            crate::hud::add_child_if_alive(&mut commands, *kid, words);
        }
    } else {
        for kid in kids.into_iter().flatten() {
            commands.entity(*kid).try_despawn();
        }
        plate::ground(&mut commands, strip, column);
        let mut last_side = None;
        let row: Vec<Entity> = next
            .seats
            .iter()
            .enumerate()
            .map(|(at, facts)| {
                let gap = if at == 0 || column {
                    0.0
                } else if facts.team.is_none() || facts.team != last_side {
                    GAP_TEAMS
                } else {
                    GAP_IN_TEAM
                };
                last_side = facts.team;
                let button = spawn_button(&mut commands, &fonts, facts, gap, step, lang, tier);
                let words = write(&mut commands, &fonts, facts, tier, step, lang, None);
                commands.entity(button).add_child(words);
                button
            })
            .collect();
        crate::hud::replace_children_if_alive(&mut commands, strip, &row);
    }
    *revision = next;
}

/// The air between the column's foot and the bar under it.
const COLUMN_AIR: f32 = 2.0;

/// Stands the strip as the shelf's row, `tall`, or as a phone's column.
fn stand(node: &mut Mut<Node>, column: Option<Node>, tall: f32) {
    let want = column.map_or_else(
        || Node {
            height: px(tall),
            margin: node.margin,
            max_width: node.max_width,
            overflow: node.overflow,
            ..strip_node(StripSide::Left)
        },
        |column| Node {
            max_width: node.max_width,
            ..column
        },
    );
    if **node != want {
        **node = want;
    }
}

/// The ground a seat's chip rests on: fainter for a chair that is away.
fn ground_of(facts: &SeatFacts) -> Color {
    if facts.role == SeatRole::Away {
        GROUND.with_alpha(GROUND.alpha() * 0.65)
    } else {
        GROUND
    }
}

/// The badge over a chip whose player is controlled (CR 724.5): "Under your
/// control" over every player this seat controls, "Controlled by Ben" over
/// a player somebody else decides for, which every seat is told. Spawned
/// with the chip and hidden; [`show_the_control_badges`] writes and shows
/// it. A press on it is the chip's (`PlayerTab`), which shows the table
/// from that chair. `/state.control` reports the chairs and the line.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct ControlBadge {
    /// The seat the chip is.
    pub player: PlayerId,
}

/// A control badge's words.
#[derive(Component)]
pub struct ControlBadgeText;

/// The mark over a guest's chip: another player's, shown for good.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct GuestBadge {
    /// The seat the chip is.
    pub player: PlayerId,
}

/// The badge's height at step L.
const BADGE_H: f32 = 17.0;

/// Its words' size at step L.
const BADGE_PT: f32 = 9.5;

/// What a chip's control badge says, if anything, and its hint: decided
/// from the view and the chair the table is shown from. One short word, since
/// the chip clips what stands over it; who controls whom and by which card is
/// the hint's, and the card itself the preview's.
#[must_use]
pub fn control_badge(
    view: &baylee_view::PlayerView,
    perspective: &baylee_client_core::perspective::Perspective,
    statics: Option<&GameStatic>,
    lang: Lang,
    player: PlayerId,
) -> Option<(String, String)> {
    use crate::hud::controlbanner::with_source;
    use baylee_client_core::perspective::{ControlLine, controls};
    let name = |p| baylee_client_core::i18n::seat_name(lang, statics, p);
    if controls(view, player) {
        let words = if perspective.other() == Some(player) {
            Phrase::ControlUnderYoursShown
        } else {
            Phrase::ControlUnderYours
        };
        let line = ControlLine::DecidingFor { player };
        let hint = format!(
            "{}\n{}",
            with_source(line.text(lang, statics), line, view),
            Phrase::ControlChipHint.fill(lang, &[&name(player)]),
        );
        return Some((words.text(lang).to_string(), hint));
    }
    let line = ControlLine::of(view)?;
    let (controlled, controller) = line.pair(view.seat);
    (controlled == player && controller != view.seat).then(|| {
        let hint = if view.is_active(player) {
            Phrase::ControlTurnOf.fill(lang, &[&name(player), &name(controller)])
        } else {
            Phrase::ControlledBy.fill(lang, &[&name(controller)])
        };
        (
            Phrase::ControlUnderYours.text(lang).to_string(),
            with_source(hint, line, view),
        )
    })
}

/// A control badge and what it is written through.
type BadgeParts = (
    Entity,
    &'static ControlBadge,
    &'static mut Visibility,
    &'static mut Hint,
    &'static Children,
    Option<&'static LogLink>,
);

/// Writes and shows each chip's control badge while its player is
/// controlled, and hides it after; a write only where one changed.
pub fn show_the_control_badges(
    mut commands: Commands,
    duel: Res<Duel>,
    settings: Res<crate::settings::ClientSettings>,
    mut badges: Query<BadgeParts>,
    mut texts: Query<&mut Text, With<ControlBadgeText>>,
    mut guests: Query<(&GuestBadge, &mut Visibility), Without<ControlBadge>>,
) {
    let Some(view) = duel.view.as_ref() else {
        return;
    };
    let lang = Lang::of(&settings.lang);
    for (badge, mut seen) in &mut guests {
        let guest = badge.player != view.seat
            && duel
                .statics
                .as_ref()
                .and_then(|statics| statics.seats.iter().find(|s| s.player == badge.player))
                .is_some_and(|seat| seat.guest);
        let want = if guest {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
    }
    for (entity, badge, mut seen, mut hint, children, link) in &mut badges {
        // The pointer on it opens the card that gave the control, in its own
        // printing and finish.
        let source = baylee_client_core::perspective::control_source(view, badge.player);
        if link.and_then(|l| l.card) != source {
            match source {
                Some(card) => {
                    commands.entity(entity).try_insert((
                        LogLink {
                            card: Some(card),
                            token: None,
                        },
                        CardLens,
                    ));
                }
                None => {
                    commands.entity(entity).try_remove::<(LogLink, CardLens)>();
                }
            }
        }
        let said = control_badge(
            view,
            &duel.perspective,
            duel.told_statics(),
            lang,
            badge.player,
        );
        let want = if said.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        if *seen != want {
            *seen = want;
        }
        let Some((words, said_hint)) = said else {
            continue;
        };
        if hint.0 != said_hint {
            hint.0 = said_hint;
        }
        for child in children {
            if let Ok(mut text) = texts.get_mut(*child)
                && text.0 != words
            {
                text.0.clone_from(&words);
            }
        }
    }
}

/// A chip's control badge, hidden until [`show_the_control_badges`] has
/// something to say on it.
fn control_badge_bundle(fonts: &UiFonts, player: PlayerId, step: f32) -> impl Bundle {
    let tall = BADGE_H * step;
    (
        ControlBadge { player },
        Node {
            position_type: PositionType::Absolute,
            // Over the chip, which clips only sideways: the badge stands
            // above the strip on the table's edge, and never on a print.
            bottom: px(CHIP_H * step + 2.0),
            left: px(0),
            height: px(tall),
            padding: UiRect::horizontal(px(6)),
            column_gap: px(4),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(tall * 0.5)),
            ..default()
        },
        BackgroundColor(palette::PANEL),
        BorderColor::all(palette::CONTROL),
        palette::elevation_pill(),
        Visibility::Hidden,
        Hint(String::new()),
        children![
            (
                Text::new(glyph::CONTROL.to_string()),
                icon_tf(fonts, BADGE_PT * step),
                TextColor(palette::CONTROL),
                Pickable::IGNORE,
            ),
            (
                ControlBadgeText,
                Text::default(),
                TextLayout::no_wrap(),
                tf_bold(fonts, BADGE_PT * step),
                TextColor(palette::INK),
                Pickable::IGNORE,
            ),
        ],
    )
}

/// A chip's guest mark, hidden until [`show_the_control_badges`] reads the
/// roster. At the chip's other end, so that a control badge stands beside it.
fn guest_badge_bundle(fonts: &UiFonts, player: PlayerId, step: f32, lang: Lang) -> impl Bundle {
    use baylee_client_core::social::ChatPhrase;
    let tall = BADGE_H * step;
    (
        GuestBadge { player },
        Node {
            position_type: PositionType::Absolute,
            bottom: px(CHIP_H * step + 2.0),
            right: px(0),
            height: px(tall),
            padding: UiRect::horizontal(px(6)),
            align_items: AlignItems::Center,
            border: UiRect::all(px(1)),
            border_radius: BorderRadius::all(px(tall * 0.5)),
            ..default()
        },
        BackgroundColor(palette::PANEL),
        BorderColor::all(RIM),
        palette::elevation_pill(),
        Visibility::Hidden,
        Hint(ChatPhrase::GuestNoContact.text(lang).to_string()),
        children![(
            Text::new(ChatPhrase::GuestTag.text(lang)),
            TextLayout::no_wrap(),
            tf_bold(fonts, BADGE_PT * step),
            TextColor(palette::INK),
            Pickable::IGNORE,
        )],
    )
}

/// A seat's chip, with its edges' lights and nothing written on it yet.
fn spawn_button(
    commands: &mut Commands,
    fonts: &UiFonts,
    facts: &SeatFacts,
    gap: f32,
    step: f32,
    lang: Lang,
    tier: Tier,
) -> Entity {
    let on_a_phone = tier == Tier::Plate;
    let ground = ground_of(facts);
    let badge = commands
        .spawn(control_badge_bundle(fonts, facts.player, step))
        .id();
    let guest = commands
        .spawn(guest_badge_bundle(fonts, facts.player, step, lang))
        .id();
    let chip = commands
        .spawn((
            PlayerButton {
                player: facts.player,
            },
            // The rim's name is a tab too, so a press here is the press there.
            PlayerTab {
                player: facts.player,
            },
            Hint(facts.describe(lang)),
            HintSeat(facts.player),
            SeatGlow {
                colour: facts.colour,
                ground,
                life: Some(facts.plate.life),
                ..default()
            },
            Node {
                height: px(CHIP_H * step),
                min_width: px(0),
                margin: UiRect::left(px(gap)),
                flex_direction: FlexDirection::Row,
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::MAX,
                // Sideways only: a name that gives way is cut at the chip's
                // edge, and the control badge stands over the chip.
                overflow: Overflow::clip_x(),
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(RIM),
            crate::shellkit::surfaces::elevation_control(),
            UiButton,
            Feel::tinting_to(ground, GROUND_HOT),
            crate::ambience::FeelShadow,
            children![
                (
                    TurnLine,
                    ChipTag {
                        player: facts.player,
                        kind: TagKind::Turn,
                        plate: false,
                    },
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(0),
                        left: percent(18),
                        width: percent(0),
                        height: px(TURN_H),
                        ..default()
                    },
                    BackgroundColor(TURN_IVORY.with_alpha(0.0)),
                    Pickable::IGNORE,
                ),
                line(facts.player, TagKind::Priority, false),
                (
                    CameraBar,
                    Node {
                        position_type: PositionType::Absolute,
                        bottom: px(0),
                        left: percent(50),
                        width: percent(0),
                        height: px(CAMERA_H),
                        ..default()
                    },
                    BackgroundColor(CAMERA_INK.with_alpha(0.0)),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .id();
    commands.entity(chip).add_children(&[badge, guest]);
    if on_a_phone {
        plate::shape(commands, chip, badge, step);
        if facts.own {
            let ready = crate::hud::whose::beside_the_plate(commands, fonts, step);
            commands.entity(chip).add_child(ready);
        }
        return chip;
    }
    let size = socket_size(tier, step);
    let inset = (CHIP_H * step - 2.0 - size) * 0.5;
    crate::rank_art::table::surface(commands, chip, facts.player, size, inset);
    chip
}

/// One top-edge line, hidden until [`show_the_tags`] shows it: the turn's
/// ivory the whole width, or the wait's teal set in under it. `plate` puts
/// it on the seat's plate rather than its chip.
pub(in crate::hud) fn line(player: PlayerId, kind: TagKind, plate: bool) -> impl Bundle {
    (
        ChipTag {
            player,
            kind,
            plate,
        },
        line_node(kind),
        Visibility::Hidden,
    )
}

/// A top-edge line's own box and ink, for whatever control wears it (a
/// chip, a plate, a peek): absolute, so it takes no room from the words.
pub(in crate::hud) fn line_node(kind: TagKind) -> (Node, BackgroundColor, Pickable) {
    let (top, inset, height, ink) = match kind {
        TagKind::Turn => (0.0, 18.0, TURN_H, TURN_IVORY),
        TagKind::Priority => (TURN_H + 1.0, PRIORITY_INSET, PRIORITY_H, palette::ACCENT),
    };
    (
        Node {
            position_type: PositionType::Absolute,
            top: px(top),
            left: percent(inset),
            right: percent(inset),
            height: px(height),
            ..default()
        },
        BackgroundColor(ink),
        Pickable::IGNORE,
    )
}

/// A seat's life in Bold, red when it is low and lit for a moment when it
/// changed.
fn life(
    commands: &mut Commands,
    fonts: &UiFonts,
    facts: &SeatFacts,
    size: f32,
    ink: Color,
    flash: Option<bool>,
) -> Entity {
    let rest = if facts.plate.life <= LIFE_LOW {
        palette::DANGER
    } else {
        ink
    };
    let said = facts.plate.life.to_string();
    let life = text(commands, &fonts.bold, fonts, &said, size, rest, 0.0);
    if let Some(gain) = flash {
        let from = if gain { palette::HEAL } else { palette::DANGER };
        commands
            .entity(life)
            .insert((LifeFlash { from, rest, t: 0.0 }, TextColor(from)));
    }
    life
}

/// The seat a [`Hint`] names: the hint adds the turn's and the wait's words
/// while their lines show.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct HintSeat(pub PlayerId);

/// Portrait and life flank the two lines of identity and visible details.
///
/// `flash` lights the life for a moment: `Some(true)` for a gain, `Some(false)`
/// for a loss.
#[allow(clippy::too_many_lines)] // one chip's words, in reading order
fn write(
    commands: &mut Commands,
    fonts: &UiFonts,
    facts: &SeatFacts,
    tier: Tier,
    step: f32,
    lang: Lang,
    flash: Option<bool>,
) -> Entity {
    let away = facts.role == SeatRole::Away;
    let lost = facts.lost();
    let ink = if lost {
        palette::DEAD
    } else if away {
        palette::LEDGE_DEAD
    } else {
        palette::DIALOG_INK
    };
    let soft = if lost || away {
        ink
    } else {
        palette::LEDGE_SOFT
    };
    let name_ink = if lost || away {
        ink
    } else if facts.turn {
        palette::CANDLE
    } else if facts.own {
        palette::ACTIVE
    } else {
        ink
    };
    if tier == Tier::Plate {
        return plate::write(commands, fonts, facts, step, (name_ink, soft, ink), flash);
    }
    let size = socket_size(tier, step);
    let words = commands
        .spawn((
            Writing,
            Node {
                height: percent(100),
                min_width: px(0),
                flex_direction: if facts.own {
                    FlexDirection::Row
                } else {
                    FlexDirection::RowReverse
                },
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let column = commands
        .spawn((
            Node {
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(px(gutter(tier)), px(CHIP_PAD_Y)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let line = |commands: &mut Commands, height: f32| {
        commands
            .spawn((
                Node {
                    height: px(height * step),
                    min_width: px(0),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    };
    let first = line(commands, LINE_1);
    let mut parts = Vec::new();
    if facts.attackable {
        parts.push(icon(
            commands,
            fonts,
            glyph::BULLSEYE,
            palette::CANDLE,
            ICON_GAP,
            step,
        ));
    }
    if let Some(mark) = facts.name_mark(tier) {
        parts.push(icon(commands, fonts, mark, soft, ICON_GAP + 1.0, step));
    }
    if facts.plate.monarch {
        let crown = icon(
            commands,
            fonts,
            glyph::CROWN,
            palette::CANDLE,
            ICON_GAP,
            step,
        );
        commands.entity(crown).insert(ChipCrown {
            player: facts.player,
        });
        parts.push(crown);
    }
    if facts.plate.initiative {
        let compass = icon(
            commands,
            fonts,
            glyph::COMPASS,
            palette::CANDLE,
            ICON_GAP,
            step,
        );
        commands.entity(compass).insert(ChipInitiative {
            player: facts.player,
        });
        parts.push(compass);
    }
    let name = text(
        commands,
        &fonts.bold,
        fonts,
        &facts.short_name(tier),
        NAME_PT * step,
        name_ink,
        0.0,
    );
    // The name is what gives way in a narrow chip.
    commands
        .entity(name)
        .entry::<Node>()
        .and_modify(|mut node| {
            node.flex_shrink = 1.0;
            node.min_width = px(0);
            node.overflow = Overflow::clip_x();
        });
    parts.push(name);
    let socket = commands
        .spawn((
            Node {
                width: px(size),
                height: px(size),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    {
        if tier != Tier::Pip {
            let heart = icon(
                commands,
                fonts,
                if lost { glyph::SKULL } else { glyph::HEART },
                soft,
                0.0,
                step,
            );
            commands.entity(heart).insert((
                icon_tf(fonts, 6.0 * step),
                bevy::text::LineHeight::Px(7.0 * step),
                ChildOf(socket),
            ));
        }
        let number = crate::hud::seatbar::life_number_size(
            facts.plate.life,
            LIFE_PT * step,
            size * 0.66,
            0.0,
        );
        let life = life(commands, fonts, facts, number, ink, flash);
        commands
            .entity(life)
            .insert(bevy::text::LineHeight::Px(14.0 * step));
        commands.entity(socket).add_child(life);
    }
    commands.entity(first).add_children(&parts);
    commands.entity(column).add_child(first);
    if !lost {
        let second = line(commands, LINE_2);
        let mut parts = Vec::new();
        if let Some(label) = facts.team_label(tier, lang) {
            parts.push(text(
                commands,
                &fonts.medium,
                fonts,
                &label,
                NUMBER_PT * step,
                soft,
                GROUP_GAP,
            ));
        }
        for detail in facts
            .plate
            .details
            .iter()
            .filter(|d| tier.says(&facts.plate, **d))
        {
            let loud = if detail.dangerous() {
                palette::DANGER
            } else {
                ink
            };
            let mark = crate::hud::seatbar::attached::detail_glyph(*detail);
            parts.push(if let Some(mark) = mark {
                table_icon(
                    commands,
                    fonts,
                    mark,
                    if detail.dangerous() { loud } else { soft },
                    ICON_GAP,
                    step,
                )
            } else {
                let level = facts
                    .plate
                    .ring
                    .map_or(0, baylee_client_core::seatplate::Ring::level);
                let over = (ICON_PT - RING_PT) * step * 0.5;
                let margin = UiRect::new(px(over), px(ICON_GAP + over), px(0), px(0));
                crate::hud::ringmark::mark(
                    commands,
                    facts.player,
                    level,
                    RING_PT * step,
                    Some(margin),
                )
            });
            let unlimited = matches!(
                detail,
                Detail::Hand {
                    unlimited: true,
                    ..
                }
            );
            parts.push(text(
                commands,
                &fonts.text,
                fonts,
                &detail.number(),
                NUMBER_PT * step,
                loud,
                if unlimited { ICON_GAP } else { GROUP_GAP },
            ));
            if unlimited {
                parts.push(icon(
                    commands,
                    fonts,
                    glyph::INFINITY,
                    palette::CANDLE,
                    GROUP_GAP,
                    step,
                ));
            }
        }
        // The last gap is the padding's, not a group's.
        if let Some(last) = parts.last() {
            commands
                .entity(*last)
                .entry::<Node>()
                .and_modify(|mut node| {
                    node.margin = UiRect::ZERO;
                });
        }
        commands.entity(second).add_children(&parts);
        commands.entity(column).add_child(second);
    }
    let disc = crate::rank_art::table::portrait_socket(
        commands,
        fonts,
        facts.player,
        facts.portrait.as_deref(),
        size,
        away || lost,
        facts.portrait_mark(),
    );
    commands.entity(words).add_children(&[disc, column, socket]);
    crate::rank_art::table::portrait_frame(commands, socket, facts.player, size);

    words
}

/// A name cut to what the tier keeps: initials for the narrowest, and the
/// first letters and an ellipsis for the others.
pub(in crate::hud) fn shorten(name: &str, tier: Tier) -> String {
    // At a full table, "Solide 1" through "Solide 7" differ only by
    // their last character. Keep the seat number even on the smallest chip.
    let numbered = name
        .rsplit_once(' ')
        .filter(|(_, suffix)| matches!(suffix.as_bytes(), [b'1'..=b'8']));
    if tier == Tier::Pip {
        if let Some((prefix, number)) = numbered
            && let Some(initial) = prefix.chars().find(|c| c.is_alphanumeric())
        {
            return format!("{initial}{number}");
        }
        // A short first word is the name a player is called by ("Du",
        // "You" before the account in brackets), not two letters of it.
        if let Some(first) = name.split_whitespace().next()
            && first.chars().count() <= 3
            && first.chars().all(char::is_alphanumeric)
        {
            return first.to_string();
        }
        let initials: String = name
            .split_whitespace()
            .filter_map(|word| word.chars().find(|c| c.is_alphanumeric()))
            .take(2)
            .collect();
        return if initials.chars().count() < 2 {
            name.chars().take(2).collect()
        } else {
            initials
        };
    }
    let keep = tier.letters();
    if name.chars().count() <= keep {
        return name.to_string();
    }
    if let Some((prefix, number)) = numbered {
        let short: String = prefix.chars().take(keep - 3).collect();
        return format!("{}… {number}", short.trim_end());
    }
    let mut short: String = name.chars().take(keep - 1).collect();
    short.push('…');
    short
}

/// A Font Awesome icon, with the gap after it.
fn icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    ink: Color,
    after: f32,
    step: f32,
) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(fonts, ICON_PT * step),
            TextColor(ink),
            bevy::text::LineHeight::RelativeToFont(1.1),
            Node {
                margin: UiRect::right(px(after)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// An icon from the audited table set (the Mana font's zones and counters,
/// Font Awesome's fallbacks), with the gap after it.
fn table_icon(
    commands: &mut Commands,
    fonts: &UiFonts,
    mark: char,
    ink: Color,
    after: f32,
    step: f32,
) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            table_icon_tf(fonts, mark, ICON_PT * step),
            TextColor(ink),
            bevy::text::LineHeight::RelativeToFont(1.1),
            Node {
                margin: UiRect::right(px(after)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// A word or a number in `face`, with the gap after it.
fn text(
    commands: &mut Commands,
    face: &Handle<Font>,
    fonts: &UiFonts,
    words: &str,
    size: f32,
    ink: Color,
    after: f32,
) -> Entity {
    commands
        .spawn((
            Text::new(words.to_string()),
            TextFont {
                font: bevy::text::FontSource::Handle(face.clone()),
                ..tf(fonts, size)
            },
            TextColor(ink),
            TextLayout::linebreak(bevy::text::LineBreak::NoWrap),
            // Tight lines: two of them stand in a chip one line used to.
            bevy::text::LineHeight::RelativeToFont(1.1),
            Node {
                margin: UiRect::right(px(after)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// Whether `player`'s chip wears the bar along its bottom: the seat the
/// reader is shown.
///
/// Where the camera goes to a seat (the ring, a duel) that is the seat the
/// camera is on, which at home is the reader's own. Where an arrangement
/// brings a seat's cards across instead (`Arrangement::moves_cards`) the
/// camera never leaves home, and a bar on the reader's own chip would say
/// the one thing that cannot change: there it marks the seat that has been
/// brought across, the board facing the reader's and drawn as large. In the
/// Spotlight nothing else said which of three opponents that board was, at
/// home least of all, where no seat was ever asked for (played 12.11.2026).
/// A Turntable's side mats are on the felt too, drawn smaller and squared to
/// the reader's chair: they are not across.
pub(in crate::hud) fn framed(duel: &Duel, player: PlayerId) -> bool {
    let Some(me) = duel.view.as_ref().map(|view| view.seat) else {
        return false;
    };
    if duel.arrangement.moves_cards()
        && let Some(layout) = duel.settled_layout()
        && let Some(mine) = layout.shown(me).or_else(|| layout.local())
        && layout.slots.len() > 2
    {
        return layout.shown(player).is_some_and(|slot| {
            (slot.scale - mine.scale).abs() < 1e-3 && (slot.facing - mine.facing).cos() < -0.5
        });
    }
    let home = duel
        .settled_layout()
        .and_then(|l| l.local())
        .map_or(me, |s| s.player);
    // A phone's fight is laid as the duel of two, and home then too.
    let shown = duel.visiting.or_else(|| crate::boards::shown(duel));
    shown.unwrap_or(home) == player
}

/// Runs the three edges and the lit life (#264): the turn's line along the
/// top, the wait's breath in the border, the camera's bar along the bottom.
///
/// Each edge is a progress from 0 to 1 at its own pace in and out, drawn
/// with an ease on the way in and a fade on the way out, so a turn passing
/// from one seat to the next is one line arriving while the other leaves.
/// With `reduce_motion` every progress is at its end at once and the breath
/// stands at its full colour.
#[allow(clippy::type_complexity)] // four disjoint queries over the same colours
pub fn glow_the_players(
    time: Res<Time>,
    prefs: Res<crate::prefs::Prefs>,
    (duel, wait): (Res<Duel>, Option<Res<crate::hud::WaitPace>>),
    mut buttons: Query<
        (
            &PlayerButton,
            &mut SeatGlow,
            &mut Feel,
            &mut BackgroundColor,
            &mut BorderColor,
            &Children,
        ),
        (Without<TurnLine>, Without<CameraBar>),
    >,
    mut lines: Query<
        (&mut Node, &mut BackgroundColor),
        (With<TurnLine>, Without<PlayerButton>, Without<CameraBar>),
    >,
    mut bars: Query<
        (&mut Node, &mut BackgroundColor),
        (With<CameraBar>, Without<PlayerButton>, Without<TurnLine>),
    >,
    mut flashes: Query<(&mut LifeFlash, &mut TextColor)>,
) {
    let still = prefs.all().reduce_motion;
    let dt = time.delta_secs();
    let view = duel.view.as_ref();
    // The seat the table shows it waiting on, settled, as the mats': a
    // breath begun and dropped at every pass lit the border for a frame.
    let awaiting = view.and_then(|v| crate::hud::rail::shown_awaiting(v, wait.as_deref()));
    for (button, mut glow, mut feel, mut ground, mut border, children) in &mut buttons {
        let player = button.player;
        let turn = view.is_some_and(|v| v.is_active(player));
        let waited = awaiting == Some(player);
        let framed = framed(&duel, player);
        let turn_t = approach(glow.turn, turn, TURN_IN, TURN_OUT, dt, still);
        let camera_t = approach(glow.camera, framed, CAMERA_IN, CAMERA_OUT, dt, still);
        let wait_t = approach(glow.wait, waited, WAIT_IN, WAIT_IN, dt, still);
        let breath = if waited && !still {
            (glow.breath + dt) % BREATH
        } else {
            0.0
        };
        if (glow.turn - turn_t).abs() > f32::EPSILON
            || (glow.camera - camera_t).abs() > f32::EPSILON
            || (glow.wait - wait_t).abs() > f32::EPSILON
            || (glow.breath - breath).abs() > f32::EPSILON
        {
            glow.turn = turn_t;
            glow.camera = camera_t;
            glow.wait = wait_t;
            glow.breath = breath;
        }
        // The breath: rest border to the seat's colour and back, and the
        // ground a tenth of the way with it. Standing still, it is the
        // colour.
        let depth = if still {
            1.0
        } else {
            0.5 - 0.5 * (std::f32::consts::TAU * breath / BREATH).cos()
        };
        let lean = wait_t * if waited { depth } else { 1.0 };
        // On a phone the plate is where a player is chosen, and the way to
        // the board their cards lie on: the question's gold says which.
        let rim = if crate::boards::answers(&duel, player)
            || crate::hud::seatbar::attackable(&duel, player)
        {
            crate::hud::palette::CANDLE
        } else {
            mix(RIM, glow.colour.with_alpha(0.95), lean)
        };
        if *border != BorderColor::all(rim) {
            *border = BorderColor::all(rim);
        }
        let rest = mix(
            glow.ground,
            glow.colour.with_alpha(glow.ground.alpha()),
            WAIT_GROUND * lean,
        );
        if feel.base != rest {
            feel.base = rest;
            // `Feel` redraws the ground only while the pointer moves it; at
            // rest the breath is drawn here.
            if feel.warmth.abs() < f32::EPSILON && ground.0 != rest {
                ground.0 = rest;
            }
        }
        for child in children {
            if let Ok((mut node, mut ink)) = lines.get_mut(*child) {
                // In: a wipe from the left, at full ink. Out: the whole line
                // fading where it stands.
                let (width, alpha) = if turn {
                    (ease_out_cubic(glow.turn), 1.0)
                } else {
                    (1.0, glow.turn)
                };
                let want = percent(64.0 * width);
                if node.width != want {
                    node.width = want;
                }
                let want = TURN_IVORY.with_alpha(alpha);
                if ink.0 != want {
                    ink.0 = want;
                }
            }
            if let Ok((mut node, mut ink)) = bars.get_mut(*child) {
                // In: grown from the middle. Out: faded.
                let (width, alpha) = if framed {
                    (ease_out_cubic(glow.camera), CAMERA_INK.alpha())
                } else {
                    (1.0, CAMERA_INK.alpha() * glow.camera)
                };
                let want = (percent(60.0 * width), percent(50.0 - 30.0 * width));
                if (node.width, node.left) != want {
                    (node.width, node.left) = want;
                }
                let want = CAMERA_INK.with_alpha(alpha);
                if ink.0 != want {
                    ink.0 = want;
                }
            }
        }
    }
    for (mut flash, mut ink) in &mut flashes {
        if flash.t >= 1.0 {
            continue;
        }
        flash.t = if still {
            1.0
        } else {
            (flash.t + dt / FLASH).min(1.0)
        };
        // Ease-out-quad: most of the way back early, the last of it slow.
        let back = 1.0 - (1.0 - flash.t) * (1.0 - flash.t);
        ink.0 = mix(flash.from, flash.rest, back);
    }
}

/// One step of a progress toward `on`: `rise` seconds from 0 to 1, `fall`
/// seconds back.
fn approach(t: f32, on: bool, rise: f32, fall: f32, dt: f32, still: bool) -> f32 {
    let target = if on { 1.0 } else { 0.0 };
    if still {
        return target;
    }
    if on {
        (t + dt / rise).min(1.0)
    } else {
        (t - dt / fall).max(0.0)
    }
}

/// The ease the line and the bar arrive on.
fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t).powi(3)
}

// `a` to `b` by `t`, in all four channels.
use crate::ambience::blend as mix;

#[cfg(test)]
mod tests;
