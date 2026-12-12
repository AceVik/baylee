//! The host's mana payment setting (`baylee_engine_server::mana::read`,
//! `MANA-CLIENT-TESTPLAN.md` H5): unset or empty is the net, `off` is no
//! Mana-AI, and a value it does not know never switches the net on.

use baylee_ai::mana::Payment;
use baylee_engine_server::mana::read;

/// H5, the server half.
#[test]
fn the_setting_reads_as_the_plan_says() {
    assert_eq!(read(None), Some(Payment::Net));
    assert_eq!(read(Some("")), Some(Payment::Net));
    assert_eq!(read(Some("net")), Some(Payment::Net));
    assert_eq!(read(Some("heuristic")), Some(Payment::Heuristic));
    assert_eq!(read(Some("off")), None);
    assert_eq!(read(Some("Netz")), Some(Payment::Heuristic));
}
