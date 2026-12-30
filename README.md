# Minimal Rust HUD

**English** · [Italiano](docs/README.it.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Português](docs/README.pt.md) · [Nederlands](docs/README.nl.md) · [Polski](docs/README.pl.md) · [Türkçe](docs/README.tr.md) · [Русский](docs/README.ru.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

A lightweight performance overlay for Windows games. One 1.4 MB file, nothing to install.

![Minimal Rust HUD](docs/images/overlay.gif)

## Three themes

**Blocks**

![Blocks](docs/images/overlay-blocks.png)

**Capsule**

![Capsule](docs/images/overlay-capsule.png)

**Solari**. A station departure board. It is large, so it is at its best on a second screen.

![Solari](docs/images/overlay-solari.png)

<details>
<summary>More screenshots</summary>

![Panel, Blocks](docs/images/panel.png)

![Panel, Capsule](docs/images/panel-capsule.png)

![Panel, Solari](docs/images/panel-solari.png)

![Capsule](docs/images/capsule.png)

![Solari](docs/images/solari.png)

![Card when a game ends](docs/images/card.png)

</details>

## What it does

- **In game**: FPS, frame rhythm, temperatures, usage, memory, power, ping and packet loss
- **After the game**: a card with your averages and an estimate of what held you back, plus the history of your sessions
- **Clock**: split-flap, with timer, alarm and a ticking sound you can switch off
- **Alerts**: heat, full memory, stutters, lost packets. They stay off until you turn them on
- **Your look**: ready-made palettes, colors taken from the game, a different look for each game
- **No injection**: it is a separate window that lets clicks through

## Quick guide

1. **Open it.** Download `hud.exe` from [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) and run it. You need Windows 10 / 11, 64 bit. The file is not signed, so Windows may show a warning.
2. **Turn on FPS.** Press **Enable FPS and CPU temperature**. The app restarts as administrator, which Windows requires to count frames.
3. **AMD Ryzen CPU?** Press **Install the CPU temperature driver** to see its temperature and power. It installs [PawnIO](https://pawnio.eu), a third-party driver.
4. **Make it yours.** In **Look** choose theme, values and colors. While the panel is open, drag the HUD wherever you like, even to another screen.
5. **Play.** The HUD finds the game by itself. If you play for at least a minute, the card appears when you close the game.

| Shortcuts | |
|---|---|
| Ctrl+Alt+T | change theme |
| Ctrl+Alt+G | expand or shrink |
| Ctrl+Alt+H | show or hide |
| Ctrl+Alt+P | open the panel |

You can change them in **More**. Settings are saved in `%APPDATA%\HUD\hud.ini`.

## How light it is

| In game | CPU | RAM | GPU | FPS lost |
|---|---|---|---|---|
| Blocks | 0.01% | 30 MB | 0% | < 1% |
| Capsule | 0.01% | 31 MB | 0% | < 1% |
| Solari | 0.2% | 32 MB | 0% | < 1% |
| Expanded, with charts | 0.35% | 38 MB | 0% | < 1% |

Measured on a Ryzen 7 7800X3D and an RTX 5070, with the real app and a simulated game at 120–144 fps. CPU is the share of the whole processor, RAM is what Task Manager shows.

The HUD is drawn by the CPU and updates once a second, so it does not take the graphics card away from the game. The FPS lost are an average, within the margin of error of the test. With the charts open, the slowest frames (1% low) dropped by up to 6%.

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
