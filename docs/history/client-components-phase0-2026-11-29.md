# Komponenten-Plan, Phase 0: Messungen (29.11.2026)

Messungen zu `docs/proposals/client-components.md` §11, Phase 0, an `main` `2de2d7274`.
Der Koordinator gab Phase 0 am 29.11. frei, weil sie nur misst. Nichts im Repository ist
dafür geändert; die Werkzeuge der Messung lagen im Scratchpad der Sitzung.

## 1. Findet `std` das `.dSYM` des Mac-Pakets?

**Nein.** `std::backtrace` sucht ein `.dSYM` nur im Ordner der ausführbaren Datei (jeder
Name, erkannt an der UUID), das Paket legt es aber neben `Baylee.app`.

Versuch: ein Programm von 25 Zeilen, das in einer `#[inline(never)]`-Funktion paniken
lässt und im Panik-Hook `Backtrace::force_capture()` zählt, gebaut wie `dist`
(`debug = "line-tables-only"`, `strip = "none"`, `split-debuginfo = "packed"`,
`panic = "abort"`). Danach wurde das Zielverzeichnis gelöscht, damit die Debug-Map der Exe
keine Objektdateien mehr findet, wie auf dem Rechner eines Spielers.

| Anordnung | Zeile aus `src/main.rs` im Backtrace |
| --- | --- |
| `probe` und `probe.dSYM` im selben Ordner | ja |
| `Fake.app/Contents/MacOS/probe-runtime`, `.dSYM` neben `Fake.app` (wie das Paket) | **nein** |
| `.dSYM` in `Fake.app/Contents/MacOS/`, Exe umbenannt | ja |
| kein `.dSYM` | nein |

Ein Absturzbericht vom Mac hat also heute für unsere Rahmen nur Funktionsnamen, mit wie
ohne die 155 MiB `.dSYM` im Update. Das `.dSYM` aus dem Update zu nehmen verliert im
Client nichts. Es bleibt als eigenes Asset für das Auflösen von Hand nützlich. Windows
(`.pdb` neben der Exe, dbghelp) und Linux (Zeilen in der ELF-Datei) sind nicht geprüft.

## 2. Wem `__DATA_CONST` gehört

Ein kleines Rust-Programm liest `nm -n -m`, nimmt jedes Symbol in `__DATA_CONST`, rechnet
seine Größe bis zum nächsten Symbol, ordnet benannte Symbole ihrer Crate zu (v0- und
Legacy-Mangling) und gibt jede Einheit anonymer Konstanten (`_anon.<einheit>.<n>`) der
Crate, deren benannte Symbole am häufigsten in ihrem Adressbereich liegen. `dist`-Bau
`aarch64-apple-darwin` vom 28.11.:

| Programm | `__DATA_CONST` | davon `baylee_cards_*` | ohne Zuordnung |
| --- | ---: | ---: | ---: |
| `baylee-runtime` | 141,5 MB | 136,4 MB | 3,0 MB |
| `baylee-seat` | 138,8 MB | 138,0 MB | 0,7 MB |
| `baylee-launch` | 0 | 0 | 0 |

Die Bytes gehören den 54 Kartensatz-Crates, je 2,5 bis 5,1 MB (2019 am meisten). Engine,
Gamehost und KI tragen dazu so gut wie nichts bei. Damit ist die Annahme des Plans (§1.3)
gemessen: die 140 MB, die jedes Pool-Programm beim Start belegt, sind die relozierten
Kartentabellen.

## 3. Linux: ein Engine-Prozess beim Start

Auf bigace (Ubuntu 26.04, Ryzen 9 3900X, Last 0,4), `target/gate/baylee-engine-server`
vom 25.11. (PIE):

| | Wert |
| --- | ---: |
| `.data.rel.ro` | 119,6 MB |
| `.text` | 21,6 MB |
| größte residente Menge bei `--help` (`/usr/bin/time -v`, zweimal) | 135,2 / 135,6 MB |

Auch unter Linux belegt jeder Engine-Prozess beim Start rund 120 MB für die relozierten
Kartentabellen, bevor er eine Partie sieht. Bei sechzehn Engines je Agent sind das rund
1,9 GB auf dem Server. `Private_Dirty` ist nicht einzeln gelesen (der Prozess endet zu
schnell für `smaps_rollup`); die Seiten werden beim Relozieren beschrieben und sind damit
privat.

## 4. Der Upload der Mac-Zeilen

Release 0.2.3 (Lauf 46097931272, Versuch 2), Artefakt-Größe aus der API, Dauer des
Schritts `upload-artifact`:

| Zeile | Artefakt | Upload | Durchsatz |
| --- | ---: | ---: | ---: |
| `aarch64-apple-darwin` (MacBook-VM) | 930 MiB | 2 332 s | 0,40 MiB/s |
| `x86_64-apple-darwin` (MacBook-VM) | 966 MiB | 1 793 s | 0,54 MiB/s |
| `x86_64-apple-darwin-v2` (MacBook-VM) | 560 MiB | 2 190 s | 0,26 MiB/s |
| `x86_64-unknown-linux-gnu` (GitHub) | 1 452 MiB | 11 s | ca. 130 MiB/s |
| `x86_64-pc-windows-msvc` (GitHub) | 945 MiB | 10 s | ca. 95 MiB/s |

Aus der VM kommen 2 bis 4,5 Mbit/s, schwankend um den Faktor zwei, ohne feste Grundzeit.
Das passt zu einer engen, geteilten Leitung (Hausanschluss oder Softnet der VM) und nicht
zu einem festen Aufwand je Upload. Mit etwa 80 MiB Binärdateien statt rund 1 GB wären es
bei diesem Durchsatz 2,5 bis 5 Minuten statt 30 bis 39. Ob Host oder VM der Engpass ist,
ist nicht getrennt gemessen.

## 5. Was eine Release-Zeile baut

Aus den Logs von Release 0.2.3: die Zeit, zu der Cargo jede Crate zu bauen beginnt
(`Compiling …`), im Schritt `cargo build-client --profile dist`. Ein Tag baut ohne Cache,
also alle 683 (Linux) bzw. 643 (Windows) Crates.

| | Linux x86_64 | Windows x86_64 |
| --- | ---: | ---: |
| Schritt gesamt | 36 min 13 s | 66 min 15 s |
| bis die letzte Crate beginnt (`baylee-seat`) | 11 min 19 s | 19 min 5 s |
| danach, bis `Finished` | **24 min 54 s** | **47 min 11 s** |
| die 54 Kartensätze beginnen | 7,7–9,4 min nach Start | 13–15,9 min |
| `baylee-cards-pool` beginnt | 9,5 min | 16 min |
| `bevy` (Fassade) beginnt | 11 min | 19 min |

Die Engine, die Kartensätze und die KI bauen in der parallelen Phase, neben Bevy und wgpu,
und sind fertig, wenn Bevys Kette es ist. Zwei Drittel der Zeile kommen danach: die Crate
`baylee-client` selbst (eine Crate, `codegen-units = 1`, also ein einziger LLVM-Strang)
und die Thin-LTO-Links von Runtime und Seat. Was davon Client und was Seat ist, sagen die
Logs nicht; `--timings` würde es sagen.

Folge für den Plan: die Engine und die Kartensätze aus dem Abschluss des Renderers zu
nehmen kürzt eine Client-Zeile nur um wenige Minuten der parallelen Phase, nicht um 10 bis
25 % (§9 des Plans war zu großzügig). Der größte Hebel einer Client-Zeile ist die Crate
`baylee-client` selbst.

## 6. `engine_perf` als `x86-64-v2` und `x86-64-v3`

Auf bigace (Ryzen 9 3900X, Last 1,5 bis 2,7, von einer anderen Sitzung), `main`
`2de2d7274` als `git archive` in einem eigenen Ordner, `cargo build --release -p
baylee-perf --bin engine_perf` einmal mit `-Ctarget-cpu=x86-64-v2` und einmal mit `v3`
(je 195 s mit acht Jobs, `nice 19`), ohne Profil. Fünf Läufe je Form, abwechselnd,
Sekunden Wanduhr:

| Form | `v2` | `v3` | Median |
| --- | --- | --- | ---: |
| `frames` | 1,31 1,34 1,34 1,34 1,35 | 1,30 1,32 1,32 1,33 1,33 | −1,5 % |
| `house` | 1,30 1,30 1,34 1,34 1,34 | 1,29 1,31 1,32 1,33 1,33 | −1,5 % |
| `decide` | 1,94 1,94 1,96 1,97 1,98 | 1,96 1,96 1,97 1,97 1,98 | +0,5 % |

Beide Bauten spielen dieselben Partien (`--verify` byte für byte gleich, je Form). Der
Unterschied liegt in der Streuung der Läufe: AVX2 und die anderen `v3`-Befehle bringen der
Engine nichts Messbares. Eine `v2`-Engine kann beide x86_64-Linien tragen. Ein
profilierter Bau ist nicht verglichen; dass PGO das umdreht, ist nicht zu erwarten, aber
ungeprüft. Der Ordner auf bigace ist wieder gelöscht.

## 7. Nicht gemessen

- **Archive von Windows und Linux zerlegen** und **binärer Patch zwischen zwei Releases**:
  beides braucht Release-Assets von je über 500 MiB als Download, und die Erlaubnis dafür
  kommt von Viktor.
- **Absturzberichte unter Windows und Linux**: kein Windows- oder Linux-Desktop in dieser
  Sitzung.
- **`cargo build --timings`**: der Mac lief mit Last 17; die Logs aus §5 zeigen die Form.
