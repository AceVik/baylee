//! What the pointer had made of a row, handed to the row that replaces it.

#[allow(clippy::wildcard_imports)] // the dialog's own vocabulary
use super::*;

/// The rows standing, with what the pointer has made of each.
pub type TrayRows<'w, 's> = Query<
    'w,
    's,
    (
        &'static TrayCard,
        &'static crate::ambience::Feel,
        Option<&'static bevy::picking::hover::PickingInteraction>,
    ),
>;

/// What [`sync_tray`] reads beside its rows: whether the `?` syntax sheet is
/// open, whether a finger, a mouse or a controller points, what is dragged, the
/// pictures of the piles, what the player saw of them and what the assistant
/// may be asked.
pub type TrayAside<'w> = (
    Option<Res<'w, TraySyntax>>,
    Option<Res<'w, crate::shellkit::InputClass>>,
    Option<Res<'w, triggers::drag::TriggerDrag>>,
    Option<Res<'w, crate::shellkit::hands::Hands>>,
    Option<ResMut<'w, ZonePictures>>,
    Option<Res<'w, PilesSeen>>,
    Option<Res<'w, crate::zonehelp::ZoneHelp>>,
);

/// What the pointer had made of each row when [`sync_tray`] last tore the
/// rows down: its warmth and its picking state, by object.
#[derive(Resource, Default)]
pub struct TrayCarry(
    pub(super)  Vec<(
        ObjectId,
        f32,
        Option<bevy::picking::hover::PickingInteraction>,
    )>,
);

/// Hands each new row what the pointer had made of the row it replaces.
///
/// The dialog's flicker while choosing (report 11): every tick rebuilds the
/// rows, a row torn down and written again comes back with a fresh [`Feel`]
/// at `warmth: 0` and no picking state, and picking needs a frame to find the
/// new entity under the pointer — so the row just clicked went dark and lit
/// up again, and a tile shrank and grew back, on every click. Before
/// `ambience::feel`, which then paints the row from the warmth it carried.
pub fn carry_the_rows(
    mut commands: Commands,
    mut carry: ResMut<TrayCarry>,
    mut fresh: Query<(Entity, &TrayCard, &mut crate::ambience::Feel), Added<TrayCard>>,
) {
    if carry.0.is_empty() {
        return;
    }
    for (entity, card, mut feel) in &mut fresh {
        let Some(&(_, warmth, held)) = carry.0.iter().find(|(id, ..)| *id == card.object) else {
            continue;
        };
        feel.warmth = warmth;
        if let Some(held) = held {
            commands.entity(entity).try_insert(held);
        }
    }
    carry.0.clear();
}
