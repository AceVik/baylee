//! Several decks for one chair (`docs/protocol/chairs.md` §"Several decks
//! for an AI's chair"): what the gateway and a client's own host do alike.
//! No wire type is here; the two routes are the gateway's.

/// How many decks one chair's set may hold.
pub const MAX: usize = 12;

/// How long a set's line may grow before the rest is counted, in characters.
const LINE_CHARS: usize = 60;

/// A set's names as one line, for a table that shows one deck name a chair:
/// as many as fit, then how many more.
pub fn line<'a>(names: impl ExactSizeIterator<Item = &'a str>) -> String {
    let count = names.len();
    let mut line = String::new();
    for (at, name) in names.enumerate() {
        let longer = line.chars().count() + 3 + name.chars().count();
        if at > 0 && longer > LINE_CHARS {
            return format!("{line} +{}", count - at);
        }
        if at > 0 {
            line.push_str(" / ");
        }
        line.push_str(name);
    }
    line
}

/// An even index below `count`, from `draw`'s random numbers. 0 for a
/// `count` of 0. Never given a game's seed: a record's seed must say nothing
/// about which deck was drawn.
pub fn even_index(count: usize, mut draw: impl FnMut() -> u64) -> usize {
    let count = count as u64;
    if count < 2 {
        return 0;
    }
    // What is left over past the last whole multiple of `count` would favour
    // the first few answers; such a number is thrown away and drawn again.
    let fair = u64::MAX - u64::MAX % count;
    loop {
        let drawn = draw();
        if drawn < fair {
            return usize::try_from(drawn % count).unwrap_or(0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_names_what_fits_and_counts_the_rest() {
        assert_eq!(line(["Elves"].into_iter()), "Elves");
        assert_eq!(line(["Elves", "Goblins"].into_iter()), "Elves / Goblins");
        let long = "A deck with quite a long name";
        assert_eq!(
            line([long, long, long, long].into_iter()),
            format!("{long} +3")
        );
        // The first name is never cut away, however long it is.
        let endless = "x".repeat(200);
        assert_eq!(
            line([endless.as_str(), "y"].into_iter()),
            format!("{endless} +1")
        );
    }

    #[test]
    fn an_even_index_throws_away_what_would_favour_the_first() {
        // u64::MAX % 3 is 0, so the last number of all is the one too many.
        let mut drawn = [u64::MAX, 5].into_iter();
        assert_eq!(even_index(3, || drawn.next().expect("a number")), 2);
        assert_eq!(even_index(3, || 3), 0);
        assert_eq!(even_index(1, || panic!("one deck needs no draw")), 0);
        assert_eq!(even_index(0, || panic!("no deck needs no draw")), 0);
    }
}
