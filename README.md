# Minimal Rust HUD

**English** · [Italiano](docs/README.it.md) · [Français](docs/README.fr.md) · [Deutsch](docs/README.de.md) · [Español](docs/README.es.md) · [Português](docs/README.pt.md) · [Nederlands](docs/README.nl.md) · [Polski](docs/README.pl.md) · [Türkçe](docs/README.tr.md) · [Русский](docs/README.ru.md) · [日本語](docs/README.ja.md) · [简体中文](docs/README.zh-CN.md)

A lightweight performance overlay for games on Windows, with an experimental version for Linux. One small file, nothing to install.

![Minimal Rust HUD](docs/images/overlay.gif)

## Three themes

**Blocks**

![Blocks](docs/images/overlay-blocks.png)

**Capsule**

![Capsule](docs/images/overlay-capsule.png)

**Solari**. A station departure board. It is large, so it is at its best on a second screen.

![Solari](docs/images/overlay-solari.png)

## Screensaver

![Screensaver](docs/images/screensaver.png)

<details>
<summary>More screenshots</summary>

![Panel, Blocks](docs/images/panel.png)

![Panel, Capsule](docs/images/panel-capsule.png)

![Panel, Solari](docs/images/panel-solari.png)

![Capsule](docs/images/capsule.png)

![Solari](docs/images/solari.png)

![Screensaver](docs/images/panel-screensaver.png)

![Card when a game ends](docs/images/card.png)

</details>

## What it does

- **In game**: FPS, frame rhythm, temperatures, usage, clock speeds, memory, power, ping and packet loss
- **After the game**: a card with your averages and an estimate of what held you back, plus the history of your sessions
- **Clock**: split-flap, with timer, alarm and a ticking sound you can switch off
- **Music**: the song playing in the Spotify app, shown in the HUD, the panel and the screensaver. Pause or skip from the panel or with the shortcuts, no sign-in needed
- **Alerts**: heat, full memory, stutters, lost packets. They stay off until you turn them on
- **Your look**: ready-made palettes, colors taken from the game, a different look for each game
- **Screensaver**: six styles, two per theme, with a large clock and your values. It starts just before Windows turns the screen off, never during a game or a video. Set it up in **More**
- **Updates**: when a new version is out, the HUD asks if you want it. It installs only if you say yes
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
| Ctrl+Alt+M | pause or resume the music |
| Ctrl+Alt+, | previous song |
| Ctrl+Alt+. | next song |

You can change them in **More**. The music ones work only while Spotify is open. Settings are saved in `%APPDATA%\HUD\hud.ini`.

## Linux (experimental)

![The HUD on a Linux desktop, with sample data](docs/images/linux.png)

**This version has had little testing.** I do not have a Linux PC, so I could only try it in a virtual machine: never with a real graphics card, a Steam game or a Steam Deck. The picture shows sample data.

If something does not work, [open an issue](https://github.com/LossoMarco/minimal-rust-hud/issues): any report is welcome, and we will try to fix the bugs. Please say which distribution, desktop, graphics card and game you use.

1. Download `hud-linux-x86_64` from [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Allow it to run, from the file's properties or with `chmod +x hud-linux-x86_64`.
3. Open it. FPS work right away, without administrator rights or drivers.

- You need a 64-bit Intel or AMD PC and a system from 2020 or later, such as Ubuntu 20.04 or Debian 11, with X11, or Wayland with XWayland.
- To change theme, press **Ctrl+Alt+Y**: Ctrl+Alt+T usually opens the terminal.
- Games that draw directly on Wayland do not show FPS. On Wayland, the shortcuts may not respond outside games.
- GNOME has no icon near the clock: quit from **More**.
- Music has only been tried with a simulated Spotify, and the cover is not shown.
- To uninstall, turn off **Start at login**, quit, then delete the file and `~/.config/hud`, where the settings are.

The next three sections are about Windows.

## How light it is

| In game | CPU | RAM | GPU | FPS lost |
|---|---|---|---|---|
| Blocks | 0.01% | 30 MB | 0% | < 1% |
| Capsule | 0.01% | 31 MB | 0% | < 1% |
| Solari | 0.2% | 32 MB | 0% | < 1% |
| Expanded, with charts | 0.35% | 38 MB | 0% | < 1% |

Measured on a Ryzen 7 7800X3D and an RTX 5070, with the real app and a simulated game at 120–144 fps. CPU is the share of the whole processor, RAM is what Task Manager shows.

The HUD is drawn by the CPU and updates once a second, so it does not take the graphics card away from the game. The FPS lost are an average, within the margin of error of the test. With the charts open, the slowest frames (1% low) dropped by up to 6%.

With the screensaver open, CPU goes from 0.2% to 2.1% depending on the style, and RAM is about 60 MB. Music adds about 2 MB.

## Good to know

- GPU power is available on NVIDIA cards only. With AMD and Intel, power is that of the CPU alone.
- CPU temperature and power are available on AMD Ryzen only.
- RAM speed is the one set in the BIOS: it does not change while you play. If it is lower than expected, XMP or EXPO may be off.
- In exclusive full screen, used by some older games, the overlay may not appear: use borderless mode.
- Anti-cheat compatibility has not been verified. PawnIO is a kernel driver: if in doubt, do not install it.

## Uninstall

1. If **Start with Windows** is on, turn it off in the panel: this removes the scheduled task and the copy in `C:\Program Files\HUD`.
2. Quit the HUD from its icon near the clock, then delete `hud.exe`, `%APPDATA%\HUD` and, if it is still there, `C:\Program Files\HUD`.
3. If you installed PawnIO and no other program uses it, remove it from **Settings > Apps** in Windows.

## Privacy

No account, no telemetry: your settings and sessions stay on your PC. While an online game is running, the HUD sends one empty ping per second to the game's server, or to the nearest point that answers, to measure the delay. To stop it, turn off **Ping** and the **Packet loss** alert. The driver button starts the PawnIO download, only when you press it. With **Music** on, the HUD asks the system what Spotify is playing: nothing is saved or sent.

Once a day the HUD asks GitHub whether there is a new version, without sending anything about you or your PC. To stop it, turn off **Check for updates** in **More**. Copies installed with winget do not check: winget updates them.

Full text: [Privacy policy](PRIVACY.md).

## Code signing policy

The current releases are not signed yet. Signing through SignPath Foundation is planned. Once it is active: free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- Committers, reviewers and approvers: [Marco Losso](https://github.com/LossoMarco)
- Signed files are built by [GitHub Actions](.github/workflows/release.yml) from the code in this repository, and each release is approved by hand
- Privacy policy: see [PRIVACY.md](PRIVACY.md)

## Build

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licenses of bundled components

- Archivo, Figtree: [OFL 1.1](assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](LICENSE) © 2026 Marco Losso
