//! The numbers the sheet is cut from.

/// The thumbnail on a row: there to be recognised, not read. The name is
/// beside it in full and the preview a hover away. It is the tallest thing in
/// a row and so sets its height.
pub(super) const TRAY_THUMB_W: f32 = 40.0;
/// Its height, keeping the 63:88 card aspect.
pub(super) const TRAY_THUMB_H: f32 = TRAY_THUMB_W * 88.0 / 63.0;
/// The air above and below the thumbnail in a row.
pub(super) const TRAY_ROW_PAD: f32 = 7.0;
/// One row, which is the unit the whole sheet is measured in.
pub(super) const TRAY_ROW_H: f32 = TRAY_THUMB_H + 2.0 * TRAY_ROW_PAD;
/// The picture in the large list, and in a grid tile at its smallest.
///
/// **73 and not a round number**, and it is the one measurement in this file
/// that is not a taste: card art is fetched at [`ArtSize::Small`], which is
/// 146×204 *physical* pixels, so on this retina screen a 73-wide picture is
/// exactly one texel to one pixel. Past about 100 the softening is visible,
/// and the next size up costs eleven times the texture — a hundred-card
/// library at [`ArtSize::Normal`] is 133 MB against a budget of 96 on a
/// phone. So the two views that make the picture bigger stop where the
/// picture does, and neither of them asks for a different image: a row and a
/// tile are the same [`ImageKey`] drawn at three sizes.
///
/// [`ArtSize::Small`]: baylee_client_core::images::ArtSize::Small
/// [`ArtSize::Normal`]: baylee_client_core::images::ArtSize::Normal
/// [`ImageKey`]: baylee_client_core::images::ImageKey
pub(super) const TRAY_BIG_THUMB_W: f32 = 73.0;
/// Its height, the same 63:88 as every other card in this client.
pub(super) const TRAY_BIG_THUMB_H: f32 = TRAY_BIG_THUMB_W * 88.0 / 63.0;
/// The air above and below the picture in the large list.
pub(super) const TRAY_BIG_ROW_PAD: f32 = 8.0;
/// One row of the large list.
pub(super) const TRAY_BIG_ROW_H: f32 = TRAY_BIG_THUMB_H + 2.0 * TRAY_BIG_ROW_PAD;
/// The checkbox in the large list, which grows with the row.
///
/// The one column that must not get *relatively* smaller as the row grows:
/// the large list is a list a player chooses from, and a tick target that
/// shrank as everything around it doubled would be the control going the
/// wrong way.
pub(super) const TRAY_BIG_BOX: f32 = 18.0;
/// The widest a grid tile is allowed to grow.
///
/// The tiles share the width the way `seatbar`'s split rail shares the mat:
/// they grow together to this cap and the slack past it goes into the gaps,
/// never into the picture — so a tile is sharp at every width the sheet can
/// be dragged to, instead of being sharp at one of them.
pub(super) const TRAY_TILE_MAX: f32 = 100.0;
/// The air between two tiles, both ways.
pub(super) const TRAY_TILE_GAP: f32 = 10.0;
/// What a tile is wider than its picture: the focus rail on both sides, and
/// the two pixels of air that keep the picture off it.
///
/// It exists because the packing and the drawing have to agree about *which*
/// width they are sharing out. [`grid_across`] divides the measure among
/// whole tiles, so it has to be handed the whole tile — hand it the
/// picture's width instead and every full row is eight pixels per tile too
/// wide and wraps its last one onto a line of its own. Invisible with two
/// cards in a zone and certain on a graveyard, which is why it is a named
/// constant read by both halves rather than a `+ 4.0` written out at the one
/// that draws.
pub(super) const TRAY_TILE_CHROME: f32 = 2.0 * (TRAY_FOCUS + 2.0);
/// The gutter every band of the sheet keeps at its left and right.
///
/// The rows carry it themselves rather than the panel carrying it for them,
/// which is what lets a chosen row's wash run from edge to edge: a highlight
/// that stopped short of the border would read as a chip lying on the list
/// rather than as the row being chosen.
pub(super) const TRAY_SIDE: f32 = 16.0;
/// The air between two things in a row, and between two controls.
pub(super) const TRAY_GAP: f32 = 11.0;
/// The checkbox. Also the width of the gutter a row that cannot be chosen
/// leaves empty, so the names stay in one column.
pub(super) const TRAY_BOX: f32 = 15.0;
/// The rail down the left edge of the row the keyboard stands on.
///
/// Every row reserves it and only the focused one paints it, so the focus
/// moving never moves a name. Two pixels rather than one: the row already
/// ends in a one-pixel rule and a focus the same weight as a separator is a
/// separator.
pub(super) const TRAY_FOCUS: f32 = 2.0;
/// One mana pip on a row.
pub(super) const TRAY_PIP: f32 = 15.0;
/// What a cost is given: four pips and the air between them.
///
/// Four rather than the longest cost in the pool, because this is the width
/// the *sheet* is derived from and a cost longer than four pips simply pushes
/// the name's measure in. Most printed costs are three or four symbols.
pub(super) const TRAY_COST_W: f32 = 4.0 * TRAY_PIP + 3.0 * 2.0;
/// What one character of the row's prose is worth, as a fraction of its size.
///
/// The same estimate `hud::stack` budgets a stack entry's name with. It is an
/// estimate and it is allowed to be: what it sizes is a *measure*, and a name
/// a little longer than one simply takes a little of the slack beside it.
#[cfg(test)]
pub(super) const TRAY_CH: f32 = 0.52;
/// The name's size.
pub(super) const TRAY_NAME_SIZE: f32 = 12.5;
/// The type line's.
pub(super) const TRAY_TYPE_SIZE: f32 = 10.5;
/// The zone badge's.
pub(super) const TRAY_BADGE_SIZE: f32 = 9.0;
/// The zone badge: the longest zone word this client has — `Kommandozone`,
/// which sets at 70.0 px in Alegreya Sans Medium at [`TRAY_BADGE_SIZE`]
/// times [`super::UI_SCALE`] — plus its padding and border.
///
/// **Measured in the shipped face, not estimated.** [`TRAY_CH`] is a mean
/// over mixed-case English prose and holds there to within a percent; a
/// German compound of round wide letters runs 0.64 per character, and the
/// estimate cut the last three letters off every badge on the panel. It was
/// 68.8 while the face was Inter, and re-measuring on the change of face is
/// what this doc is for: a number a *font* produced has to be taken from
/// the font that is shipped, and 1.2 px of it is one clipped letter.
pub(super) const TRAY_BADGE_W: f32 = 70.0 + 12.0;
/// Thirty characters of name — `Sea Gate Loremaster` and room to spare.
#[cfg(test)]
pub(super) const TRAY_NAME_W: f32 = 30.0 * TRAY_CH * TRAY_NAME_SIZE;
/// A type line's measure, at [`TRAY_TYPE_SIZE`] times [`super::UI_SCALE`] in
/// Alegreya Sans Medium.
///
/// It was 185.1 — `Legendary Planeswalker — Aminatou`, one line measured out
/// of one card — and one card is not a measure. Against the type lines the
/// **catalog** actually prints for this pool, 185.1 clips 14 rows of 1321;
/// against the two decks at the table it was first seen on, it clipped
/// **13 of 167**, because a Commander deck is made of legends and a legend's
/// type line is the long kind: `Legendary Creature — Human Warrior Ally` sets
/// 211.2. 215.0 leaves exactly one row of those 167 over the edge
/// (`Legendary Creature — Phyrexian Human Wizard`, 239.7) and costs the panel
/// 30 px of default width, which [`baylee_client_core::browser::Placement`]
/// carries.
///
/// A *measure* rather than a fit: a longer one is clipped at its end, not
/// wrapped — see [`clipped`] for why that sentence was false for as long as
/// this constant has existed. Measured rather than estimated for the reason
/// [`TRAY_BADGE_W`] gives, and measured in **German**, because the estimate
/// and the English line agreed with each other and both disagreed with the
/// screen.
pub(super) const TRAY_TYPE_W: f32 = 215.0;
/// The narrowest name a row keeps while the type line stands beside it:
/// about twenty characters.
pub(super) const TRAY_NAME_MIN: f32 = 150.0;

/// Whether a list this wide, its gutters taken off, has room for the type
/// line beside the name.
///
/// Only the name gives way on a row, so in a narrower sheet the columns
/// beside it took all of it: at a window 1280 wide with the stack open, a
/// library was searched by type line and thumbnail alone. There the type
/// line goes under the name.
pub(super) fn type_beside(measure: f32) -> bool {
    let fixed = TRAY_FOCUS
        + TRAY_BOX
        + TRAY_THUMB_W
        + TRAY_COST_W
        + TRAY_TYPE_W
        + TRAY_BADGE_W
        + 5.0 * TRAY_GAP;
    measure >= fixed + TRAY_NAME_MIN
}

/// One whole row: its fixed furniture (the checkbox, the thumbnail, four pips
/// of cost and the zone badge), a measure for each of the two pieces of prose,
/// and the gutters and gaps between them.
#[cfg(test)]
pub(super) const TRAY_PANEL_W: f32 = 2.0 * TRAY_SIDE
    + TRAY_BOX
    + TRAY_THUMB_W
    + TRAY_NAME_W
    + TRAY_COST_W
    + TRAY_TYPE_W
    + TRAY_BADGE_W
    + 5.0 * TRAY_GAP
    + 2.0;

/// The search field, the sort key and the arrow beside it.
pub(super) const TRAY_CTRL_H: f32 = 28.0;
/// A footer button.
pub(super) const TRAY_FOOT_H: f32 = 34.0;

/// A window button in the head: square, so its mark has a centre to sit over.
pub(super) const HEAD_BTN: f32 = 28.0;

/// The gap between the two of them.
///
/// Tighter than [`TRAY_GAP`]: they are one control in two halves — both
/// change the sheet's size — and a pair set at the row's own spacing reads as
/// two unrelated buttons that happen to be adjacent.
pub(super) const HEAD_BTN_GAP: f32 = 4.0;

/// The mark in one, at the size the rest of the sheet's icons are set.
pub(super) const HEAD_BTN_PT: f32 = 12.0;
/// The box at the start of a zone tab's name.
///
/// Smaller than the list's [`TRAY_BOX`], because it stands in a 22-px chip
/// rather than beside a 56-px thumbnail, and because a box as big as the one
/// that answers the question would be claiming to be that box.
pub(super) const TRAY_TAB_BOX: f32 = 12.0;
/// The head band's own top corners: the panel's, less the border it sits in.
///
/// Derived and not chosen, so that moving [`super::SHEET_R`] moves both curves
/// together. `the_head_is_cut_concentrically_with_the_panel` is what holds it.
pub(super) const TRAY_RADIUS: f32 = 5.0;
pub(super) const TRAY_HEAD_R: f32 = TRAY_RADIUS - 1.0;
