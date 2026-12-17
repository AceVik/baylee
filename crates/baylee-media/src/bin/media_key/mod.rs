//! The only persistent local output is the public verification key.
mod github;
mod pasteboard;
mod public;
mod tty;

use ed25519_dalek::SigningKey;
use std::{io::IsTerminal, path::Path, process::ExitCode};
use zeroize::Zeroizing;

type Result<T> = std::result::Result<T, &'static str>;
type Hex = [u8; 64];
const INVALID: &str = "Erwartet werden genau 64 kleine Hexadezimalzeichen.";
const WRONG: &str = "Die Sicherung passt nicht zum öffentlichen Schlüssel. Kein Upload.";

fn encode(bytes: &[u8; 32]) -> Zeroizing<Hex> {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = Zeroizing::new([0; 64]);
    for (pair, &byte) in text.as_chunks_mut::<2>().0.iter_mut().zip(bytes) {
        pair[0] = DIGITS[usize::from(byte >> 4)];
        pair[1] = DIGITS[usize::from(byte & 15)];
    }
    text
}

fn decode(text: &Hex) -> Result<Zeroizing<[u8; 32]>> {
    fn digit(byte: u8) -> Result<u8> {
        match byte {
            b'0'..=b'9' => Ok(byte - b'0'),
            b'a'..=b'f' => Ok(byte - b'a' + 10),
            _ => Err(INVALID),
        }
    }
    let mut seed = Zeroizing::new([0; 32]);
    for (out, pair) in seed.iter_mut().zip(text.as_chunks::<2>().0) {
        *out = digit(pair[0])? * 16 + digit(pair[1])?;
    }
    Ok(seed)
}

fn verification_key(seed: &[u8; 32]) -> Hex {
    *encode(&SigningKey::from_bytes(seed).verifying_key().to_bytes())
}

fn show_public(key: &Hex) -> Result<()> {
    let public = std::str::from_utf8(key).map_err(|_| INVALID)?;
    eprintln!("\nÖffentlicher Medienschlüssel (Public Key)\n{public}\n");
    Ok(())
}

fn accepted(answer: &[u8], upload: bool) -> bool {
    (!upload && answer.is_empty()) || answer == b"JA"
}

fn confirm(prompt: &str, upload: bool) -> Result<()> {
    loop {
        let (answer, len) = tty::read(prompt, 300)?;
        if accepted(&answer[..len], upload) {
            return Ok(());
        }
        eprintln!("Keine Änderung. Bitte erneut versuchen oder mit Ctrl+C abbrechen.");
    }
}

fn generate() -> Result<Hex> {
    eprintln!(
        "Öffne in Bitwarden einen neuen Eintrag für den Baylee-Medienschlüssel.\n\
         Die Zwischenablage wird überschrieben. Du hast 90 Sekunden zum Speichern.\n\
         Das Terminal bis zur Bestätigung offen lassen. Abbruch mit Ctrl+C.\n\
         Andere lokale Apps können ihn trotz Vertraulichkeitsmarkierung lesen.\n\
         Pausiere Zwischenablage-Manager und Bildschirmfreigaben vorher."
    );
    confirm(
        "1/3  Enter erzeugt das Schlüsselpaar und kopiert den privaten Schlüssel.",
        false,
    )?;
    let mut seed = Zeroizing::new([0; 32]);
    getrandom::fill(&mut seed[..]).map_err(|_| "Die Systemzufallsquelle ist nicht verfügbar.")?;
    let key = verification_key(&seed);
    pasteboard::with_seed(&encode(&seed), || {
        show_public(&key)?;
        eprintln!(
            "✓ Der PRIVATE Schlüssel liegt jetzt für 90 Sekunden in der Zwischenablage.\n\
             Öffentlichen Schlüssel erst später kopieren, sonst wird der private überschrieben.\n\
             In Bitwarden mit ⌘V ins neue Passwortfeld einfügen und speichern."
        );
        let (_, len) = tty::read(
            "2/3  Erst NACH dem Speichern hier Enter drücken. Das leert die Zwischenablage.",
            90,
        )?;
        if len == 0 {
            Ok(())
        } else {
            Err("Unerwartete Eingabe. Vorgang abgebrochen.")
        }
    })?;
    Ok(key)
}

fn prove_backup(key: &Hex, proof: &Hex) -> Result<()> {
    let restored = decode(proof)?;
    if verification_key(&restored) == *key {
        Ok(())
    } else {
        Err(WRONG)
    }
}

fn disable_core_dumps() -> Result<()> {
    let limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: lower only our own soft and hard core dump limits. The two
    // fields are initialized, and the OS copies them during the call.
    if unsafe { libc::setrlimit(libc::RLIMIT_CORE, &raw const limit) } != 0 {
        return Err("Speicherabbilder ließen sich nicht deaktivieren.");
    }
    Ok(())
}

pub(super) fn run() -> ExitCode {
    if std::env::args_os().len() != 1
        || !std::io::stdin().is_terminal()
        || !std::io::stdout().is_terminal()
        || !std::io::stderr().is_terminal()
        || [
            "SSH_CONNECTION",
            "SSH_TTY",
            "CODEX_THREAD_ID",
            "CODEX_SANDBOX",
        ]
        .iter()
        .any(|k| std::env::var_os(k).is_some())
    {
        eprintln!("Bitte ohne Argumente in einem selbst geöffneten lokalen Terminal ausführen.");
        return ExitCode::FAILURE;
    }
    let result = if let Err(message) = enroll() {
        eprintln!("\n{message}");
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    };
    // Let the operator read the result even if the terminal closes when
    // this process exits. No seed or pasteboard guard survives this point.
    let _ = tty::read("Enter schließt dieses Fenster.", 300);
    result
}

fn enroll() -> Result<()> {
    disable_core_dumps()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let _lock = public::lock(root)?;
    let gh = github::Github::local()?;
    gh.ensure_vacant()?;
    let path = root.join("media-public.hex");
    eprintln!(
        "Baylee • Mediensignatur für AceVik/baylee, GitHub-Umgebung media.\n\
         Alle Eingaben bleiben unsichtbar. Abbruch mit Ctrl+C."
    );
    let key = if let Some(key) = public::read(&path)? {
        eprintln!("Der öffentliche Schlüssel existiert bereits. Wiederaufnahme aus Bitwarden.");
        show_public(&key)?;
        key
    } else {
        generate()?
    };
    // The original seed and its text have gone out of scope. Only an
    // operator-supplied backup matching the trust anchor may be uploaded.
    let proof = loop {
        let (proof, len) = tty::read(
            "3/3  Privaten Medienschlüssel aus Bitwarden kopieren, hier verdeckt einfügen und Enter drücken.",
            180,
        )?;
        if len != 64 {
            eprintln!("{INVALID}");
        } else if let Err(message) = prove_backup(&key, &proof) {
            eprintln!("{message}");
        } else {
            break proof;
        }
    };
    confirm(
        "Sicherung geprüft. Als BAYLEE_MEDIA_SIGNING_KEY an GitHub senden? JA und Eingabetaste",
        true,
    )?;
    public::save(&path, &key)?;
    gh.upload(&proof)?;
    eprintln!("GitHub hat das Secret gespeichert. Lokal wurde nur media-public.hex hinterlegt.");
    show_public(&key)?;
    eprintln!("Bitte leere die Zwischenablage jetzt durch Kopieren eines harmlosen Texts.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_starts_local_generation_but_never_consents_to_upload() {
        assert!(accepted(b"", false));
        assert!(!accepted(b"", true));
        assert!(accepted(b"JA", true));
        assert!(!accepted(b"ja", true));
        assert!(!accepted(&[b'a'; 64], false));
    }

    #[test]
    fn operator_process_disallows_core_dumps_before_handling_keys() {
        disable_core_dumps().unwrap();
        let mut actual = libc::rlimit {
            rlim_cur: 1,
            rlim_max: 1,
        };
        // SAFETY: this test process supplies one writable rlimit value.
        let result = unsafe { libc::getrlimit(libc::RLIMIT_CORE, &raw mut actual) };
        assert_eq!(result, 0);
        assert_eq!((actual.rlim_cur, actual.rlim_max), (0, 0));
    }

    #[test]
    fn backup_must_match_the_public_key_and_use_canonical_text() {
        let seed = std::array::from_fn(|i| (i * 8) as u8);
        let public = verification_key(&seed);
        let mut proof = encode(&seed);
        assert!(prove_backup(&public, &proof).is_ok());
        proof[0] = b'1';
        assert_eq!(prove_backup(&public, &proof), Err(WRONG));
        for invalid in [b'F', b'G', b'g', b' ', b'\n', 0xff] {
            proof[0] = invalid;
            assert_eq!(prove_backup(&public, &proof), Err(INVALID));
        }
    }
}
