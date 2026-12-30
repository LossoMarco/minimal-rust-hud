# Minimal Rust HUD

**English** · [Italiano](docs/README.it.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Português](docs/README.pt.md) · [Nederlands](docs/README.nl.md) · [Polski](docs/README.pl.md) · [Türkçe](docs/README.tr.md) · [Русский](docs/README.ru.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

A lightweight performance overlay for Windows games: FPS, temperatures, usage, memory and power.

![Blocks](docs/images/overlay-blocks.png)

![Capsule](docs/images/overlay-capsule.png)

![Blocks](docs/images/overlay.gif)

![Capsule](docs/images/capsule.png)

- Two themes, Blocks and Capsule, with fully editable colors
- Averages over 1 to 60 seconds, with minimum and maximum; FPS are always live
- A split-flap clock, inspired by the Solari boards of railway stations
- Position, size and transparency of your choice; expandable live charts
- A summary of your last gaming session
- No injection: it is a separate window that lets clicks through

![Panel](docs/images/panel.png)

![Panel](docs/images/panel-capsule.png)

## Installation

Windows 10 / 11, 64 bit

1. Download `hud.exe` from the Releases page, or build it yourself, and open it.
2. Press **Enable FPS and CPU temperature**. The app restarts as administrator, which Windows requires to count frames.
3. For the temperature and power of AMD Ryzen CPUs, press **Install the CPU temperature driver**. It installs [PawnIO](https://pawnio.eu), a third-party driver.

## Shortcuts

| | |
|---|---|
| Ctrl+Alt+T | change theme |
| Ctrl+Alt+G | expand or shrink |
| Ctrl+Alt+H | show or hide |
| Ctrl+Alt+P | open the panel |

In the panel, click a shortcut to run it, or the pencil beside it to change it. Settings are saved in `%APPDATA%\HUD\hud.ini`.

## Good to know

- GPU power is available on NVIDIA cards only. With AMD and Intel, power is that of the CPU alone.
- CPU temperature and power are available on AMD Ryzen only.
- In exclusive full screen, used by some older games, the overlay may not appear: use borderless mode.
- Anti-cheat compatibility has not been verified. PawnIO is a kernel driver: if in doubt, do not install it.

## Build

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licenses of bundled components

- Archivo, Figtree: [OFL 1.1](assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](LICENSE) © 2026 Marco Losso
