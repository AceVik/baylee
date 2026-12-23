//! The part of `docs/lan-party.md` §"To try on Windows" that needs a person at the
//! screen: what Windows asks, and that it asks nothing once our rule is there. It
//! leads through the questions in German, says after each what came of it, and
//! writes the same into a file for whoever works on the firewall step. It ends
//! without a rule of its own.

use baylee_party_firewall::{Rule, Unchanged, allow, forget, lines, rule};
use baylee_party_wire::limits::PORT;
use std::io::Write as _;
use std::net::{Ipv4Addr, TcpListener};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::time::Duration;

/// Stands in for a party in a process of its own, as a party is one: Windows asks
/// once for each program that begins to listen.
const LISTEN: &str = "listen";

struct Trial {
    program: PathBuf,
    file: PathBuf,
    good: bool,
}

fn main() {
    let program = std::env::current_exe().expect("where this program is");
    if std::env::args().nth(1).as_deref() == Some(LISTEN) {
        let _party = TcpListener::bind((Ipv4Addr::UNSPECIFIED, PORT)).expect("the port");
        loop {
            std::thread::park();
        }
    }
    let folder = std::env::var_os("PUBLIC").map_or_else(std::env::temp_dir, PathBuf::from);
    let mut trial = Trial {
        program,
        file: folder.join("Documents").join("baylee-lan-test.txt"),
        good: true,
    };
    let _ = std::fs::remove_file(&trial.file);
    trial.lead();
    println!();
    println!("Du kannst dieses Fenster jetzt schließen.");
    enter("");
}

impl Trial {
    fn lead(&mut self) {
        println!("Baylee LAN-Test");
        println!("Er prüft, ob Windows Gäste zu einer LAN-Party lässt. Er ändert nur eine Regel");
        println!("der Windows-Firewall und nimmt sie am Ende wieder weg.");
        if !self.is("Anfang", rule(&self.program), Rule::Missing) {
            println!("Hier ist noch etwas von einem früheren Versuch. Bitte hier aufhören.");
            return;
        }

        println!();
        println!("SCHRITT 1. Gleich fragt Windows, ob dieses Programm ins Netz darf.");
        println!("Schließ dieses Windows-Fenster mit dem X oben rechts.");
        enter("Drück Enter, dann kommt die Frage.");
        let party = self.listen();
        let came = yes("Kam das Fenster, und ist es wieder zu?");
        end(party);
        self.is("Windows' eigene Frage kam", came, true);
        self.is("nach dem X", rule(&self.program), Rule::Blocked);
        self.keep();

        println!();
        println!("SCHRITT 2. Jetzt fragt Windows nach dem Ja eines Administrators.");
        println!("Drück dort NEIN.");
        enter("Drück Enter, dann kommt die Frage.");
        let no = allow(&self.program);
        self.is("nach dem Nein", no, Err(Unchanged::Refused));

        println!();
        println!("SCHRITT 3. Dieselbe Frage kommt jetzt zweimal nacheinander.");
        println!("Drück beide Male JA.");
        enter("Drück Enter, dann kommen die Fragen.");
        let yeses = allow(&self.program);
        self.is("nach zweimal Ja", yeses, Ok(()));
        self.is("die Regel", rule(&self.program), Rule::Present);
        self.keep();

        println!();
        println!("SCHRITT 4. Jetzt darf KEIN Windows-Fenster kommen. Bitte zehn Sekunden warten.");
        let party = self.listen();
        std::thread::sleep(Duration::from_secs(10));
        let came = yes("Kam ein Windows-Fenster?");
        end(party);
        self.is("eine Frage trotz Regel", came, false);

        println!();
        println!("SCHRITT 5. Aufräumen: Windows fragt noch einmal. Drück JA.");
        enter("Drück Enter, dann kommt die Frage.");
        let gone = forget();
        self.is("nach dem Aufräumen", gone, Ok(()));
        self.is("am Ende", rule(&self.program), Rule::Missing);

        println!();
        if self.good {
            println!("FERTIG. Alles war so, wie es sein soll.");
        } else {
            println!(
                "FERTIG. Etwas war anders als gedacht. Das ist ein Ergebnis, kein Fehler von dir."
            );
        }
        println!(
            "Mehr ist nicht zu tun: Die Antworten stehen in einer Datei und werden dort gelesen."
        );
    }

    /// Notes what came of a step, and whether it is what should.
    fn is<T: Copy + PartialEq + std::fmt::Debug>(&mut self, what: &str, is: T, should: T) -> bool {
        let good = is == should;
        self.good &= good;
        let word = if good { "gut" } else { "ANDERS" };
        println!("  {word}: {what}");
        self.note(&format!("{word}: {what}: {is:?}, should be {should:?}"));
        good
    }

    /// Notes what Windows keeps about us now.
    fn keep(&self) {
        for line in lines(&self.program) {
            self.note(&line);
        }
    }

    fn note(&self, line: &str) {
        let mut file = std::fs::OpenOptions::new();
        let file = file.create(true).append(true).open(&self.file);
        if file.and_then(|mut file| writeln!(file, "{line}")).is_err() {
            println!("  (nicht gespeichert, bitte abfotografieren) {line}");
        }
    }

    fn listen(&self) -> Child {
        listening(&self.program)
    }
}

fn listening(program: &Path) -> Child {
    Command::new(program)
        .arg(LISTEN)
        .spawn()
        .expect("the program once more")
}

fn end(mut party: Child) {
    let _ = party.kill();
    let _ = party.wait();
}

fn enter(why: &str) {
    println!("{why}");
    let _ = std::io::stdin().read_line(&mut String::new());
}

fn yes(question: &str) -> bool {
    loop {
        println!("{question} Tippe j oder n und drück Enter.");
        let mut answer = String::new();
        // Nobody is there any more.
        if std::io::stdin().read_line(&mut answer).unwrap_or(0) == 0 {
            return false;
        }
        match answer.trim() {
            "j" | "J" => return true,
            "n" | "N" => return false,
            _ => {}
        }
    }
}
