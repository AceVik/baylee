use super::*;
use crate::{PermanentMark, PermanentMarks};
use std::collections::HashSet;

fn from_wire(number: u16) -> PermanentMarks {
    serde_json::from_str(&number.to_string()).expect("a number")
}

/// Games and clients of later builds read these numbers: none ever moves.
#[test]
fn each_mark_keeps_its_number_on_the_wire() {
    let number = |mark| serde_json::to_string(&PermanentMarks::NONE.with(mark)).unwrap();
    assert_eq!(number(PermanentMark::Monstrous), "1");
    assert_eq!(number(PermanentMark::Renowned), "2");
    assert_eq!(number(PermanentMark::Saddled), "4");
    assert_eq!(number(PermanentMark::Solved), "8");
    assert_eq!(number(PermanentMark::Harnessed), "16");
    assert_eq!(number(PermanentMark::Goaded), "32");
    assert_eq!(number(PermanentMark::Returning), "64");
    assert_eq!(
        PermanentMark::ALL,
        [
            PermanentMark::Monstrous,
            PermanentMark::Renowned,
            PermanentMark::Saddled,
            PermanentMark::Solved,
            PermanentMark::Harnessed,
            PermanentMark::Goaded,
            PermanentMark::Returning,
        ]
    );
}

/// A later build's mark is a bit without a name here: the permanent is the
/// one it would be without it, lies on the same pile, and its stream reads on.
#[test]
fn a_bit_without_a_name_tells_nothing_apart() {
    use crate::patch::{ViewReader, ViewSender};

    let solved = PermanentMarks::NONE.with(PermanentMark::Solved);
    let later = from_wire(8 | 1 << 7 | 1 << 15);
    assert_eq!(later, solved);
    assert_eq!(later.iter().collect::<Vec<_>>(), [PermanentMark::Solved]);
    assert_eq!(HashSet::from([later, solved]).len(), 1);
    assert_eq!(
        from_wire(u16::MAX),
        PermanentMark::ALL.into_iter().collect()
    );
    assert_ne!(later, PermanentMarks::NONE);

    let known = obj(7, 1);
    let mut unknown = known.clone();
    unknown.marks = from_wire(1 << 7);
    assert_eq!(unknown, known);
    assert_eq!(
        HashSet::from([unknown.summary_key(), known.summary_key()]).len(),
        1
    );

    // It is written on, or the reader would count another view than was sent.
    assert!(
        serde_json::to_string(&unknown)
            .unwrap()
            .contains("\"marks\":128")
    );
    let mut table = view(2);
    table.battlefield.push(unknown);
    let mut sender = ViewSender::default();
    let mut reader = ViewReader::default();
    for _ in 0..3 {
        assert_eq!(reader.read(&sender.next(&table)).unwrap(), Some(&table));
        table.seq += 1;
        table.seats[1].life -= 1;
    }
}
