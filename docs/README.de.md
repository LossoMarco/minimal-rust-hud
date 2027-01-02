# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · **Deutsch** · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Ein leichtes Leistungs-Overlay für Spiele unter Windows, mit einer experimentellen Version für Linux. Eine einzige kleine Datei, keine Installation.

![Minimal Rust HUD](images/overlay.gif)

## Drei Designs

**Blöcke**

![Blöcke](images/overlay-blocks.png)

**Kapsel**

![Kapsel](images/overlay-capsule.png)

**Solari**. Eine Abfahrtstafel wie am Bahnhof. Sie ist groß und wirkt daher am besten auf einem zweiten Bildschirm.

![Solari](images/overlay-solari.png)

## Bildschirmschoner

![Bildschirmschoner](images/screensaver.png)

<details>
<summary>Weitere Screenshots</summary>

![Panel, Blöcke](images/panel.png)

![Panel, Kapsel](images/panel-capsule.png)

![Panel, Solari](images/panel-solari.png)

![Kapsel](images/capsule.png)

![Solari](images/solari.png)

![Bildschirmschoner](images/panel-screensaver.png)

![Karte nach dem Spiel](images/card.png)

</details>

## Was es kann

- **Im Spiel**: FPS, Bildrhythmus, Temperaturen, Auslastung, Taktraten, Speicher, Verbrauch, Ping und Paketverlust
- **Nach dem Spiel**: eine Karte mit deinen Mittelwerten und einer Schätzung, was gebremst hat, dazu der Verlauf deiner Sitzungen
- **Uhr**: mit Klappziffern, Timer, Wecker und einem Ticken, das sich abschalten lässt
- **Musik**: der laufende Titel aus der Spotify-App, im HUD, im Panel und im Bildschirmschoner. Pausieren und Überspringen geht im Panel oder mit den Tastenkürzeln, ohne Anmeldung
- **Hinweise**: Hitze, voller Speicher, Ruckler, verlorene Pakete. Sie sind aus, bis du sie einschaltest
- **Dein Aussehen**: fertige Farbpaletten, Farben aus dem Spiel, ein eigenes Aussehen für jedes Spiel
- **Bildschirmschoner**: sechs Stile, zwei pro Design, mit großer Uhr und deinen Werten. Er startet kurz bevor Windows den Bildschirm ausschaltet, nie während eines Spiels oder Videos. Einstellen kannst du ihn unter **Mehr**
- **Updates**: Wenn eine neue Version erscheint, fragt das HUD, ob du sie willst. Installiert wird nur, wenn du zustimmst
- **Keine Injektion**: Es ist ein eigenes Fenster, das Klicks durchlässt

## Kurzanleitung

1. **Öffnen.** Lade `hud.exe` unter [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) herunter und starte sie. Du brauchst Windows 10 / 11, 64 Bit. Die Datei ist nicht signiert, daher kann Windows eine Warnung zeigen.
2. **FPS einschalten.** Drücke **FPS und CPU-Temperatur aktivieren**. Die App startet als Administrator neu, das verlangt Windows zum Zählen der Bilder.
3. **AMD-Ryzen-CPU?** Drücke **Treiber für CPU-Temperatur installieren**, um Temperatur und Verbrauch zu sehen. Dabei wird [PawnIO](https://pawnio.eu) installiert, ein Treiber eines Drittanbieters.
4. **Anpassen.** Unter **Aussehen** wählst du Design, Werte und Farben. Bei geöffnetem Panel ziehst du das HUD, wohin du willst, auch auf einen anderen Bildschirm.
5. **Spielen.** Das HUD findet das Spiel von selbst. Wenn du mindestens eine Minute spielst, erscheint beim Schließen des Spiels die Karte.

| Tastenkürzel | |
|---|---|
| Ctrl+Alt+T | Design wechseln |
| Ctrl+Alt+G | erweitern oder verkleinern |
| Ctrl+Alt+H | ein- oder ausblenden |
| Ctrl+Alt+P | Panel öffnen |
| Ctrl+Alt+M | Musik anhalten oder fortsetzen |
| Ctrl+Alt+, | vorheriger Titel |
| Ctrl+Alt+. | nächster Titel |

Ändern kannst du sie unter **Mehr**. Die für die Musik gelten nur, solange Spotify geöffnet ist. Die Einstellungen liegen in `%APPDATA%\HUD\hud.ini`.

## Linux (experimentell)

![Das HUD auf einem Linux-Desktop, mit Beispieldaten](images/linux.png)

**Diese Version ist kaum getestet.** Ich habe keinen Linux-PC und konnte sie nur in einer virtuellen Maschine ausprobieren: nie mit einer echten Grafikkarte, einem Steam-Spiel oder einem Steam Deck. Das Bild zeigt Beispieldaten.

Wenn etwas nicht funktioniert, [öffne ein Issue](https://github.com/LossoMarco/minimal-rust-hud/issues): Jede Meldung ist willkommen, und wir versuchen, die Fehler zu beheben. Nenne bitte Distribution, Desktop, Grafikkarte und Spiel.

1. Lade `hud-linux-x86_64` unter [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) herunter.
2. Mach die Datei ausführbar, in ihren Eigenschaften oder mit `chmod +x hud-linux-x86_64`.
3. Öffne sie. FPS funktionieren sofort, ohne Administratorrechte und ohne Treiber.

- Du brauchst einen 64-Bit-PC mit Intel oder AMD und ein System ab 2020, etwa Ubuntu 20.04 oder Debian 11, mit X11 oder Wayland mit XWayland.
- Das Design wechselst du mit **Ctrl+Alt+Y**: Ctrl+Alt+T öffnet meist das Terminal.
- Spiele, die direkt über Wayland zeichnen, zeigen keine FPS. Unter Wayland reagieren die Tastenkürzel außerhalb von Spielen eventuell nicht.
- GNOME hat kein Symbol neben der Uhr: Beende das HUD unter **Mehr**.
- Die Musik wurde nur mit einem simulierten Spotify ausprobiert, und das Cover wird nicht angezeigt.
- Zum Deinstallieren schalte **Beim Anmelden starten** aus, beende das HUD und lösche dann die Datei und `~/.config/hud`, wo die Einstellungen liegen.

Die nächsten drei Abschnitte betreffen Windows.

## So wenig braucht es

| Im Spiel | CPU | RAM | GPU | FPS-Verlust |
|---|---|---|---|---|
| Blöcke | 0,01 % | 30 MB | 0 % | < 1 % |
| Kapsel | 0,01 % | 31 MB | 0 % | < 1 % |
| Solari | 0,2 % | 32 MB | 0 % | < 1 % |
| Erweitert, mit Diagrammen | 0,35 % | 38 MB | 0 % | < 1 % |

Gemessen mit Ryzen 7 7800X3D und RTX 5070, mit der echten App und einem simulierten Spiel bei 120–144 fps. CPU ist der Anteil am ganzen Prozessor, RAM der Wert aus dem Task-Manager.

Das HUD wird von der CPU gezeichnet und einmal pro Sekunde aktualisiert. So nimmt es dem Spiel keine Grafikleistung weg. Der FPS-Verlust ist ein Mittelwert und liegt im Rahmen der Messungenauigkeit. Mit geöffneten Diagrammen sanken die langsamsten Bilder (1 % Low) um bis zu 6 %.

Bei geöffnetem Bildschirmschoner liegt die CPU je nach Stil bei 0,2 % bis 2,1 %, der RAM bei etwa 60 MB. Die Musik braucht etwa 2 MB mehr.

## Gut zu wissen

- Der GPU-Verbrauch ist nur mit NVIDIA verfügbar. Mit AMD und Intel wird nur der CPU-Verbrauch angezeigt.
- CPU-Temperatur und -Verbrauch sind nur mit AMD Ryzen verfügbar.
- Die RAM-Geschwindigkeit ist die im BIOS eingestellte: Sie ändert sich beim Spielen nicht. Ist sie niedriger als erwartet, ist vielleicht XMP oder EXPO aus.
- Im exklusiven Vollbild mancher älterer Spiele erscheint das Overlay eventuell nicht: Nutze den randlosen Modus.
- Die Kompatibilität mit Anti-Cheat-Systemen wurde nicht geprüft. PawnIO ist ein Kernel-Treiber: Im Zweifel nicht installieren.

## Deinstallieren

1. Falls **Mit Windows starten** aktiv ist, schalte es im Panel aus: Das entfernt die geplante Aufgabe und die Kopie in `C:\Program Files\HUD`.
2. Beende das HUD über sein Symbol neben der Uhr und lösche dann `hud.exe`, `%APPDATA%\HUD` und, falls noch vorhanden, `C:\Program Files\HUD`.
3. Falls du PawnIO installiert hast und kein anderes Programm es nutzt, entferne es in Windows unter **Einstellungen > Apps**.

## Datenschutz

Kein Konto, keine Telemetrie: Einstellungen und Sitzungen bleiben auf deinem PC. Während eines Online-Spiels sendet das HUD einen leeren Ping pro Sekunde an den Spielserver oder an den nächsten Punkt, der antwortet, um die Verzögerung zu messen. Zum Abschalten deaktiviere **Ping** und die Warnung **Paketverlust**. Die Treiber-Schaltfläche startet den Download von PawnIO, nur wenn du sie drückst. Ist **Musik** eingeschaltet, fragt das HUD das System, was Spotify spielt: Nichts davon wird gespeichert oder gesendet.

Einmal am Tag fragt das HUD bei GitHub nach einer neuen Version, ohne etwas über dich oder deinen PC zu senden. Zum Abschalten deaktiviere **Nach Updates suchen** unter **Mehr**. Mit winget installierte Kopien prüfen nicht: winget aktualisiert sie.

Vollständiger Text auf Englisch: [Datenschutzerklärung](../PRIVACY.md).

Codesignatur: [Code signing policy](../README.md#code-signing-policy) (auf Englisch).

## Kompilieren

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Lizenzen der enthaltenen Komponenten

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
