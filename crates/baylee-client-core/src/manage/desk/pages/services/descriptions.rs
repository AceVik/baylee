//! The gateway's parts also appear in its console. The wire carries those
//! sentences, so recognise known ones and keep new diagnostics intact.

use crate::i18n::{Lang, Phrase};

pub(super) fn source(lang: Lang, text: &str) -> String {
    let phrase = match text {
        "a gateway token" => Phrase::ManageSourceToken,
        "beside the gateway" => Phrase::ManageSourceLocal,
        "your proxy" => Phrase::ManageSourceProxy,
        "chosen in the console" => Phrase::ManageSourceConsole,
        "nobody chose" => Phrase::ManageSourceDefault,
        "the database" => Phrase::ManageSourceDatabase,
        _ => {
            if let Some(version) = text.strip_prefix("version ") {
                return format!("{} {version}", Phrase::ManageBuild.text(lang));
            }
            return template(
                lang,
                text,
                &[
                    ("release ", "", Phrase::ManageSourceRelease),
                    ("engine ", "", Phrase::ManageSourceEngine),
                    ("run by you (", " is set)", Phrase::ManageSourceOwner),
                ],
            );
        }
    };
    phrase.text(lang).to_owned()
}

fn template(lang: Lang, text: &str, forms: &[(&str, &str, Phrase)]) -> String {
    for (before, after, phrase) in forms {
        if let Some(value) = text
            .strip_prefix(before)
            .and_then(|v| v.strip_suffix(after))
            && !value.is_empty()
            && !value.contains(char::is_whitespace)
        {
            return phrase.fill(lang, &[value]);
        }
    }
    text.to_owned()
}

pub(super) fn reason(lang: Lang, text: &str) -> String {
    if let Some(file) = text.strip_prefix("for Baylee accounts and ranked: register your gateway on baylee.app and put its token into ") {
        let file = file.strip_prefix("a file named by ").unwrap_or(file);
        return Phrase::ManagePartRegister.fill(lang, &[file]);
    }
    let phrase = match text {
        "guests" => Phrase::ManageGuests,
        "Baylee accounts" => Phrase::ManageAccessAccounts,
        "guests and Baylee accounts" => Phrase::ManageAccessBoth,
        "guests; once it is linked to Baylee Central, Baylee accounts instead" => {
            Phrase::ManageAccessDefault
        }
        "nobody: it takes Baylee accounts and is not linked to Baylee Central" => {
            Phrase::ManageAccessNone
        }
        "players with a Baylee account cannot come in yet" => Phrase::ManageDoorShut,
        "not everybody with a Baylee account may come in" => Phrase::ManageDoorNotAll,
        "it is not connected, so no game can start" => Phrase::ManagePartDisconnected,
        "start the gateway again" => Phrase::ManagePartStartAgain,
        "it cannot be read, so decks are not checked" => Phrase::ManagePartUnreadable,
        "it is being filled in the background" => Phrase::ManageCardTableFills,
        "link this gateway to Baylee Central first" => Phrase::ManagePartLink,
        "no new game starts while a deploy is under way" => Phrase::ManagePartDeploy,
        "no new game starts during the maintenance an administrator ordered" => {
            Phrase::ManagePartMaintenance
        }
        "it waits for the card table" => Phrase::ManagePartWaitCards,
        "no agent with the engine is connected" => Phrase::ManagePartNoAgent,
        "this is the newest release" => Phrase::ManageNothingNewer,
        "others reach this gateway once an HTTPS address of yours leads to it, or on your own network with BAYLEE_BIND=0.0.0.0" => {
            Phrase::ManagePartLocalOnly
        }
        "matches run on this gateway alone: only an unchanged release has a second host" => {
            Phrase::ManagePartAlone
        }
        "the last match ran on this gateway alone: no other one had the same version and room" => {
            Phrase::ManagePartLastAlone
        }
        "a newer release is installed first, as soon as the games it would end are over" => {
            Phrase::ManagePartInstallFirst
        }
        _ => {
            return template(
                lang,
                text,
                &[
                    ("leave ", " unset", Phrase::ManagePartUnset),
                    (
                        "it is registered at ",
                        ", which nobody outside your network reaches: register a public HTTPS address",
                        Phrase::ManagePartPublic,
                    ),
                    (
                        "it waits for the signed package of release ",
                        "",
                        Phrase::ManagePartSigned,
                    ),
                    (
                        "version ",
                        " is out: until it is installed, gateways on it cannot share a match with this one",
                        Phrase::ManagePartMatchVersion,
                    ),
                    (
                        "",
                        " is out; it is held back by an administrator",
                        Phrase::ManageWantUpdateHeld,
                    ),
                    ("", " is being fetched", Phrase::ManagePartFetching),
                    (
                        "release ",
                        " is here and checked",
                        Phrase::ManagePartFetched,
                    ),
                    ("release ", " was installed", Phrase::ManageUpdatedTo),
                ],
            );
        }
    };
    phrase.text(lang).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_text_keeps_versions_and_unknown_diagnostics() {
        assert_eq!(source(Lang::De, "a gateway token"), "Gateway-Token");
        assert_eq!(reason(Lang::De, "guests"), "Gäste");
        for lang in [Lang::De, Lang::Ru] {
            let held = reason(lang, "0.5.3 is out; it is held back by an administrator");
            assert!(held.contains("0.5.3") && !held.contains("held back"));
            let local = reason(
                lang,
                "it is registered at local.invalid, which nobody outside your network reaches: register a public HTTPS address",
            );
            assert!(local.contains("local.invalid") && !local.contains("nobody"));
            assert_eq!(reason(lang, "unknown reason 42"), "unknown reason 42");
            assert_eq!(source(lang, "BAYLEE_AUTH_MODE"), "BAYLEE_AUTH_MODE");
        }
    }
}
