# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · **Deutsch** · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Ein schlankes Leistungs-Overlay für Windows-Spiele: FPS, Temperaturen, Auslastung, Speicher und Verbrauch.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Zwei Designs, Blöcke und Kapsel, mit frei wählbaren Farben
- Mittelwerte über 1 bis 60 Sekunden, mit Minimum und Maximum; FPS immer in Echtzeit
- Eine Klappzahlenuhr, inspiriert von den Solari-Anzeigetafeln der Bahnhöfe
- Position, Größe und Transparenz frei wählbar; erweiterbare Live-Diagramme
- Zusammenfassung der letzten Spielsitzung
- Keine Injektion: ein eigenes Fenster, das Klicks durchlässt

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Installation

Windows 10 / 11, 64 bit

1. Lade `hud.exe` von der Releases-Seite herunter oder kompiliere es selbst und öffne es.
2. Klicke auf **FPS und CPU-Temperatur aktivieren**. Die App startet als Administrator neu, was Windows zum Zählen der Bilder verlangt.
3. Für Temperatur und Verbrauch von AMD-Ryzen-CPUs klicke auf **Treiber für CPU-Temperatur installieren**. Das installiert [PawnIO](https://pawnio.eu), einen Treiber eines Drittanbieters.

## Tastenkürzel

| | |
|---|---|
| Ctrl+Alt+T | Design wechseln |
| Ctrl+Alt+G | erweitern oder verkleinern |
| Ctrl+Alt+H | ein- oder ausblenden |
| Ctrl+Alt+P | Panel öffnen |

Im Panel führt ein Klick auf das Kürzel den Befehl aus, ein Klick auf den Stift daneben ändert es. Die Einstellungen liegen in `%APPDATA%\HUD\hud.ini`.

## Gut zu wissen

- Der GPU-Verbrauch ist nur mit NVIDIA verfügbar. Mit AMD und Intel wird nur der CPU-Verbrauch angezeigt.
- CPU-Temperatur und -Verbrauch sind nur mit AMD Ryzen verfügbar.
- Im exklusiven Vollbild mancher älterer Spiele erscheint das Overlay eventuell nicht: Nutze den randlosen Modus.
- Die Kompatibilität mit Anti-Cheat-Systemen wurde nicht geprüft. PawnIO ist ein Kernel-Treiber: Im Zweifel nicht installieren.

## Kompilieren

Rust (MSVC):

```
cargo test
cargo build --release
```

## Lizenzen der enthaltenen Komponenten

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
