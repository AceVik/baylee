//! Which format and which bans a deck is held to, and what of it the old
//! `format` and `list` can say.

use super::*;
use baylee_cardtext::ListBody;

fn list(format: &str, builtin: bool) -> RoomList {
    let mut body = ListBody::default();
    body.row.format = format.into();
    body.row.name = if builtin { format } else { "Ours" }.into();
    body.row.builtin = builtin;
    body.row.version = 1;
    RoomList::of(Uuid::now_v7(), body)
}

fn admitted(formats: &[&str]) -> RoomRules {
    let formats = formats.iter().map(|format| Admitted {
        format: (*format).into(),
        ..Admitted::default()
    });
    RoomRules {
        formats: formats.collect(),
        ..RoomRules::default()
    }
}

const SIXTY: DeckSize = DeckSize {
    main: 60,
    side: 15,
    leaders: 0,
};
const LED: DeckSize = DeckSize {
    main: 99,
    side: 0,
    leaders: 1,
};

fn format_of<'a>(rules: &'a RoomRules, declared: &'a str, size: DeckSize) -> &'a str {
    let view = View {
        rules,
        host: Some("legacy"),
        giant: false,
        sixty: false,
    };
    view.hold(declared, size).0
}

#[test]
fn a_deck_is_held_to_its_own_format_where_that_is_admitted() {
    let two = admitted(&["modern", "commander", "highlander"]);
    assert_eq!(format_of(&two, "commander", LED), "commander");
    assert_eq!(
        format_of(&two, "commander", SIXTY),
        "commander",
        "as it says"
    );
    assert_eq!(
        format_of(&two, "euhighlander", LED),
        "highlander",
        "one format with two keys"
    );
    // Any other one to the first whose sizes it has, the host's order first.
    assert_eq!(format_of(&two, "freeform", LED), "commander");
    assert_eq!(format_of(&two, "standard", SIXTY), "modern");
    let turned = admitted(&["legacy", "modern"]);
    assert_eq!(format_of(&turned, "standard", SIXTY), "legacy");
    // With no format named the host's deck names it, and a deck of none
    // leaves it to each.
    let open = RoomRules::default();
    assert_eq!(format_of(&open, "commander", LED), "legacy");
    let view = View {
        rules: &open,
        host: Some(FREEFORM),
        giant: false,
        sixty: false,
    };
    assert_eq!(view.hold("commander", LED).0, "commander");
}

#[test]
fn a_two_headed_giant_table_reads_commander_as_its_life_says() {
    let rules = admitted(&["commander", "modern"]);
    let view = |sixty| View {
        rules: &rules,
        host: None,
        giant: true,
        sixty,
    };
    assert_eq!(view(true).hold("modern", SIXTY).0, "commander");
    assert_eq!(view(false).hold("commander", LED).0, FREEFORM);
    assert_eq!(view(false).hold("modern", SIXTY).0, "modern");
}

#[test]
fn a_formats_own_bans_stand_before_the_tables() {
    let mut rules = admitted(&["modern", "legacy", "pauper"]);
    let (ours, all) = (list("legacy", false), list(FREEFORM, false));
    rules.bans = Bans::List(all.clone());
    rules.formats[1].bans = Some(Bans::List(ours.clone()));
    rules.formats[2].bans = Some(Bans::None);
    let holds = |format: &str| rules.list_for(Some(format)).map(|list| list.id);
    assert_eq!(holds("modern"), Some(all.id));
    assert_eq!(holds("legacy"), Some(ours.id));
    assert_eq!(holds("pauper"), None);
    let all_lists: Vec<_> = rules.lists().map(|list| list.id).collect();
    assert_eq!(all_lists, [ours.id, all.id]);
    assert_eq!(rules.pair().0, None, "an old client reads no format");
    assert!(rules.pair().1.is_none(), "and no list");
}

#[test]
fn a_list_and_a_format_mean_what_they_meant_and_read_back() {
    let old = RoomRules::of_pair;
    // A format alone only warns; a list has to be kept.
    let warned = old(Some("modern".into()), None);
    assert!(!warned.strict && !warned.guarded());
    assert_eq!(warned.pair().0, Some("modern"));
    let official = old(None, Some(list("modern", true)));
    assert!(official.strict && official.formats[0].official.is_some());
    assert_eq!(official.bans, Bans::Format, "it is the format's own");
    let pair = official.pair();
    assert_eq!((pair.0, pair.1.is_some()), (Some("modern"), true));
    // A list of no format takes decks of every one and says none.
    let own = old(None, Some(list(FREEFORM, false)));
    assert_eq!(own.pair().0, None);
    assert!(own.pair().1.is_some());
    for rules in [warned, official.clone(), own, RoomRules::default()] {
        assert!(rules.is_pair(), "{rules:?}");
    }
    // What they cannot say is not said by halves.
    let mut lenient = official.clone();
    lenient.strict = false;
    assert!(lenient.pair().1.is_none(), "no list turns a deck away here");
    assert!(!lenient.is_pair());
    let mut unbanned = official;
    unbanned.formats[0].official = None;
    unbanned.bans = Bans::None;
    assert_eq!(
        (unbanned.pair().0, unbanned.pair().1),
        (Some("modern"), None)
    );
    assert!(!unbanned.is_pair());
}

#[test]
fn lists_read_again_follow_only_the_choice_they_were_read_for() {
    let rules = RoomRules::of_pair(None, Some(list("modern", false)));
    let edit = |rules: &RoomRules, version: i64| {
        let mut edited = rules.clone();
        for list in edited.lists_mut() {
            let mut body = (*list.body).clone();
            body.row.version = version;
            *list = RoomList::of(list.id, body);
        }
        edited
    };
    let newer = edit(&rules, 2);
    assert!(newer != rules && newer.follows(&rules) && rules.follows(&rules));
    assert!(!rules.follows(&newer), "an older list is not written back");
    let mut lenient = newer.clone();
    lenient.strict = false;
    assert!(!lenient.follows(&rules));
    assert!(!RoomRules::default().follows(&rules));
}

#[test]
fn a_reader_learns_of_a_list_what_its_place_at_the_table_allows() {
    let mut game = LobbyGame::blank("table".into(), 1);
    game.host = Some("ada".into());
    let mut ben = crate::lobby::LobbySeat::open(0);
    ben.account_id = Some("ben".into());
    game.seats = vec![ben];
    game.rules = admitted(&["modern", "legacy"]);
    game.rules.bans = Bans::List(list(FREEFORM, false));
    game.rules.formats[0].bans = Some(Bans::Format);
    let seen = |me: &str| {
        let terms = game.table_terms(me);
        let list = terms.list.expect("the table's list");
        (list.id.is_some(), list.name, list.version)
    };
    assert_eq!(seen("ada"), (true, Some("Ours".into()), Some(1)));
    assert_eq!(seen("ben"), (false, Some("Ours".into()), Some(1)));
    assert_eq!(seen("eve"), (false, None, None), "that there is one");
    let formats = game.table_terms("eve").formats;
    assert_eq!(formats[0].bans, Some(BansFrom::Format));
    assert_eq!(formats[1].bans, None, "the table's");
}
