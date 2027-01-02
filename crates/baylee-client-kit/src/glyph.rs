/// A controller's buttons.
pub mod pad;

/// Hourglass from the shipped Font Awesome Free cmap (until end of turn).
pub const HOURGLASS: char = '\u{f254}';
/// Clock from the same cmap: a seat's decision clock beside its plate.
pub const CLOCK: char = '\u{f017}';
/// Clock with an arrow turning back: what was before.
pub const RECENT: char = '\u{f1da}';
/// Sun: the daily challenge.
pub const SUN: char = '\u{f185}';
/// Moon: the weekly challenge.
pub const MOON: char = '\u{f186}';
/// Trophy: an activity's rankings.
pub const TROPHY: char = '\u{f091}';
/// Coins: Tower currency, distinct from the daily challenge sun.
pub const COINS: char = '\u{f51e}';
/// `chart-column` — what a pile holds, counted.
pub const CHART: char = '\u{e0e3}';
/// `chevron-left` — fewer, or back.
pub const CHEVRON_LEFT: char = '\u{f053}';
/// `chevron-right` — further.
pub const CHEVRON_RIGHT: char = '\u{f054}';
/// A list ordered by name.
pub const BY_NAME: char = '\u{f15d}';
/// Gem: an empty run-inventory socket.
pub const DIAMOND: char = '\u{f3a5}';

/// Separate the MCP profile's wire symbol from its name for rendering in the icon face.
/// The caller supplies the displayed name of an MCP seat.
#[must_use]
pub fn mcp_profile(label: &str) -> Option<(char, String)> {
    let (at, symbol, icon) = label.char_indices().find_map(|(at, symbol)| {
        let icon = match symbol {
            '◆' => DIAMOND,
            '★' => '\u{f005}',
            '●' => '\u{f111}',
            '▲' => '\u{f0d8}',
            '■' => '\u{f0c8}',
            _ => return None,
        };
        Some((at, symbol, icon))
    })?;
    let before = label[..at].trim_end();
    let after = label[at + symbol.len_utf8()..].trim_start();
    let name = if before.is_empty() || after.is_empty() {
        format!("{before}{after}")
    } else {
        format!("{before} {after}")
    };
    Some((icon, name))
}

/// A delegate's gateway disclosure or the local seat label saved with a game.
/// Account handles retain their tag here. Match before stripping that tag
/// and before shortening names. Profiles may append a symbol, a name or both.
#[must_use]
pub fn model_seat(label: &str) -> bool {
    if label.contains('#') {
        return false;
    }
    if let Some(model) = label.strip_prefix("LLM-") {
        return !model.trim().is_empty();
    }
    // A replay can use another language. The local RoomMcpSeat format in
    // every locale has this separator and seat number. Avoid loading all
    // Fluent bundles on the render thread just to recognise that marker.
    label.split_once(" · ").is_some_and(|(agent, seat)| {
        agent.contains("MCP") && seat.contains(['1', '2', '3', '4', '5', '6', '7', '8'])
    })
}

/// Read a profile icon from a game's MCP-marked roster name.
#[must_use]
pub fn mcp_roster_profile(label: &str) -> Option<(char, String)> {
    (label.contains("MCP") && model_seat(label))
        .then(|| mcp_profile(label))
        .flatten()
}

/// Arrow left: return to the previous page.
pub const ARROW_LEFT: char = '\u{f060}';
/// Arrow right: advance to the next page or start playing.
pub const ARROW_RIGHT: char = '\u{f061}';
/// Circular arrows: refresh the current activity.
pub const REFRESH: char = '\u{f2f1}';
/// Compass: discover an activity.
pub const COMPASS: char = '\u{f14e}';
/// Bug: report a problem.
pub const BUG: char = '\u{f188}';
/// Bullseye: precision improvements.
pub const BULLSEYE: char = '\u{f140}';
/// Heart (life total).
pub const HEART: char = '\u{f004}';
/// Hand (cards in hand).
pub const HAND: char = '\u{f256}';
/// Layer group (library).
pub const LIBRARY: char = '\u{f5fd}';
/// On to what comes next: a phase, or what the stack holds.
pub const FORWARD_STEP: char = '\u{f051}';
/// On and on, without being asked.
pub const FORWARD_FAST: char = '\u{f050}';
/// Dice: one of several, by chance.
pub const DICE: char = '\u{f522}';
/// Paintbrush beside a printing's illustration credit.
pub const ARTIST: char = '\u{f1fc}';
/// Skull (graveyard).
pub const SKULL: char = '\u{f54c}';
/// Ban (exile).
pub const EXILE: char = '\u{f05e}';
/// Battery half (charge counters on a permanent).
pub const CHARGE: char = '\u{f242}';
/// Bolt (energy counters / speed).
pub const ENERGY: char = '\u{f0e7}';
/// Caret down (speech-bubble tail).
pub const CARET_DOWN: char = '\u{f0d7}';
/// Expand (resize handle).
pub const EXPAND: char = '\u{f065}';
/// Crown, as the monarch's (CR 726): on the monarch's plate and
/// chip, in the candle's gold (the owner, 08.10.2026). Commander damage
/// moved to [`COMMANDER_DAMAGE`] so the crown stays unambiguous.
pub const CROWN: char = '\u{f521}';
/// Chevron up: open the question's sheet from its pill.
pub const CHEVRON_UP: char = '\u{f077}';
/// Download: the card cache filling, in the header.
pub const DOWNLOAD: char = '\u{f019}';
/// Chevron down: fold the question's sheet to its pill.
pub const CHEVRON_DOWN: char = '\u{f078}';
/// Infinity: a hand no maximum size applies to, the mark alone.
pub const INFINITY: char = '\u{f534}';
/// Half a shield: the most damage one commander has dealt a seat
/// (CR 903.10a), on its plate and chip. It wore the crown until the
/// monarch needed it.
pub const COMMANDER_DAMAGE: char = '\u{f3ed}';
/// Robot (a chair the house plays, on a player's button, #264).
pub const HOUSE: char = '\u{f544}';
/// One large spark with a small one beside it: an AI player's account and a
/// language model's chair (`aibadge`), where a person has a portrait. Our own
/// drawing (`art/baylee/ai-mark`), in a face of its own that
/// [`crate::fonts::dress_signs`] puts it in; no other face has this code.
pub const AI_MODEL: char = '\u{f8e0}';
/// Linked circles (`circle-nodes`, Font Awesome 6): an AI player that is the
/// trained net, Baylee AI (`aibadge`).
pub const AI_NET: char = '\u{e4e2}';
/// A microchip: an AI player of a kind this build does not know yet.
pub const AI_OTHER: char = '\u{f2db}';
/// A person: a search that waits for people only.
pub const PERSON: char = '\u{f007}';
/// Dragon silhouette for a creature in a table choice.
pub const CREATURE: char = '\u{f6d5}';
/// Person walking (a player who stepped away, whose chair is held).
pub const AWAY: char = '\u{f554}';
/// Times (close a panel). The text font has no U+2715, so the cross has
/// to come from here or it draws as a missing glyph.
pub const CLOSE: char = '\u{f00d}';
/// Check (a ticked box in the zone browser). Read out of the shipped
/// font's own cmap rather than looked up: a codepoint a search agrees
/// about is not the same claim as a glyph this file has.
pub const CHECK: char = '\u{f00c}';
/// Six dots: what a finger takes something along by (`grip`).
pub const GRIP: char = '\u{f58e}';
/// A list of rows, each with a block at its left: the detailed view.
///
/// The three below are the zone browser's view buttons, and they are a
/// *set* — read out of the shipped font's cmap together and rendered
/// together, because what each one has to say it says by not looking like
/// the other two. This one is the only one of the three with a column
/// down its left side, which is the thumbnail.
pub const VIEW_ROWS: char = '\u{f00b}';
/// Three fat items with a mark beside each: the large view. Fewer things,
/// bigger, and no left column — which is exactly what that view drops.
pub const VIEW_BIG: char = '\u{f03a}';
/// Four large cells: the grid. Two by two rather than the denser
/// three-by-three beside it in the font, because the tiles are cards and
/// a grid of nine would read as a spreadsheet.
pub const VIEW_GRID: char = '\u{f009}';
/// Eye: show a masked field.
pub const EYE: char = '\u{f06e}';
/// Eye with a line through it: cover it again.
pub const EYE_SLASH: char = '\u{f070}';
/// Magnifier: this box is a search box.
///
/// Read out of the shipped font's own cmap and rendered, like the view
/// buttons above it — a codepoint a search agrees about is not the same
/// claim as a glyph this file has.
pub const MAGNIFIER: char = '\u{f002}';
/// Cogwheel: open the panel that builds what this box holds.
pub const GEAR: char = '\u{f013}';
/// Minus: take one away, and the `-` in front of a filter row.
pub const MINUS: char = '\u{f068}';
/// Plus: add one.
pub const PLUS: char = '\u{f067}';
/// A backspace arrow: take the last symbol off a mana cost.
pub const BACKSPACE: char = '\u{f55a}';
/// A `?` in a circle (`circle-question` in the shipped `fa-solid-900.ttf`
/// cmap, neighbour of [`INFO`]): what a search field understands.
pub const QUESTION_CIRCLE: char = '\u{f059}';
/// An `i` in a circle: the line under a panel that qualifies it.
pub const INFO: char = '\u{f05a}';
/// A window's bottom rule: put this sheet down into the tray.
///
/// Read out of the shipped font's own cmap and rasterised before it was
/// written here, like the view buttons and the magnifier above it. It
/// draws as a single horizontal bar and nothing else, which is why it is
/// this and not [`MINUS`]: a minus sign is an arithmetic operator the
/// drawer already uses for taking one off a number, and a control that
/// means two things in one window means neither.
pub const MINIMISE: char = '\u{f2d1}';
/// A filled window with a title bar: the sheet out to the whole band.
///
/// `window-maximize`, the neighbour of [`MINIMISE`] in the same font and
/// read out of the same cmap — glyph 833 against 834, which is what says
/// the pair was drawn as a pair. Not [`EXPAND`], which is the four arrows
/// the resize corner used to wear: those say "this can be made bigger",
/// where this one says "as big as it goes", and the corner is still there
/// saying the first thing.
pub const MAXIMISE: char = '\u{f2d0}';
/// Two overlapping frames: the sheet back to the size it was.
///
/// `window-restore`, glyph 835, the third of that run. It is a separate
/// mark rather than the same button meaning both, because a control
/// offering to maximise a sheet that already fills the band is the lie
/// this file already refuses to tell with a lit tab or an unlit Confirm.
pub const RESTORE: char = '\u{f2d2}';
/// A double-headed diagonal arrow: the sheet's resize corner.
///
/// It was [`EXPAND`] there, and that mark had to go the moment the sheet
/// grew a maximise button — four corner brackets say "out to the frame",
/// which is now the button's sentence and not the corner's. This says
/// "drag me and I get bigger or smaller", which is the only thing the
/// corner does now that its hidden second job is gone.
///
/// The font ships this diagonal and not the other one, so the arrows run
/// across the corner rather than along it. Two heads pointing apart is
/// what carries the meaning; which way the line leans is not read.
pub const RESIZE: char = '\u{f424}';
/// An archive box: the zone dialog, as a door on the tray.
///
/// Deliberately not [`LIBRARY`]'s layer-group, which is the obvious
/// picture of "a pile of cards" and is taken — a seat bar draws it for
/// the library, and two identical icons on one screen meaning two things
/// is worse than a less obvious one meaning its own. What this dialog
/// shows is the cards a game has put *away*: graveyards, exile, the
/// command zone, the stack. The box is the more exact of the two.
pub const ZONES: char = '\u{f187}';
/// The game menu's burger: three equal bars.
///
/// Read out of the shipped `fa-solid-900.ttf` and rastered before it was
/// written down, as every glyph here is. The near neighbour on this
/// screen is [`VIEW_BIG`], FA's "list", which is the same three bars with
/// bullets down their left and can stand in the zone browser's head while
/// this button shows; they are distinct at the sizes both are drawn at.
pub const BARS: char = '\u{f0c9}';
/// A scroll: the game log, as a door on the tray (#262).
///
/// Read out of the shipped `fa-solid-900.ttf` and rastered beside
/// [`ZONES`] and [`BARS`] before it was written down: at the tray's size
/// it is a rolled sheet, and neither a box nor a list. FA's "book" and
/// "file-lines" were the other two candidates; a book reads as rules, a
/// page with lines as a document to open.
pub const LOG: char = '\u{f70e}';
/// Comments, two overlapping speech bubbles: the chat's door (the beta.8
/// chat window design §4.1). Verified in the shipped
/// `fa-solid-900.ttf`; one bubble (`f4ad`, `f075`) reads as a single
/// message rather than a conversation.
pub const CHAT: char = '\u{f086}';
/// Lock: a conversation's encryption sheet.
pub const LOCK: char = '\u{f023}';
/// User group: the friends drawer.
pub const FRIENDS: char = '\u{f500}';
/// Paper plane: send.
pub const SEND: char = '\u{f1d8}';
/// Shield: the block list's blockers (the glyph commander damage wears).
pub const SHIELD: char = COMMANDER_DAMAGE;
/// Ellipsis: a row's menu.
pub const MORE: char = '\u{f141}';
/// Brain: a player whose decisions another makes (CR 724.5), on the
/// control banner, a controlled chip's badge and the controlled hand's
/// label, always beside its words (a mark alone would be colour's job).
pub const CONTROL: char = '\u{f5dc}';
/// Medal: the first three places of a ranking, in gold, silver and bronze.
pub const MEDAL: char = '\u{f5a2}';
/// Stopwatch: how long a task stays open.
pub const STOPWATCH: char = '\u{f2f2}';
/// Play: an attempt started.
pub const PLAY: char = '\u{f04b}';
/// The bell: notifications.
pub const BELL: char = '\u{f0f3}';
/// The bell, struck through: nothing to notify.
pub const BELL_SLASH: char = '\u{f1f6}';
/// A person with a plus: a person joining, inviting a friend.
pub const USER_PLUS: char = '\u{f234}';
/// A person leaving.
pub const USER_MINUS: char = '\u{f503}';
/// A percent sign: a share, such as a win rate.
pub const PERCENT: char = '\u{f295}';
/// A clock turning back: everything so far, a history.
pub const HISTORY: char = '\u{f1da}';
/// A bookmark: kept for the next time.
pub const BOOKMARK: char = '\u{f02e}';
/// A chair: a table's seats, the list of tables.
pub const CHAIR: char = '\u{f6c0}';
/// Flag with a chequered field: the best finish, the turn a task was won on.
pub const FINISH: char = '\u{f11e}';
/// Calendar: a calendar with nothing on it yet.
pub const CALENDAR: char = '\u{f073}';
/// Chain links: an invite's link.
pub const LINK: char = '\u{f0c1}';
/// Two sheets: copy.
pub const COPY: char = '\u{f0c5}';
/// Waste bin: withdraw, delete.
pub const TRASH: char = '\u{f2ed}';
/// Envelope: an e-mail address, a mail sent.
pub const ENVELOPE: char = '\u{f0e0}';
/// An opening quote: a greeting in someone's words.
pub const QUOTE: char = '\u{f10d}';
/// A tag: a name only the player sees.
pub const TAG: char = '\u{f02b}';
/// A circle struck through: withdrawn.
pub const BAN: char = '\u{f05e}';
/// A wand with sparkles (`wand-magic-sparkles`): the assistant, beside the
/// builder's search and atop the Create-table form. Not a seat's mark: a
/// language model at the table wears [`AI_MODEL`].
pub const ASSIST: char = '\u{e2ca}';
/// Four arrows from a middle (`up-down-left-right`, read out of the shipped
/// `fa-solid-900.ttf` cmap): the free table's boards taken into the
/// pointer's hands, to be moved, turned and sized.
pub const MOVE: char = '\u{f0b2}';
/// An arrow turning back on itself (`rotate-left`, from the same cmap):
/// put back where it was.
pub const UNDO: char = '\u{f2ea}';
/// Three stacked sheets (`layer-group`, read out of the shipped
/// `fa-solid-900.ttf` cmap at U+F5FD): a card type the table's permanents
/// gained together, said once at its middle (report 01a280a4) — the type
/// layer (CR 613.1d) laid over all of them at once.
pub const LAYERS: char = '\u{f5fd}';

/// `f0ac` — fa-globe (Font Awesome 6 Free, solid; checked in
/// `fa-solid-900.ttf` cmap): Central among the pages an administrator runs.
pub const GLOBE: char = '\u{f0ac}';
/// Record a voice message.
pub const MICROPHONE: char = '\u{f130}';
/// Hold what is being played.
pub const PAUSE: char = '\u{f04c}';
/// It is heard.
pub const SPEAKER: char = '\u{f028}';
/// It plays without its sound.
pub const SILENCED: char = '\u{f6a9}';
/// A video, or a camera that is on.
pub const VIDEO: char = '\u{f03d}';
/// Call somebody, or take their call.
pub const PHONE: char = '\u{f095}';
/// End a call, or decline it.
pub const PHONE_END: char = '\u{f3dd}';
/// The camera is off.
pub const VIDEO_OFF: char = '\u{f4e2}';
/// The microphone is off.
pub const MICROPHONE_OFF: char = '\u{f131}';
/// Back from the whole screen to a window.
pub const COMPRESS: char = '\u{f066}';
/// Down to a bar.
pub const WINDOW_MIN: char = '\u{f2d1}';
/// Stop what is being recorded or played.
pub const STOP: char = '\u{f04d}';
/// Take a part of a picture.
pub const CROP: char = '\u{f565}';
/// Turn a picture to the right.
pub const TURN: char = '\u{f2f9}';
/// Report something to the people who run the service.
pub const FLAG: char = '\u{f024}';
/// A picture, where it cannot be drawn.
pub const IMAGE: char = '\u{f03e}';

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn models_keep_their_mark_across_profiles_and_locales() {
        use baylee_client_core::i18n::{Lang, Phrase};
        for lang in Lang::ALL {
            let label = Phrase::RoomMcpSeat.fill(lang, &["2"]);
            assert!(model_seat(&label));
            assert!(model_seat(&format!("{label} Canopy")));
            assert!(mcp_roster_profile(&format!("{label} ★ Canopy")).is_some());
        }
        assert!(model_seat("LLM-MCP-P2"));
        assert!(model_seat("LLM-MCP-P2 ★ Canopy"));
        assert!(model_seat("LLM-sonnet"));
        for name in [
            "LLM-Canopy#1234",
            "MCP ★ Canopy",
            "LLM-",
            "House AI",
            "NET-test",
        ] {
            assert!(!model_seat(name));
        }
    }
}
