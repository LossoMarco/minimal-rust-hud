# Minimal Rust HUD

[English](../README.md) · **Italiano** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay leggero per i giochi su Windows: FPS, temperature, utilizzo, memoria e consumi.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Due temi, Blocchi e Capsula, con colori tutti modificabili
- Medie da 1 a 60 secondi, con minimo e massimo; gli FPS sono sempre in tempo reale
- Orologio a palette, ispirato ai tabelloni Solari delle stazioni
- Posizione, dimensione e trasparenza a scelta; grafici live espandibili
- Riepilogo dell'ultima sessione di gioco
- Nessuna iniezione: è una finestra separata che lascia passare i clic

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Installazione

Windows 10 / 11, 64 bit

1. Scarica `hud.exe` dalla pagina Releases, oppure compilalo, e aprilo.
2. Premi **Attiva FPS e temperatura CPU**. L'app riparte come amministratore: Windows lo richiede per contare i fotogrammi.
3. Per temperatura e consumo delle CPU AMD Ryzen premi **Installa il driver per la temperatura CPU**. Installa [PawnIO](https://pawnio.eu), un driver di terze parti.

## Scorciatoie

| | |
|---|---|
| Ctrl+Alt+T | cambia tema |
| Ctrl+Alt+G | espandi o riduci |
| Ctrl+Alt+H | mostra o nascondi |
| Ctrl+Alt+P | apri il pannello |

Nel pannello, clicca una scorciatoia per eseguirla, o la matita accanto per cambiarla. Le impostazioni sono in `%APPDATA%\HUD\hud.ini`.

## Da sapere

- Il consumo della GPU è disponibile solo con NVIDIA. Con AMD e Intel il consumo è quello della sola CPU.
- Temperatura e consumo della CPU sono disponibili solo con AMD Ryzen.
- Nello schermo intero esclusivo di alcuni vecchi giochi l'overlay può non vedersi: usa la finestra senza bordi.
- La compatibilità con gli anti-cheat non è stata verificata. PawnIO è un driver di sistema: nel dubbio non installarlo.

## Compilare

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licenze dei componenti inclusi

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
