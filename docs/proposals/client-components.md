# Komponenten statt einer Client-Exe: Engine, Medien, Symbole

Plan, 29. November 2026, gemessen an `main` `2de2d7274` (nach der Vorbereitung von
`0.2.4-beta.o1`). Auftrag: Engine und andere schwere Teile aus der Client-Exe lösen,
als eigene Programme und Pakete im Installer und Archiv mitliefern, und den Client
sie nur noch starten lassen. **Nichts davon ist gebaut.** Zahlen ohne Quelle in §13
sind Schätzungen und als solche markiert.

## 0. Kurzfassung

Die Messungen widersprechen der Annahme, dass die Engine das Schwere ist:

- **Ein Update wiegt etwa 535 MiB, davon sind rund 80 MiB Programmcode.** Der Rest
  sind 199 MiB Medien, die per `include_bytes!` in der Exe stecken (Kammermusik-Samples,
  die zwei AVIF-Loops, die Opus-Partitur), 117 MiB `assets/` und 155 MiB Debug-Symbole
  (macOS, `.dSYM`). Wer Updates kleiner haben will, nimmt zuerst Medien und Symbole aus
  dem Update, nicht die Engine.
- **Der 76-Minuten-Lauf auf `main` wartet auf `test-release`** (70 bis 88 Minuten), nicht
  auf die Pakete (alle nach etwa 36 Minuten fertig). Eine getrennte Engine kürzt diesen
  Lauf kaum; das bleibt die Arbeit des Cache-Zweigs `claude/project-thread-hikqu9`. Auch
  in einer Release-Zeile baut die Engine neben Bevy und nicht auf dem kritischen Pfad:
  zwei Drittel jeder Client-Zeile sind die eine Crate `baylee-client` und ihre Links
  (Phase 0, §8 "Der Schwanz einer Client-Zeile").
- **Der Speicher hängt am Kartenpool, nicht an der Engine.** Jedes Programm, das
  `baylee-cards-pool` linkt, belegt beim Start rund 140 MB, bevor es irgendetwas tut
  (die relozierten Zeiger der Kartentabellen, `__DATA_CONST`). Das trifft heute den
  Renderer, jeden lokalen Engine-Helfer, die Seat-Brücke und auf dem Server jeden
  Engine-Prozess. Eine eigene Engine-Exe allein spart dem Renderer davon nichts, weil er
  den Pool für Deckbau und Kartentext weiter linkt.
- **Wo die Trennung wirklich zahlt, ist die Release-Pipeline.** Heute baut jeder Tag
  neun Zeilen komplett neu (0.2.3: Linux 42 bis 47, Windows 68 bis 81, Mac 97 bis 106
  Minuten je Zeile; die drei Mac-Zeilen nacheinander auf dem MacBook, im zweiten Versuch
  allein 5 h 34 min). Mit Komponenten baut ein Client-Hotfix wie 0.2.3 keine Engine
  und keinen Engine-PGO-Lauf, und ein Karten- oder Engine-Release baut (ab Phase 3)
  keinen Renderer und braucht keine einzige der GPU-gebundenen Client-PGO-Sitzungen auf
  MacBook, bigace, Parallels und Tart. Die Engine selbst bekommt auf allen neun Zeilen
  ein eigenes Profil, automatisch und ohne Bildschirm: Linux und Windows auf GitHubs
  Runnern, der Mac in der VM auf dem MacBook (heute hat nur Mac arm eines, und das über
  die Client-Szenen).

Empfohlene Reihenfolge (§11): erst messen (Phase 0), dann Medien und Symbole aus der
Exe und ein signiertes Komponenten-Manifest mit Datei-Deltas im Updater (Phase 1, der
größte Gewinn bei Updates), dann der lokale Engine-Helfer als eigenes Programm mit
eigenem PGO je Zeile (Phase 2), dann der Kartenkatalog als Daten für den Renderer
(Phase 3, erst damit baut ein Client-Hotfix nur den Client und der Renderer spart RAM).
Server-Artefakte aus der CI und binäre Deltas sind Optionen danach (Phase 4 und 5).

## 1. Was heute ausgeliefert wird

### 1.1 Programme und Prozesse

Ein Archiv (`cargo tools package client`, `crates/baylee-tools/src/package.rs`) enthält:

| Datei | Was | Prozesse zur Laufzeit |
| --- | --- | --- |
| `baylee-client` | der Launcher (`baylee-launch`), erste Stufe eingefroren | einer, kurz |
| `baylee-runtime` | der Bevy-Client | der Renderer, **und** je lokaler Partie und je lokaler Replay-Projektion ein Helfer derselben Datei mit `--local-engine` (`host/process/`) |
| `baylee-seat` | die Seat-Brücke für Sprachmodell-Stühle | einer je Modell-Stuhl |
| `assets/` | Schriften, Tower-Bilder, Szenen, Marken | Dateien |
| `baylee-client.dSYM` (Mac) / `baylee_client.pdb` (Windows) | Zeilentabellen | keine; unter Linux stecken sie in der Exe |

Die lokale Engine läuft also schon in einem eigenen Prozess, aber aus derselben Datei,
und der Helfer prüft beim Start einen exakten Vertrag (`host/process/wire.rs`,
`Contract`): Schema, `VIEW_VERSION` und die Ausführungs-Identität mit dem **eigenen**
Commit des Clients. Renderer und Engine stammen heute zwingend aus einem Commit.

### 1.2 Was ein Update wiegt

Das Update ist immer das ganze Archiv (`docs/client.md` §"Updating"). Gemessen am
`dist`-Bau für `aarch64-apple-darwin` vom 28.11. (`baylee-worktrees/release-vm`), jede
Komponente mit demselben `ditto -c -k` gepackt wie die Paketierung:

| Teil | roh | gepackt |
| --- | ---: | ---: |
| `baylee-runtime` gesamt | 551,5 MB | 260,0 MiB |
| davon eingebettete Medien (155 Dateien, `include_bytes!`) | 212,7 MB | 199,2 MiB |
| davon Code und Daten | ca. 339 MB | ca. 61 MiB |
| `baylee-client.dSYM` | 926 MB | 155,0 MiB |
| `assets/` | 123,5 MB | 117,2 MiB |
| `baylee-seat` | 200,1 MB | 19,5 MiB |
| Launcher | 0,8 MB | < 1 MiB |
| **Summe** | | **ca. 552 MiB** |

Veröffentlicht war das Mac-arm-Archiv von 0.2.3 535,5 MiB groß; die Windows- und
Linux-Archive 520 bis 527 MiB, die Installer 395 bis 495 MiB. Die eingebetteten Medien
sind vor allem vier Kammer-Samples als zlib-PCM (je 33 MB, `client-core/assets/chamber/`),
die Loops `world.avif` (31 MB) und `tavern.avif` (14 MB) und die Opus-Stücke der
Partitur (zusammen etwa 12 MB). Sie lassen sich nicht weiter packen und werden mit jeder
Codeänderung neu geladen, obwohl sie sich seit dem 1. Oktober nur in wenigen Commits
geändert haben (Kammer einmal, Loops siebenmal).

Für Windows und Linux ist die Zusammensetzung nicht gemessen; die Archivgrößen sprechen
für dasselbe Bild, mit dem `.pdb` (Windows) bzw. den Zeilentabellen in der ELF-Datei
(Linux) an der Stelle des `.dSYM`.

### 1.3 Was ein Prozess an Speicher mitbringt

`size -m` und `/usr/bin/time -l` auf dem MacBook, zweiter Start (der erste wartet
Sekunden auf Gatekeeper):

| Programm | `__TEXT` | `__DATA_CONST` | Fußabdruck direkt nach dem Start |
| --- | ---: | ---: | ---: |
| `baylee-runtime --local-engine`, stdin zu (endet vor jedem Fenster) | 323 MB | 141,5 MB | 143,7 MB |
| `baylee-seat --help` | 25,6 MB | 138,9 MB | 141,1 MB |
| `baylee-engine-server --help` (Profil `gate`) | 38,2 MB | 124,4 MB | 126,0 MB |
| `baylee-launch --help` | | | 1,5 MB |

Der Fußabdruck nach dem Start ist in jedem Programm, das den Kartenpool linkt, gleich
seinem `__DATA_CONST`: dyld schreibt beim Laden jeden Zeiger der statischen Kartentabellen
(`&'static str`, `&'static [AbilityDef]` …) auf die zufällige Ladeadresse um, und jede
dieser Seiten wird privat und schmutzig. Renderer und Bevy bringen dazu nur etwa 2,6 MB
mit (Client gegen Seat). Phase 0 hat es je Crate gezählt: 136,4 der 141,5 MB des
Renderers und 138,0 der 138,8 MB der Seat-Brücke gehören den 54 Kartensatz-Crates
(`docs/history/client-components-phase0-2026-11-29.md` §2). Der Renderer zahlt das in
seinen 932 bis 947 MB bei einem Duell (`docs/perf-client.md`, mit dem ausgelieferten
System-Allokator), jeder lokale Engine-Helfer zahlt es noch einmal, die Seat-Brücke auch.

Unter Linux ebenso (Phase 0, bigace, `gate`-Bau des Engine-Servers, PIE):
`.data.rel.ro` 119,6 MB, 135 MB resident schon bei `--help`. Jeder Engine-Prozess auf
netcup (einer je Partie, bis zu sechzehn je Agent) belegt also gut 120 MB privat, bevor er
eine Partie sieht, zusammen bis etwa 1,9 GB.

### 1.4 Wie lange CI und Release brauchen

**Release `0.2.3-beta.o1`** (Lauf 46097931272, Versuch 2), jede Zeile baut frisch in
`dist`:

| Zeile | Job | Bau-Schritt | Upload |
| --- | ---: | ---: | ---: |
| `x86_64-unknown-linux-gnu` | 47,4 | 36,3 | |
| `x86_64-unknown-linux-gnu-v2` | 41,6 | 37,3 | |
| `aarch64-unknown-linux-gnu` | 43,4 | 33,2 | |
| `x86_64-pc-windows-msvc` | 81,1 | 66,3 | |
| `x86_64-pc-windows-msvc-v2` | 76,1 | 70,0 | |
| `aarch64-pc-windows-msvc` | 67,5 | 50,8 | |
| `x86_64-apple-darwin` (MacBook) | 97,2 | 54,0 | 29,9 |
| `x86_64-apple-darwin-v2` (MacBook) | 98,5 | 57,7 | 36,5 |
| `aarch64-apple-darwin` (MacBook, profiliert) | 106,3 | 61,0 (`pgo client ship`) | 38,9 |

Minuten. Danach `sign` 14,7, `notes` 3,6, `publish` 2,0. Vom Tag bis zur
Veröffentlichung vergingen 8 h 25 min, ein gescheiterter erster Versuch der
Mac-Starttests eingeschlossen. Die drei Mac-Zeilen des zweiten Versuchs liefen
nacheinander auf dem MacBook (eine VM, 04:54 bis 10:28 UTC). Ein Drittel jeder Mac-Zeile
ist Upload, aber die Zeit folgt nicht den Bytes: die v2-Zeile lädt nur ein Archiv und
brauchte 36,5 Minuten, die Intel-Zeile mit Archiv und dmg 29,9. Aus der VM kommen 0,26
bis 0,54 MiB/s, auf GitHubs Runnern rund 100 MiB/s (ein Linux-Artefakt von 1,4 GiB in
elf Sekunden): eine enge, schwankende Leitung, kein fester Aufwand je Upload. Ob der
Hausanschluss oder das Netz der VM der Engpass ist, ist nicht getrennt gemessen. Vor dem Tag
kommt noch das Client-Training auf dem Mac (`cargo tools pgo client --publish`, etwa
45 Minuten), und mit dem Ausrollen von PGO auf die anderen Ziele je Release eine Sitzung
auf bigace unter Windows, in Parallels und in einer Tart-VM.

**`main`-Läufe**: 65 bis 91 Minuten, p50 76 (23 Läufe 25. bis 28.11., gemessen im Zweig
hikqu9). Die längsten Jobs dreier grüner Läufe (46166307380, 46137558980, 46126600625):
`test-release` 70, 75, 88; `test (2/2)` 45, 58, 43; die Paketzeilen 8 bis 35 Minuten.
Die Pakete liegen nicht auf dem kritischen Pfad.

**Was die Engine an einer Client-Zeile kostet**, zeigen die Logs von 0.2.3 (Phase 0,
§5 der Messungen): Cargo beginnt die letzte Crate nach 11 (Linux) bzw. 19 Minuten
(Windows); Engine, KI und die 54 Kartensätze bauen in dieser parallelen Phase neben Bevy
und wgpu und sind fertig, wenn Bevys Kette es ist. Danach kommen noch 25 bzw. 47 Minuten,
zwei Drittel der Zeile: die Crate `baylee-client` selbst (eine Crate mit
`codegen-units = 1`, also ein einziger LLVM-Strang) und die Thin-LTO-Links von Runtime
und Seat. Die Engine aus dem Abschluss des Renderers zu nehmen spart einer Client-Zeile
also nur wenige Minuten. Der Hebel einer Client-Zeile ist die Client-Crate (§8).

### 1.5 Was sich zwischen Releases ändert

Geänderte Dateien je Crate (`git diff --name-only`):

| Intervall | Commits | Engine, Karten, KI | Renderer und Seat |
| --- | ---: | --- | --- |
| 0.2.0 → 0.2.2 | 251 | Karten 538, Engine 141, Codegen 90, DSL 15, KI 6 | Seat 60, Client 49, Client-Core 9 |
| 0.2.2 → 0.2.3 | 91 | keine (nur die Tower-Workload in `baylee-perf`) | Client 74, Seat 29, Client-Core 13 |
| 0.2.3 → 0.2.4 | 41 | Karten 16, Engine 15, KI 5 | Client 71, Seat 15, Client-Core 12 |

Drei Punkte sind wenig, aber sie zeigen beide Fälle: 0.2.3 war ein reines Client-Release,
und die Seat-Brücke ändert sich in jedem Intervall.

## 2. Ziele, und welche Maßnahme welches Ziel trägt

| Maßnahme | Engine je Architektur mit PGO | Client-Hotfix baut nur Client | Pipeline schneller | Updates kleiner | weniger RAM |
| --- | --- | --- | --- | --- | --- |
| Medien aus der Exe (Phase 1) | | | Mac-Upload | **−199 MiB je Update** | keiner (beides sind saubere Dateiseiten) |
| Symbole aus dem Update (Phase 1) | | | Upload, `sign` | **−155 MiB (Mac)** | |
| Manifest und Datei-Deltas (Phase 1) | | | | `assets/` und Seat nur bei Änderung | |
| Engine-Helfer als eigenes Programm (Phase 2) | **ja** | teilweise | Engine-Zeilen nur bei Engine-Änderung | Engine nur bei Änderung | nein |
| Kartenkatalog als Daten (Phase 3) | | **ja, solange die Seat-Brücke unverändert ist** | Renderer-Zeilen nur bei Renderer-Änderung | Karten-Releases ohne Renderer | **Renderer ca. −140 MB brutto** |
| Server nimmt das CI-Artefakt (Phase 4) | **ja, auch Server** | | Deploy ohne eigenen PGO-Bau | | |
| Relokationsfreie Kartentabellen (Phase 5) | | | | | **jeder Pool-Prozess −120 bis 140 MB** |
| Binäre Deltas (Phase 5) | | | | Client-Exe als Patch (ungemessen) | |

## 3. Die Kandidaten einzeln

| Kandidat | Heute | Ziel | Protokoll und Versionsbindung | Gewinn | Aufwand | Empfehlung |
| --- | --- | --- | --- | --- | --- | --- |
| Debug-Symbole | im Archiv | eigenes Asset je Ziel, nachgeladen | keine | −155 MiB (Mac), Windows/Linux zu messen | klein | ja, Phase 1, Form je Plattform (unten) |
| Eingebettete Medien | `include_bytes!` in Client und Client-Core | Paket `media`, zielunabhängig, zur Laufzeit gelesen | Medien-Revision im Manifest | −199 MiB je Code-Update | mittel (Lader, Fehlerpfad) | ja, Phase 1 |
| `assets/` | Dateien im Archiv | dieselben Dateien, über das Manifest dedupliziert | keine | −117 MiB, wenn unverändert | klein (nur Updater) | ja, Phase 1 |
| Lokale Engine (Helfer) | dieselbe Exe mit `--local-engine` | eigenes Programm `baylee-engine-local` je Zeile, in zwei Varianten oder einer | lokaler Link mit eigener Revision; Paarung über das Manifest (§5) | PGO auf allen Zeilen; nur bei Änderung gebaut und geladen | mittel | ja, Phase 2 |
| Engine-Server | baut sich auf netcup selbst, mit PGO | optional dasselbe CI-Artefakt für Linux x86_64 | Engine-Link wie heute ("only gains") | ein Bau, ein Profil, gleiche Datei lokal und am Server | mittel, betrifft Deploy | Entscheidung (§12) |
| Haus-KI und Foresight | in der Exe, laufen im Helfer | nur im Engine-Helfer | KI-Generation im Vertrag wie heute | gehört zur Engine | mit Phase 2 | mit der Engine |
| Trainierte KI (BayleeKI) | nicht im Client (Seat-Runner auf acenb) | falls sie je mitkommt: optionale Komponente | Modell-Hash im Manifest | | | später |
| Seat-Brücke | eigene Exe, linkt Pool, Engine-Typen, KI-Helfer | eigene Komponente, nur bei Änderung geladen | spricht das Protokoll des Gateways | −19,5 MiB, wenn unverändert | klein | ja, Phase 1 |
| Kartendaten | `baylee-cards-pool` in jedem Programm | Renderer liest einen Katalog als Datei | Katalog-Revision gepaart mit der Engine | Renderer baut ohne Kartensätze, −140 MB RAM | groß | ja, Phase 3 |

**Symbole je Plattform.** Der Absturz-Hook nimmt `std::backtrace::Backtrace`
(`baylee-client/src/report.rs`), also löst die Exe die Rahmen selbst auf. Was ein Bericht
ohne Symbole verliert, ist je Plattform anders und erst zu prüfen:

- **Windows**: das `.pdb` liegt neben `baylee-runtime.exe`, und dbghelp sucht es dort. Ohne
  es verliert der Bericht Datei und Zeile jedes Rahmens (die Panik-Stelle selbst bleibt,
  sie trägt `Location`).
- **macOS**: das `.dSYM` liegt neben `Baylee.app`, nicht neben `Contents/MacOS/baylee-runtime`,
  und `std` sucht es nur im Ordner der Exe (Phase 0, §1 der Messungen: ein Versuchsprogramm
  in genau dieser Anordnung hatte keine Zeile, neben der Exe schon). Ein Mac-Bericht hat
  also schon heute für unsere Rahmen nur Funktionsnamen, und das `.dSYM` im Update trägt
  dazu nichts bei.
- **Linux**: die Zeilentabellen stecken in der ELF-Datei; sie herauszulösen kostet Zeilen
  in jedem Bericht.

Ehrliche Form: Symbole als eigene Komponente je Ziel, die der Updater nach dem
eigentlichen Update in Ruhe nachlädt (oder erst nach einem Absturz), und ein Bericht, der
die Build-Identität trägt, damit er später aufgelöst werden kann. Unter Linux bleiben die
Zeilentabellen in der Exe, bis Phase 0 zeigt, was sie gepackt kosten.

## 4. Zielbild

Ein Release besteht aus **Komponenten**. Eine Komponente ist ein Satz Dateien mit eigenem
Inhalt, eigener Build-Identität und eigenem Fingerabdruck seiner Eingaben:

| Komponente | je | Inhalt |
| --- | --- | --- |
| `launcher` | Zeile | `baylee-client(.exe)` |
| `client` | Zeile | `baylee-runtime(.exe)`, auf dem Mac das Bundle-Gerüst (`Info.plist`, Siegel) |
| `engine` | Zeile (siehe §12 zu v2) | `baylee-engine-local` in den Varianten `standard` und `standard-loops` |
| `seat` | Zeile | `baylee-seat(.exe)` |
| `catalog` (ab Phase 3) | eine für alle | der Kartenkatalog des Renderers |
| `media` | eine für alle | Kammer-Samples, Loops, Partitur |
| `assets` | eine für alle | `assets/` |
| `symbols` | Zeile | `.dSYM` / `.pdb` |

Ein **Manifest** je Zeile (`baylee-<version>-<zeile>.manifest`, Ed25519-signiert mit dem
Schlüssel des Updaters) nennt Version und Zeile, und für jede Komponente: Name,
Fingerabdruck, Build-Identität, und für jede Datei des fertigen Baums Pfad, Größe,
SHA-256 und Modus, dazu das Paket, aus dem sie kommt, und wo sie darin liegt. Ein Paket
ist ein zip, dessen Einträge einzeln gepackt sind; das Manifest nennt Versatz und Länge
jedes Eintrags, damit der Updater auch aus einem großen Paket nur die geänderten Dateien
holt (HTTP-Range). `assets/` hat sich seit dem 1. Oktober in 22 Commits geändert, meist
in einzelnen Bildern; ganz neu laden hieße jedes Mal 117 MiB. Das Manifest beschreibt den
**fertigen Baum byte für byte**, so wie die CI ihn als Archiv packt. Darum bleibt alles,
was heute am ganzen Baum hängt (das Mac-Siegel, der Name des signierten Wurzelordners,
die Generationen im Zustandsverzeichnis), wie es ist: der Updater setzt denselben Baum
nur aus weniger heruntergeladenen Teilen zusammen.

Die ganzen Archive und Installer bleiben. Alte Clients kennen kein Manifest und laden
weiter das Archiv; Installer sind ohnehin ganz; ein `.deb` unter `/opt/baylee` wird
weiter als ganzes Paket ersetzt.

**Der Fingerabdruck** ist ein Hash über alles, was in den Bau einer Komponente eingeht:
die Git-Bäume der Pakete ihres Abhängigkeitsabschlusses (aus `cargo metadata`, so wie
`cargo dev ci-changes` Pfade zu Crates ordnet), die Einträge von `Cargo.lock` dieses
Abschlusses, Toolchain (`rustc -vV`), Profil, Ziel, Variante (`BAYLEE_TARGET_VARIANT`,
`-Ctarget-cpu`), Features, die Umgebung der Build-Skripte, und bei profilierten
Komponenten der Hash der Trainings-Workload. Nicht hinein gehören die Workspace-Version
und der Stempel von `baylee-build`: jede Komponente trägt die Identität des Commits, an
dem sie gebaut wurde. Gleicher Fingerabdruck wie im letzten Release heißt: das Artefakt
des letzten Releases wird übernommen, nicht neu gebaut. Im Zweifel baut das Werkzeug neu;
das ist teurer, nie falsch. Es ist ein Rust-Werkzeug (`cargo tools release components`),
kein Skript.

Beispiel 0.2.3: Engine, Karten und KI unverändert, nur die Tower-Workload in
`baylee-perf` geändert. Zählt der Fingerabdruck der Client-Engine nur die Workload ihrer
eigenen Varianten, wäre ihr Artefakt übernommen worden.

## 5. Protokoll und Versionsbindung

**Renderer und Engine-Helfer.** Der Vertrag in `wire.rs` verlangt heute die eigene
Identität des Renderers. Neu:

- Der lokale Link bekommt eine Revision (`LOCAL_LINK`), die wie `ENGINE_LINK` nur
  gewinnt: Felder und Nachrichten kommen dazu, keine ändert sich.
- Eine **neue** Partie startet der Renderer nur auf der Engine, die **das Manifest seiner
  Generation** für die Komponente `engine` nennt, und verlangt von ihr exakt diese
  Identität, dazu `VIEW_VERSION`, Schema und KI-Generation. Die Strenge bleibt also, nur
  ihr Bezugspunkt wechselt vom eigenen Commit zum Manifest.
- Eine **fortgesetzte** Partie (Record mit Identität) startet er auf der Engine, die der
  Record nennt, wenn das Manifest einer behaltenen Generation (der aktuellen oder der
  vorigen) sie nennt und ihre `LOCAL_LINK`-Revision und `VIEW_VERSION` die seinen sind.
  Sonst geht es wie heute: die Engine des eigenen Manifests baut die Partie aus dem Record
  nach, und stimmt der Hash nicht, endet sie als technische Unterbrechung.
- Andere Engines startet er nicht.
- Der Helfer wird wie die Seat-Brücke aus dem Ordner der eigenen Generation gestartet
  (`seatbin.rs`: neben `current_exe()`), nie über `PATH` und nie von außerhalb.
- Mobil und im Browser gibt es keine Unterprozesse; dort bleibt der Host im Prozess
  (`docs/client.md` §"Hosts"). Der Crate-Graph behält diesen Weg hinter einem Feature, und
  beide Wege bleiben getestet.

**Gespeicherte Partien.** Der Kopf eines Records trägt die Ausführungs-Identität. Bleibt
die Engine über ein Update gleich, setzt der Helfer eine laufende lokale Partie nach
"Restart to update" bitgenau fort, was heute nur gelingt, wenn die neue Engine dieselben
Hashes rechnet. Ändert sie sich, liegt die vorige Engine noch in der vorigen Generation
(die der Launcher ohnehin behält), und die Partie geht nach der Regel oben auf der Engine
weiter, die sie begann: dieselbe Regel wie am Server (`docs/protocol.md` §"Which side
checks the protocol"), mit demselben Rückweg, wenn sich die Ansicht geändert hat.

**Server.** `PROTOCOL_VERSION` wohnt in `baylee-protocol`, das im Abschluss der Engine
liegt: ein Protokollsprung ändert den Fingerabdruck, die Engine wird neu gebaut, und
nichts wird über einen Sprung hinweg übernommen. Der Engine-Link bleibt, wie er ist.

**Daily und Weekly.** Eine Aufgabe ist an die exakte Build-Identität ihres Executors
gebunden, und heute bringt jedes Release eine neue, auch ein reines Client-Release
(0.2.3). Darum hält netcup alte Engines vor (`docs/challenges.md`, `BAYLEE_ENGINE_BUILD`,
`/opt/baylee/engines/<rev>/`). Weniger vorgehaltene Engines gibt es aber **nur**, wenn
auch der Server seine Engine nicht mehr bei jedem Deploy aus dem getaggten Quelltext mit
dem Release-Commit neu stempelt, sondern das übernommene Artefakt nimmt (Phase 4). Das
berührt normativen Text: `docs/protocol.md` ("Gateway, agent and the newest engine-server
share one `PROTOCOL_VERSION`"), `docs/deploy-hooks.md` §"Keeping games across a deploy"
(`keep.rs` schlüsselt nach Revision und verlangt, dass jede gehaltene Engine Vorfahr des
Releases ist; ein übernommenes älteres Artefakt ist das, das Verzeichnis heißt dann nach
seinem eigenen Commit) und `docs/challenges.md`.

## 6. Updater

Die erste Stufe des Launchers ist eingefroren (`docs/releasing.md` §"Desktop launcher and
recovery"): sie liest `current.json` und startet `versions/<id>/` mit dessen eigenem
Launcher. Daran ändert sich nichts. Alles Neue lebt in der zweiten Stufe und im Updater
der Runtime (`baylee_update::service`), die mit jedem Update kommen.

1. **Prüfen** wie heute, dazu das Manifest der eigenen Zeile laden und seine Signatur
   gegen `TRUSTED_KEYS` prüfen. Kein Manifest, eine falsche Signatur, eine andere Version
   oder Zeile im Manifest: zurück zum ganzen Archiv, wie heute.
2. **Vergleichen**: welche Dateien des neuen Baums liegen mit gleichem Hash schon in der
   aktuellen Generation? Die Anzeige nennt die echte Download-Größe ("62 MB statt
   536 MB").
3. **Laden** nur der fehlenden Dateien: ein Paket, aus dem fast alles fehlt, ganz, sonst
   seine Einträge einzeln über Range-Anfragen. Jedes Stück wird gegen seinen Hash im
   Manifest geprüft, **bevor** es entpackt wird, und entpackt nach denselben Regeln wie
   heute (kein Pfad und kein Link aus dem Ordner heraus). Ob GitHubs Asset-Server
   Range-Anfragen über seine Weiterleitung beantwortet, ist zu prüfen; sonst teilt das
   Werkzeug große Pakete nach Verzeichnissen.
4. **Zusammensetzen** in einen neuen Ordner unter `versions/`: unveränderte Dateien als
   Klon (APFS `clonefile`) oder harter Link (NTFS, ext4; Generationen sind unveränderlich),
   sonst Kopie. Dann jede Datei des Baums gegen das Manifest prüfen, auf dem Mac zusätzlich
   `codesign --verify --deep --strict` wie bei "Moving the app". Erst danach
   `activation.json` und `current.json`, wie heute.
5. **Symbole** als letzte, niedrig priorisierte Komponente, oder erst nach einem Absturz
   (§12).

Sicherheit: Jede Datei, die der Updater schreibt, ist über ihren Hash im signierten
Manifest an genau diese Version und Zeile gebunden. Ein gültiges Paket aus einem anderen
Release hilft einem Angreifer nichts, solange das aktuelle Manifest seinen Hash nicht
nennt; das ersetzt die heutige Prüfung des signierten Wurzelordners. Eingaben aus dem Netz
erreichen keinen Entpacker, bevor ihr Hash geprüft ist; das gilt auch für binäre Deltas
(Phase 5), deren Patch-Decoder dann nur signierte Eingaben sieht. Ob ein Decoder in
sicherem Rust (etwa `ruzstd`) Patches mit Referenz kann, ist zu prüfen.

Ablage auf GitHub: je Zeile fünf Pakete (Launcher, Client, Engine, Seat, Symbole) und
ein Manifest mit Signatur, dazu drei gemeinsame Pakete, also rund 66 Assets zu den
heutigen 45. Pakete brauchen keine eigene Signatur, ihr Hash steht im signierten Manifest. Die Höchstzahl an Assets je Release
ist zu prüfen. Unveränderte Pakete kopiert `publish` aus dem vorigen Release (GitHub zu
GitHub), damit jedes Release für sich vollständig bleibt.

## 7. Signierung und Notarisierung

- **Ed25519** bleibt der eine Vertrauensanker. Neu signiert werden die Manifeste; ein
  Paket ist über seinen Hash darin gebunden. `sign` signiert weiter die ganzen Archive. Der Job prüft nichts aus und kompiliert
  nichts, wie heute.
- **macOS heute (ad hoc).** Das Bundle wird in der CI als Ganzes gebaut und versiegelt
  (`codesign --sign -` auf Runtime, Seat, dann Bundle); neu kommt `baylee-engine-local` in
  `Contents/MacOS` dazu und wird vor dem Bundle signiert. Weil das Manifest den fertigen
  Baum samt `_CodeSignature` beschreibt, setzt der Updater genau den versiegelten Baum
  wieder zusammen; ein Updater, der selbst signiert, ist nicht nötig.
- **macOS mit Developer ID** (Entscheidung des Eigentümers, 99 USD im Jahr): die CI
  signiert jede ausführbare Datei mit Hardened Runtime, dann das Bundle, notarisiert Bundle
  und dmg und heftet das Ticket an. Was das Heften in den Baum schreibt, steht dann im
  Manifest. Ein Helfer, der als eigener Prozess startet, braucht keine Ausnahmen der
  Hardened Runtime (keine JIT, keine fremden Bibliotheken). Dateien, die der Updater
  schreibt, tragen keine Quarantäne und werden von Gatekeeper nicht neu bewertet (heute
  belegt, `docs/client.md` §"macOS quarantine"). Die Einzelheiten von `notarytool` und
  `stapler` sind zu prüfen, bevor das gebaut wird.
- **Windows**: Authenticode, falls je gekauft, für jede `.exe`; SmartScreen bewertet nur
  Dateien mit Mark-of-the-Web, also nicht, was der Updater schreibt. Der Helfer startet
  wie die Runtime mit `CREATE_NO_WINDOW`. Er spricht nur über Pipes, also fragt keine
  Firewall nach.
- **Linux**: nichts Neues.

## 8. PGO und CI-Aufbau

**Engine.** `engine_perf` braucht weder GPU noch Bildschirm, und `baylee_pgo` hat die
Schritte schon (instrumentieren, spielen, zusammenführen, bauen, Abdeckung aus dem Bericht
des Compilers prüfen, gegen den einfachen Bau byte für byte vergleichen). Neu ist ein Job
`engine (<zeile>)` je Zeile in `client-packages.yml`, der nur läuft, wenn der Fingerabdruck
neu ist, auf den Runnern, die der Workflow schon nutzt: `ubuntu-22.04`,
`ubuntu-22.04-arm`, `windows-latest`, `windows-11-arm`; die Mac-Zeilen beim Tag in der VM
auf dem MacBook wie die Client-Zeilen (unten, "Wo die Mac-Engine baut"), Intel-Mac dort
unter Rosetta 2 (dieselbe Lage wie das Client-Training, das der Koordinator am 28.11. so
festgelegt hat). Jede Variante in ihrem eigenen `cargo`-Lauf mit fester Auswahl,
wie am Server. Das Profil stammt aus dem Commit, an dem die Engine gebaut wird, in der
Pipeline, die diesen Commit baut; übernommen wird später das fertige Artefakt, nie ein
Profil allein.

Offene Punkte:

- Die Abdeckungsprüfung (höchstens 25 % Funktionen ohne Zählwerte) hält nur unter Linux;
  auf dem Mac ließ derselbe Lauf 48 % ohne Zählwerte, weil Mach-O die Records nicht
  erreichten Codes beim Linken verliert (`docs/releasing.md`). Für Mac- und vermutlich
  Windows-Zeilen braucht die Prüfung eine eigene Bezugsgröße je Ziel, etwa nur die Crates
  der Engine oder eine gemessene Grundlinie.
- Unter Rosetta zählt die Instrumentierung x86-Code, den Rosetta getreu ausführt; die
  Zählwerte sollten stimmen, belegt ist es nicht.
- Was es bringt: am Server gewinnt derselbe Weg etwa 30 % (`docs/releasing.md`). Das gilt
  dann für jede lokale Partie und für die Foresight-Suche der Haus-KI auf allen neun
  Zeilen; heute hat nur Mac arm überhaupt ein Profil, und das über Client-Szenen.

**Client.** Die GPU-gebundenen Szenen bleiben, wie sie sind, nur kürzer: der Renderer
enthält keine Regeln mehr, also wird weniger instrumentiert und gebaut. Die Szenen mit
ganzen Partien starten den gepaarten Engine-Helfer derselben Zeile. Ein Release, dessen
Renderer-Fingerabdruck gleich bleibt, braucht **keine** Trainingssitzung, auch nicht auf
bigace oder in Parallels. Vor Phase 3 linkt der Renderer den Kartenpool, sein
Fingerabdruck ändert sich also mit jeder Karte; erst danach gilt das auch für
Karten-Releases.

**Packen.** Medien, `assets/` und Katalog werden einmal gepackt, auf einem Linux-Runner
von GitHub. Die Mac-Zeilen auf dem MacBook laden nur noch ihre Binärdateien hoch (etwa
80 MiB statt Archiv und dmg mit rund 1 GB); Bundle, zip und dmg setzt ein kurzer Job auf
`macos-latest` aus den Komponenten zusammen (`hdiutil`, `check-installers`), ohne zu
kompilieren. Beim gemessenen Durchsatz aus der VM (0,26 bis 0,54 MiB/s, §1.4) wären
80 MiB 2,5 bis 5 Minuten statt 30 bis 39 je Mac-Zeile.

**Der Schwanz einer Client-Zeile.** Zwei Drittel einer Release-Zeile vergehen, nachdem
Cargo die letzte Crate begonnen hat (§1.4), in der einen Crate `baylee-client` und den
Links. Das ist unabhängig von diesem Plan der größte Hebel für die Wanduhr einer
Client-Zeile, und zwei Wege dahin stehen offen: die Crate in mehrere teilen, die parallel
codegenerieren (Hauptmodule in eigene Crates, wie `baylee-client-core` es für die Logik
schon ist), oder `codegen-units` 2 bis 3 für diese eine Crate, was der Eigentümer am
30.10.2026 unter Vorbehalt einer Messung gegen die Leistungs-Grundlinie zugelassen hat
(nie 16). Welcher Teil des Schwanzes Client und welcher Seat ist, sagt erst
`cargo build --timings`.

**Wo die Mac-Engine baut.** Ein Tag schickt die Mac-Zeilen auf das MacBook, weil GitHubs
Mac-Image (drei Kerne, 7 GB) für einen `dist`-Client vier bis fünf Stunden brauchte. Die
Engine- und Seat-Zeilen für den Mac gehören aus demselben Grund dorthin, in dieselbe eine
VM, also nacheinander. Geschätzt je Mac-Zeile 30 bis 40 Minuten für zwei Engine-Varianten
mit PGO und die Seat-Brücke (der Engine-Weg kostet auf zwölf Threads etwa zehn Minuten je
Variante), also 1,5 bis 2 Stunden für drei Mac-Zeilen, oder gut eine Stunde für zwei,
wenn die Intel-Linien eine Engine teilen (§12, Punkt 2).

**`main`.** Am kritischen Pfad ändert das wenig. Die Paketzeilen können unveränderte
Komponenten überspringen (Runner-Minuten, keine Wanduhr). Ab Phase 3 linken die Tests des
Clients den Kartenpool nicht mehr, was die Links in `test` und `test-release` etwas kürzt;
ungemessen. Den Lauf verkürzen der Workspace-Cache und die geteilte `test-release`-Suite
aus hikqu9.

**Was ein Release voraussetzt.** Heute verlangt ein Tag einen grünen `main`-Lauf mit allen
`REQUIRED_JOBS` an genau diesem Commit. Wird ein Artefakt übernommen, prüfen dessen Tests
an seinem eigenen Commit, was ausgeliefert wird; sie am neuen Commit noch einmal laufen zu
lassen, testet Quelltext, der nicht ausgeliefert wird. Ein Release, dessen Änderungen seit
dem letzten nur den Renderer erreichen, könnte nur die Jobs verlangen, die
`cargo dev ci-changes` dafür nennt, plus einen Paarungstest: der neue Renderer gegen das
übernommene Engine-Artefakt. Das ist eine Entscheidung (§12).

## 9. Gewinn in Zahlen

**Update auf dem Mac (arm)**, Download je Update:

| Fall | heute | nach Phase 1 | nach Phase 3 |
| --- | ---: | ---: | ---: |
| Client-Hotfix (wie 0.2.3), Seat geändert | 535 MiB | ca. 81 MiB | ca. 65 MiB (geschätzt) |
| Client-Hotfix, Seat unverändert | 535 MiB | ca. 61 MiB | ca. 45 MiB (geschätzt) |
| Karten- oder Engine-Release | 535 MiB | ca. 81 MiB (Renderer linkt den Pool noch) | Engine 20–40 + Seat 19,5 + Katalog: ca. 40–60 MiB (geschätzt) |
| Medien geändert (selten) | 535 MiB | + 199 MiB | + 199 MiB |
| Symbole | im Update | nachgeladen, 155 MiB | ebenso |

Die Engine-Größe ist aus der Seat-Brücke geschätzt (200 MB roh, 19,5 MiB gepackt, fast
nur Kartendaten); zwei Varianten wären zwei solche Dateien.

**Release, Wanduhr und Arbeit:**

| Fall | heute (0.2.3) | nach Phase 1 und 2 | nach Phase 3 |
| --- | --- | --- | --- |
| Client-Hotfix | 9 volle Zeilen, Mac seriell 5 h 34 min, Training auf jedem profilierten Ziel | keine Engine-Zeilen; Mac-Upload je Zeile von 30–39 auf 2,5–5 min (beim gemessenen Durchsatz), also seriell ca. 3,5 h | dazu wenige Minuten je Bau, nur wenn die Seat-Brücke unverändert ist (Engine und Karten liegen neben Bevy, nicht auf dem kritischen Pfad, §1.4); der große Hebel ist die Client-Crate (§8) |
| Karten- oder Engine-Release | dasselbe | Engine-Zeilen dazu, Renderer noch voll | **keine Renderer-Zeile, kein Client-Training**; Linux- und Windows-Zeilen parallel auf GitHub in 20 bis 40 min je Variante (geschätzt: Engine-PGO kostet auf 12 Threads etwa 10 min je Variante, auf 4 Kernen drei- bis viermal so viel); die Mac-Zeilen seriell auf dem MacBook 1 bis 2 h (§8), sie bestimmen die Wanduhr |
| Engine-PGO | nur Server und Mac arm (über Client-Szenen) | 9 von 9 Zeilen, automatisch | ebenso |

**Speicher:**

| Prozess | heute | nach Phase 2 | nach Phase 3 | nach Phase 5 |
| --- | ---: | ---: | ---: | ---: |
| Renderer, Duell | 932–947 MB | gleich | ca. −140 MB brutto (−15 %), abzüglich der Kosten des Katalogs (relokationsfrei gebaut wenige MB, geschätzt) | gleich wie Phase 3 |
| Engine-Helfer, Grundlast | 144 MB | ca. 140 MB | ebenso | ca. 10–20 MB (geschätzt) |
| Seat-Brücke, Grundlast | 141 MB | gleich | gleich | ca. 10–20 MB (geschätzt) |
| Engine am Server, je Partie | Linux zu messen | | | ebenso kleiner |

## 10. Risiken

- **Gemischte Stände.** Ein Renderer mit einer Engine, mit der er nie getestet wurde.
  Abwehr: das Manifest paart genau eine Engine; der Renderer startet keine andere; ein
  Paarungstest in der CI startet den neuen Renderer gegen das übernommene Artefakt, bevor
  `sign` läuft.
- **Ein Fingerabdruck übersieht eine Eingabe** (eine Umgebungsvariable eines Build-Skripts,
  ein Flag): ein altes Artefakt wird übernommen, obwohl neu zu bauen wäre. Abwehr: lieber zu
  viel hineinnehmen; der Vertrag prüft Protokoll und `VIEW_VERSION` zur Laufzeit; ein
  Nachtlauf baut alle Komponenten frisch und vergleicht ihr Verhalten (`--verify`) mit den
  übernommenen.
- **Ein `cargo`-Lauf wird mehrere.** Heute baut `cargo build-client` Client, Launcher und
  Seat in einem Lauf mit `--workspace`, und die Features gemeinsamer Crates werden über den
  ganzen Workspace vereinigt. Eigene Läufe je Komponente vereinigen anders: andere
  Crate-Hashes, andere gemangelte Namen, und ein Profil, das nichts mehr trifft. Genau das
  ist schon einmal passiert (`docs/releasing.md` §"Profile-guided builds": 95 % ohne
  Zählwerte statt 10 %). Abwehr: jede Komponente hat eine feste Auswahl, Training und Bau
  benutzen dieselbe, die Abdeckungsprüfung des Compilers stoppt die Zeile, und der
  Paarungstest prüft, dass Renderer und Engine mit ihren unterschiedlich vereinigten
  gemeinsamen Crates dieselben Bytes über den lokalen Link sprechen.
- **Der Updater wird komplexer**, und ein Fehler dort trifft jeden Spieler. Abwehr: das
  ganze Archiv bleibt der Rückweg bei jedem Zweifel; die erste Stufe bleibt unberührt; die
  Tests aus `cargo test -p baylee-update --all-targets` laufen auf jedem Desktop-System.
- **Das Mac-Siegel.** Ein Baum, der nicht byte für byte stimmt, verliert das Siegel. Abwehr:
  Prüfung jeder Datei gegen das Manifest und `codesign --verify`, sonst ganzes Archiv.
- **Mobil und Browser** behalten den Host im Prozess; der Crate-Graph muss beides tragen.
- **Medien als Dateien** sind nur dann so sicher wie heute, wenn sie geprüft sind:
  `baylee-avif`'s `Player` öffnet nur Dateien, die der Client mitbringt, weil rav1d an
  manchen beschädigten Strömen abbricht (`docs/legal.md`). Über das Manifest geprüfte
  Dateien sind "mitgebracht"; der Lader liest sie nur aus der eigenen Generation.
- **Plattenplatz.** Ohne Klon oder harten Link (FAT, manche Netzlaufwerke) liegen
  unveränderte Dateien doppelt; das ist der heutige Stand.
- **Virenscanner** sehen eine Exe mehr. SmartScreen nicht (§7).
- **Die PGO-Regel des Eigentümers** ("aus dem Commit, für den es benutzt wird") liest sich
  mit übernommenen Artefakten als "aus dem Commit, aus dem die Datei gebaut ist". Das ist
  zu bestätigen (§12).
- **Runner-Verfügbarkeit**: `windows-11-arm` und die Linux-arm-Runner nutzt der Workflow
  schon; ob GitHub sie dauerhaft für dieses Konto anbietet und `profiler_builtins` auf
  `aarch64-pc-windows-msvc` in CI läuft (in rust-std 1.100.1 vorhanden), ist im ersten
  Engine-Job zu sehen.

## 11. Migrationsschritte

Jede Phase landet für sich, mit eigenem Gate und eigenem Release, und lässt das ganze
Archiv als Rückweg stehen.

**Phase 0: messen** (ein bis zwei Tage). Ergebnis ist eine Tabelle in `docs/history/`.
Am 29.11. erledigt: 3 für den Mac, 4, 5 (ohne Profil), 7 und 8 als Durchsatz
(`docs/history/client-components-phase0-2026-11-29.md`); 1 aus den Release-Logs statt
`--timings`. Offen: 2 und 6 (brauchen Release-Assets als Download), 3 für Windows und
Linux, 1 als echtes `--timings` auf einer ruhigen Maschine.

1. `cargo build --timings --profile dist` einer Linux-x86_64-Zeile: Anteil von Engine,
   Kartensätzen, KI und Bevy an der Wanduhr und an der CPU-Zeit.
2. Die Archive von Windows und Linux zerlegen wie oben das Mac-Archiv.
3. Je Plattform einen Absturz eines `dist`-Clients mit und ohne Symbole auslösen und lesen,
   was der Bericht enthält.
4. Auf Linux: `Private_Dirty` aus `/proc/<pid>/smaps_rollup` eines frisch gestarteten
   `baylee-engine-server` (auf bigace, nicht in Produktion).
5. `engine_perf` als `x86-64-v2` und `x86-64-v3` (für §12, Punkt 2).
6. Zwei aufeinanderfolgende `dist`-Bauten der Runtime: wie groß ist ein binärer Patch?
7. Wem `__DATA_CONST` gehört: eine Linker-Map des Renderers und der Seat-Brücke, je Crate
   summiert. Phase 3 und 5 stehen auf der Annahme, dass es die Kartentabellen sind.
8. Warum der Upload der Mac-Zeilen 30 bis 39 Minuten dauert: Durchsatz aus der VM gegen
   Durchsatz vom Host, und ob es an der Datenmenge liegt.

**Phase 1: Medien, Symbole, Manifest** (mittel). Fertig, wenn ein Client-Hotfix auf dem
Mac unter 90 MiB lädt und ein Client ohne Manifest-Kenntnis wie bisher das Archiv nimmt.

1. Medien aus `include_bytes!` in Dateien unter `media/`, gelesen aus der eigenen
   Generation; fehlt eine, schweigt die Musik bzw. steht das Standbild, wie auf Plattformen
   ohne Loops.
2. Symbole als eigenes Asset je Zeile; Form je Plattform nach Phase 0.
3. `cargo tools release components`: Fingerabdrücke, Manifest, Pakete; `sign` signiert sie
   mit; `notes` und `publish` nehmen sie in die Liste.
4. Updater: Manifest, Vergleich, Teil-Download, Zusammensetzen, Prüfen; Anzeige der echten
   Größe.
5. Mac-Zeilen laden nur Binärdateien hoch; ein Job auf `macos-latest` packt Bundle, zip und
   dmg.

**Phase 2: Engine-Helfer als eigenes Programm** (mittel). Fertig, wenn alle neun Zeilen
eine profilierte Engine tragen und ein reines Client-Release keine Engine baut.

1. Bin `baylee-engine-local` (in `baylee-engine-server` oder einem eigenen Crate; §12,
   Punkt 1) mit dem Code aus `host/process/child.rs` und `projection.rs`.
2. Renderer startet ihn neben sich; Vertrag gegen das Manifest (§5); `LOCAL_LINK`.
3. Der Renderer linkt `baylee-gamehost`, die Foresight und die Haus-KI nur noch für den
   Weg im Prozess (mobil, Browser), hinter einem Feature.
4. Engine-Jobs je Zeile mit PGO, nur bei neuem Fingerabdruck.
5. Lokale Partien über ein Update: auf der Engine fortsetzen, die sie begann.

**Phase 3: Kartenkatalog als Daten** (groß). Fertig, wenn `cargo tree -p baylee-client`
keinen Kartensatz mehr nennt.

1. Die Typen der Entscheidungen (`baylee_engine::choice`, `win`, die Teile von `event`, die
   der Client liest) in ein eigenes Crate, das keine Regeln enthält; Client, Client-Core und
   Seat hängen nur daran.
2. Codegen schreibt einen Katalog für den Renderer: was er von einer Karte liest (Namen,
   Seiten, Kosten, Typzeile, Farbidentität, Commander- und Partner-Regeln, Abdeckung,
   welche Mana-Arten sie erzeugt, welche Fähigkeit aus welchem Satz stammt), als Fakten,
   nicht als DSL. Der Renderer rechnet keine Regeln, wie die Ansicht auch keine Ebenen
   rechnet.
3. `baylee-client` und `baylee-client-core` verlieren `baylee-cards-pool`. Die Seat-Brücke
   liest die DSL der Fähigkeiten, um sie einem Sprachmodell zu beschreiben; sie bleibt
   vorerst auf dem Pool und baut mit Karten-Releases mit.

**Phase 4: Server nimmt das CI-Artefakt** (Option, Entscheidung §12). Die Release baut
`baylee-engine-server` und seine beiden Geschwister für Linux x86_64 mit PGO, signiert sie;
`baylee-deploy stage` lädt und prüft sie, statt selbst zu bauen. Die Identität bleibt über
Releases ohne Engine-Änderung gleich; netcup hält nur noch Engines nach echten
Engine-Änderungen vor.

**Phase 5: Optionen.** Binäre Deltas für die Runtime, wenn Phase 0 sie lohnend misst.
Relokationsfreie Kartentabellen (Indizes in einen Byteblock statt Zeiger), damit kein
Pool-Prozess mehr 120 bis 140 MB beim Start schmutzig macht; das ist ein Umbau von Codegen
und `baylee-cards-dsl` und wird angesagt wie jede Arbeit am Kern. Die Kammer-Samples als
Opus statt zlib-PCM (geschätzt 133 MB auf einen Bruchteil, nach Hörprobe).

## 12. Entscheidungen für Viktor

1. **Lokale Engine und Engine-Server: ein Programm oder zwei?** Der Auftrag sagt "Engine
   und Engine-Server einmal pro Architektur". Die Regel vom 29.10.2026 sagt, Server-Programme
   werden nur für Linux x86_64 (vielleicht arm64) gebaut. Empfehlung: zwei Programme aus
   denselben Crates und derselben Workload, `baylee-engine-local` für jede Client-Zeile (die
   gibt es heute schon, nur in der Exe), `baylee-engine-server` weiter nur für Linux. So
   kommt kein Netzwerk-Frontend in die Client-Pakete.
2. **x86_64-Engine: eine `v2` für beide Linien oder `v2` und `v3`?** Eine `v3`-Engine startet
   auf einer `v2`-CPU nicht. Phase 0 (§6 der Messungen): `v3` liegt in drei Formen von
   `engine_perf` zwischen −1,5 % und +0,5 %, also im Rauschen, bei byte-gleichen Partien.
   Empfehlung: eine `v2`-Engine für beide Linien, das spart drei Engine-Zeilen.
3. **Varianten: zwei Dateien oder eine?** Heute enthält die Exe beide. Empfehlung: zwei
   Dateien wie am Server, je mit eigenem Profil.
4. **Symbole: nachladen, nur nach einem Absturz laden, oder gar nicht ausliefern?**
   Empfehlung nach Phase 0: auf dem Mac gar nicht mehr im Update, nur als eigenes Asset zum
   Auflösen von Hand (der Client findet das `.dSYM` heute ohnehin nicht); unter Windows das
   `.pdb` nach dem Update nachladen, bis ein Versuch zeigt, was dbghelp ohne es verliert;
   unter Linux die Zeilen vorerst in der Exe. Berichte tragen die Build-Identität, damit sie
   später aufgelöst werden können.
5. **Was ein Release mit übernommenen Artefakten an CI verlangt** (§8).
6. **PGO-Regel**: gilt "aus dem Commit, aus dem die Datei gebaut ist" für übernommene
   Engines?
7. **Phase 4**: soll der Server die Engine aus der CI nehmen statt selbst zu bauen?

## 13. Belege und Messwege

- Release 0.2.3: `gh api repos/AceVik/baylee/actions/runs/46097931272/attempts/2/jobs`,
  Schritte mit Start und Ende.
- `main`: Läufe 46166307380, 46137558980, 46126600625 (erster Versuch), und die Zahlen des
  Zweigs `claude/project-thread-hikqu9` (23 Läufe, 25. bis 28.11.).
- Asset-Größen: `gh release view v0.2.3-beta.o1 --json assets`.
- Archivanteile: `ditto -c -k --norsrc --noextattr` je Teil des `dist`-Baus vom 28.11. in
  `baylee-worktrees/release-vm/target/aarch64-apple-darwin/dist`; Medien: jede Datei, die
  `baylee-client`, `baylee-client-core` oder `baylee-avif` außerhalb der Tests per
  `include_bytes!` einbettet.
- Speicher: `size -m` und `/usr/bin/time -l` (zweiter Start), MacBook M1 Max, macOS 26;
  der Helfer mit `--local-engine </dev/null` endet vor jedem Fenster mit Status 1, kein
  Prozess blieb übrig.
- Änderungen zwischen Releases: `git diff --name-only <tag>..<tag> -- crates`.
- Phase 0: `docs/history/client-components-phase0-2026-11-29.md`.
- Zu prüfen, nicht belegt: die Asset-Höchstzahl je Release bei GitHub, die Einzelheiten von
  Notarisierung und Heften, Patch-Decoder in sicherem Rust, Range-Anfragen an GitHubs
  Asset-Server, die Zusammensetzung der Windows- und Linux-Archive.
