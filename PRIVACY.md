# Privacy policy

Minimal Rust HUD, last updated 2 January 2027.

Minimal Rust HUD has no account, no telemetry and no ads. The developer does not receive any data from the app. What the app saves stays on your PC.

## What is saved on your PC

Everything is in `%APPDATA%\HUD` (on Linux, `~/.config/hud`), as plain text:

- **Settings**: theme, colors, values to show, position, shortcuts, alerts, timer and alarm, screensaver and update options. If you save a look for a game, a file with the name of its program is added.
- **History of your sessions**, up to 200: name of the game, date, duration, FPS, temperatures, power and an estimate of what limited the game.

If you turn on **Start with Windows**, a copy of the app is placed in `C:\Program Files\HUD` and a scheduled task is created for your Windows user. On Linux, **Start at login** only adds the file `minimal-rust-hud.desktop` to `~/.config/autostart`.

## What is read but not saved

- Usage, temperatures, clock speeds, memory and power of your PC, and the frames that reach the screen, to show them.
- The program in the foreground and files already on your disk (Steam, Xbox, program icon), to recognize the game and take its colors.
- While a game is running with **Ping** or the **Packet loss** alert on: the address of the servers the game talks to and the number of packets. The content of the packets is not read.
- With **Music** on, in the HUD or in the screensaver: title, artist, cover, position and state of the song in the Spotify app. The app asks the operating system for them and does not connect to Spotify or to your account. Other programs that play audio are ignored.
- The time of your last mouse or keyboard input, to know when to start the screensaver. What you type is not recorded, and the screen is not captured.

## What goes over the network

- **Ping**: during an online game, one empty ping per second to the game's server. If it does not answer, the app looks for the point closest to the server that does, and pings that one. As with any connection, whoever receives it can see your IP address. To stop it, turn off **Ping** and the **Packet loss** alert.
- **Updates**: once a day, a request to GitHub for the latest version. An update is downloaded only if you agree. GitHub sees your IP address and the name of the app, and handles them under the [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement). To stop it, turn off **Check for updates** in **More**. Copies installed with winget do not check.
- **CPU temperature driver**: only if you press its button, Windows Package Manager downloads [PawnIO](https://pawnio.eu), or its website opens. PawnIO is made by a third party.

Nothing is sold or shared with anyone else.

## How to delete your data

Quit the app and delete `%APPDATA%\HUD`, or `~/.config/hud` on Linux. The steps to remove everything are in [Uninstall](README.md#uninstall) for Windows and in [Linux](README.md#linux-experimental).

## Changes and questions

If the app changes how it handles data, this page is updated too, and its history is public in this repository. For questions, open an [issue](https://github.com/LossoMarco/minimal-rust-hud/issues). Issues are public, so do not include personal information.
