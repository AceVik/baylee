# Baylee installieren und aktualisieren

[English](install.md) · **Deutsch** · [zurück zum README](../../README.de.md)

Lade Baylee für dein System von der
**[Release-Seite](https://github.com/AceVik/baylee/releases)** herunter (dort
stehen auch die Vorabversionen) oder von der
[Website](https://baylee.app/download?lang=de), die die passende Datei
für dich auswählt. Für jedes System gibt es einen **Installer**, der einfachste
Weg, und ein **Archiv** mit demselben Spiel zum Entpacken an beliebiger
Stelle. Danach aktualisiert Baylee sich selbst
([Aktualisieren](#aktualisieren)).

| System | Installer | Archiv |
| --- | --- | --- |
| Windows, Intel/AMD 64 Bit | `Baylee-Setup-<version>-x64.exe` | `baylee-client-<version>-x86_64-pc-windows-msvc.zip` |
| Windows auf ARM | `Baylee-Setup-<version>-arm64.exe` | `baylee-client-<version>-aarch64-pc-windows-msvc.zip` |
| macOS, Apple Silicon (M1 und neuer) | `Baylee-<version>-aarch64.dmg` | `baylee-client-<version>-aarch64-apple-darwin.zip` |
| Linux, x86-64 | `Baylee-<version>-x86_64.AppImage` oder `baylee_<version>_amd64.deb` | `baylee-client-<version>-x86_64-unknown-linux-gnu.tar.gz` |
| Linux, ARM64 | `Baylee-<version>-aarch64.AppImage` oder `baylee_<version>_arm64.deb` | `baylee-client-<version>-aarch64-unknown-linux-gnu.tar.gz` |
| Android ab 8, 64-Bit-ARM (**Testversion**) | `Baylee-<version>-android-arm64-test.apk` | |

Jedes Archiv enthält das Spiel, seinen Ordner `assets`, `LICENSE`, `NOTICE`
und eine `README.txt` mit diesen Schritten für den ersten Start.

Die Programme sind **nicht signiert**, weil eine Signatur Geld kostet.
Windows und macOS warnen deshalb beim ersten Start. Wie du an der Warnung
vorbeikommst, steht in den Schritten unten.

## Windows

1. Starte `Baylee-Setup-<version>-x64.exe` (bzw. `-arm64` unter Windows auf
   ARM).
2. Meldet Microsoft Defender SmartScreen „Der Computer wurde durch Windows
   geschützt“, klicke auf **Weitere Informationen** und dann auf
   **Trotzdem ausführen**.
3. Das Setup installiert Baylee nur für deinen Benutzer, in
   `%LOCALAPPDATA%\Programs\Baylee`, und fragt nach keinen
   Administratorrechten. Es legt Baylee ins Startmenü und, wenn du das
   Häkchen setzt, auf den Desktop.

Entfernen kannst du es unter **Einstellungen → Apps**. Heruntergeladene
Updates und zwischengespeicherte Kartenbilder bleiben in
`%LOCALAPPDATA%\baylee`; lösche den Ordner mit, um alles zu entfernen.

Ohne Setup: Entpacke die ZIP-Datei in einen beliebigen Ordner, etwa
`Dokumente\Baylee`, lass den Ordner `assets` neben `baylee-client.exe` liegen
und starte `baylee-client.exe`.

Der x64-Installer und das Archiv brauchen einen Prozessor mit x86-64-v2. Die
Archive mit der Endung `-v2` enthalten dasselbe Programm; sie sind für alte
Updater da.

## macOS

Baylee braucht einen Mac mit Apple Silicon (M1 oder neuer; Apple-Menü → Über
diesen Mac nennt den Chip) und macOS 11 oder neuer. **Intel-Macs werden nicht
mehr unterstützt:** 0.4.3 ist die letzte Version mit einem Build für sie und
bleibt auf der
[Release-Seite](https://github.com/AceVik/baylee/releases/tag/v0.4.3-beta.o1).
Sie bekommt keine Updates mehr und funktioniert online nur, bis die Server
weiterziehen.

1. Öffne `Baylee-<version>-aarch64.dmg` und ziehe **Baylee** auf
   **Programme** (Applications). Wirf das Image danach aus.
   Mit der ZIP-Datei entpackst du sie und ziehst `Baylee.app` ebenso nach
   „Programme“.
2. Öffne Baylee aus „Programme“. Beim ersten Mal lehnt macOS die App ab,
   weil sie nicht notarisiert ist.
3. Öffne **Systemeinstellungen → Datenschutz & Sicherheit**, scrolle zum
   Hinweis zu Baylee und klicke auf **Dennoch öffnen**.

Oder im Terminal:

```bash
xattr -dr com.apple.quarantine /Applications/Baylee.app
```

Startest du Baylee direkt aus dem Download (aus dem Image oder dem
entpackten Ordner in „Downloads“), führt macOS es aus einer versteckten,
schreibgeschützten Kopie aus. Baylee aktualisiert sich trotzdem, und die
Einstellungen bieten **In meinen Programme-Ordner verschieben** an: Baylee
kopiert sich nach `~/Applications` (ohne Passwort), prüft die Kopie, startet
sie und schließt sich. Beim ersten Start fragt die Kopie, ob die alte in den
Papierkorb soll; gelöscht wird nichts, ohne dass du es sagst.

## Android (Testversion)

Das ist eine Testversion für Android. Sie ist noch nicht so weit wie die
Desktop-Version, vor allem bei der Touch-Bedienung. Manches, was am Desktop
funktioniert, läuft hier vielleicht noch nicht richtig. Das volle Erlebnis
bekommst du mit Baylee unter Windows, Linux oder auf dem Mac.

1. Lade `Baylee-<version>-android-arm64-test.apk` auf dem Handy oder Tablet
   herunter und öffne die Datei. Erlaube deinem Browser, Apps zu
   installieren, wenn Android danach fragt.
2. Die App heißt **Baylee Test**. Eine neuere Version installiert sich
   darüber und behält deine Daten; Baylee sagt dir, wenn es eine gibt.

Die Android-Version erscheint etwas später als die Desktop-Versionen. Unter
[baylee.app/download](https://baylee.app/download?lang=de) findest du immer die
neueste; auf GitHub hat sie ein eigenes Release, `android/v<version>`.

## Linux

Das **AppImage** ist eine einzige Datei, die du direkt startest:

```bash
chmod +x Baylee-<version>-x86_64.AppImage
./Baylee-<version>-x86_64.AppImage
```

Das **.deb** (Debian, Ubuntu und Verwandte) installiert Baylee nach
`/opt/baylee`, mit Menüeintrag und dem Befehl `baylee`:

```bash
sudo apt install ./baylee_<version>_amd64.deb
```

Oder entpacke das Archiv:

```bash
tar -xzf baylee-client-<version>-x86_64-unknown-linux-gnu.tar.gz
cd baylee-client-<version>-x86_64-unknown-linux-gnu
./baylee-client
```

Du brauchst einen Vulkan-Treiber und die Laufzeitbibliotheken für ALSA, udev,
X11/Wayland und xkbcommon; das `.deb` nennt sie, `apt` installiert sie also
mit, und das AppImage nutzt wie das Archiv die des Systems. Unter Debian oder
Ubuntu sind das
`libasound2 libudev1 libxkbcommon-x11-0 libx11-6 libx11-xcb1 libxcursor1
libxi6 libwayland-client0 libvulkan1 libsecret-1-0`.
Gebaut wird auf Ubuntu 22.04; das Programm läuft auf jeder Distribution mit
glibc 2.35 oder neuer. Für x86-64 gilt dieselbe CPU-Anforderung wie für Windows x64.

## Download prüfen

Neben jedem Installer und jedem Archiv liegt auf der Release-Seite eine
`.sha256`-Datei, und die Release-Notizen nennen die Prüfsummen der Installer
auch. Lade die Datei und ihre `.sha256` in denselben Ordner und führe aus:

```bash
# Linux
sha256sum -c Baylee-<version>-x86_64.AppImage.sha256
# macOS
shasum -a 256 -c Baylee-<version>-aarch64.dmg.sha256
```

Unter Windows führst du in der PowerShell
`certutil -hashfile Baylee-Setup-<version>-x64.exe SHA256` aus und
vergleichst das Ergebnis mit der Zahl in der `.sha256`-Datei.

## Aktualisieren

Baylee aktualisiert sich selbst. Es fragt GitHub beim Start und alle sechs
Stunden nach einer neueren Version, lädt sie herunter, prüft ihre Signatur
und installiert sie beim Beenden. Eine Karte unten links in der Lobby zeigt
den Download, während er läuft (Anteil, Megabyte, Geschwindigkeit und
Restzeit), danach Prüfung und Entpacken; ist das Update bereit, bietet sie
**Jetzt neu starten** an, das in der neuen Version neu startet und dort
weitermacht, wo du warst, auch mitten in einer Partie, oder **Später**, das
es beim Beenden installiert. Am Tisch erscheint die Karte erst, wenn das
Update bereit ist, nie mitten in einer Frage, und das Menü des Tisches sagt,
wie weit der Download ist. Der nächste Start sagt einmal „Aktualisiert auf
X“. Ein Update, dessen Signatur nicht stimmt, wird nie installiert. In
den Einstellungen gibt es zwei Schalter, „Automatisch aktualisieren“ und
„Automatisch nach Updates suchen“ (aus: Baylee fragt GitHub gar nichts, bis
du „Nach Updates suchen“ drückst); [docs/privacy.md](../privacy.md) (englisch)
sagt, was GitHub dabei sieht.

Updates liegen in deinem eigenen Zustandsordner (`~/.local/state/baylee`,
unter Windows `%LOCALAPPDATA%\baylee`) und werden nie in den Ordner des
Programms geschrieben. Darum aktualisieren sich die Windows-Installation,
eine Mac-App, egal wo sie liegt, und ein AppImage in einem eigenen Ordner
selbst. Gehört der Ordner des Programms jemand anderem (etwa `/opt/baylee`
aus dem `.deb`), fragt Baylee nie nach Administratorrechten: Es verlinkt die
Release-Seite, und du aktualisierst von Hand, indem du das neue Paket über
das alte installierst.

Unter Android kann nur jemand am Gerät eine App ersetzen, also du. Baylee sagt
dir dort, wenn es ein neueres Paket gibt, und öffnet die Download-Seite.

## Wo deine Sachen liegen

Deine Einstellungen bleiben beim Ersetzen des
Programms erhalten, weil sie nicht daneben liegen: unter Windows in
`%APPDATA%\Baylee`, unter Linux und macOS in `~/.config/baylee/`
(`$XDG_CONFIG_HOME/baylee`, wenn du diese Variable setzt). Dort findest du

- `client-settings.json`: Sprache, deine Gateway-Liste, Einwilligungen für
  Berichte und die Sitzung eines Gastes;
- `preferences.json`: Tastenbelegung und stehende Antworten;
- `offline-decks.json`: offline gebaute Decks;
- `update.json`: die beiden Update-Schalter;
- `records/`: deine letzten 20 Spiele gegen das Haus, für Replays
  (`records/archive/` hält die archivierten);
- `vault/`: für jeden Account und jedes Gateway deine Chat-Schlüssel,
  abgeschlossen mit deinem Account-Passwort, und deinen Chatverlauf,
  verschlüsselt;
- `llm-seat.json` und `llm-spend.json`, sobald du ein Sprachmodell
  einrichtest.

Kartenbilder werden getrennt davon zwischengespeichert, in
`~/Library/Caches/baylee` (macOS), `%LOCALAPPDATA%\baylee` (Windows) oder
`~/.cache/baylee` (Linux). Ein Baylee-Account liegt bei Baylee Central, mit
deiner Gateway-Liste, deinen Einstellungen und einer Sicherung deiner
Chat-Schlüssel und deines Verlaufs, alles schon auf deinem Rechner
verschlüsselt, bevor es ihn verlässt; deine Online-Decks, deine Freunde und
deine Replays liegen auf dem Gateway. Beides findest du auf jedem Rechner
wieder, an dem du dich anmeldest.

Jede Version zeigt ihre Versionsnummer und ihren Commit in der Lobby. Eine
neue Version kann mit einem älteren Gateway unter Umständen nicht mehr
sprechen. Aktualisiere also, sobald eine neue Version erscheint.
