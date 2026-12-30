//! The positional base view predates table facts. Carry them alongside the
//! view on the desktop pipe just as a full seat frame does on the network.
use baylee_view::PlayerView;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub(super) fn serialize<S: Serializer>(view: &PlayerView, out: S) -> Result<S::Ok, S::Error> {
    if out.is_human_readable() {
        return view.serialize(out);
    }
    (view, view.table, view.my_role).serialize(out)
}

pub(super) fn deserialize<'de, D: Deserializer<'de>>(
    input: D,
) -> Result<Box<PlayerView>, D::Error> {
    if input.is_human_readable() {
        return Deserialize::deserialize(input);
    }
    let (mut view, table, role) = <(Box<PlayerView>, _, _)>::deserialize(input)?;
    view.table = table;
    view.my_role = role;
    Ok(view)
}
