# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · **Nederlands** · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Een lichte prestatie-overlay voor Windows-spellen: FPS, temperaturen, gebruik, geheugen en verbruik.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Twee thema's, Blokken en Capsule, met volledig aanpasbare kleuren
- Gemiddelden over 1 tot 60 seconden, met minimum en maximum; FPS zijn altijd live
- Een klapcijferklok, geïnspireerd op de Solari-borden van treinstations
- Positie, grootte en transparantie naar keuze; uitvouwbare live grafieken
- Samenvatting van de laatste speelsessie
- Geen injectie: een apart venster dat klikken doorlaat

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Installatie

Windows 10 / 11, 64 bit

1. Download `hud.exe` van de Releases-pagina, of compileer het zelf, en open het.
2. Klik op **FPS en CPU-temperatuur inschakelen**. De app herstart als administrator, wat Windows vereist om frames te tellen.
3. Voor temperatuur en verbruik van AMD Ryzen-CPU's klik je op **Stuurprogramma CPU-temperatuur installeren**. Dit installeert [PawnIO](https://pawnio.eu), een stuurprogramma van derden.

## Sneltoetsen

| | |
|---|---|
| Ctrl+Alt+T | thema wijzigen |
| Ctrl+Alt+G | uit- of invouwen |
| Ctrl+Alt+H | tonen of verbergen |
| Ctrl+Alt+P | paneel openen |

Klik in het paneel op een sneltoets om die uit te voeren, of op het potlood ernaast om die te wijzigen. De instellingen staan in `%APPDATA%\HUD\hud.ini`.

## Goed om te weten

- GPU-verbruik is alleen beschikbaar met NVIDIA. Met AMD en Intel zie je alleen het CPU-verbruik.
- CPU-temperatuur en -verbruik zijn alleen beschikbaar met AMD Ryzen.
- In exclusief volledig scherm van sommige oudere spellen verschijnt de overlay mogelijk niet: gebruik de randloze modus.
- Compatibiliteit met anti-cheat is niet gecontroleerd. PawnIO is een kernelstuurprogramma: installeer het bij twijfel niet.

## Compileren

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licenties van meegeleverde onderdelen

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
