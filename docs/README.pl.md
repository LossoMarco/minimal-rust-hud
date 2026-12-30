# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · **Polski** · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Lekka nakładka do gier w systemie Windows: FPS, temperatury, użycie, pamięć i pobór mocy.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Dwa motywy, Bloki i Kapsuła, z w pełni edytowalnymi kolorami
- Średnie z 1 do 60 sekund, z minimum i maksimum; FPS zawsze na żywo
- Zegar klapkowy inspirowany tablicami Solari z dworców
- Dowolna pozycja, rozmiar i przezroczystość; rozwijane wykresy na żywo
- Podsumowanie ostatniej sesji gry
- Bez wstrzykiwania: osobne okno, które przepuszcza kliknięcia

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Instalacja

Windows 10 / 11, 64 bit

1. Pobierz `hud.exe` ze strony Releases lub skompiluj samodzielnie i otwórz.
2. Naciśnij **Włącz FPS i temperaturę CPU**. Aplikacja uruchomi się ponownie jako administrator, czego Windows wymaga do liczenia klatek.
3. Aby odczytać temperaturę i pobór mocy procesorów AMD Ryzen, naciśnij **Zainstaluj sterownik temperatury CPU**. Zainstaluje to [PawnIO](https://pawnio.eu), sterownik innej firmy.

## Skróty

| | |
|---|---|
| Ctrl+Alt+T | zmień motyw |
| Ctrl+Alt+G | rozwiń lub zwiń |
| Ctrl+Alt+H | pokaż lub ukryj |
| Ctrl+Alt+P | otwórz panel |

W panelu kliknij skrót, aby go wykonać, lub ołówek obok, aby go zmienić. Ustawienia są w `%APPDATA%\HUD\hud.ini`.

## Warto wiedzieć

- Pobór mocy GPU jest dostępny tylko dla kart NVIDIA. Dla AMD i Intel widać tylko pobór CPU.
- Temperatura i pobór mocy CPU są dostępne tylko dla AMD Ryzen.
- W wyłącznym trybie pełnoekranowym niektórych starszych gier nakładka może się nie pojawić: użyj trybu bez ramek.
- Zgodność z systemami anti-cheat nie została sprawdzona. PawnIO to sterownik jądra: w razie wątpliwości nie instaluj go.

## Kompilacja

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licencje dołączonych komponentów

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
