# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · **Français** · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay léger pour les jeux Windows : FPS, températures, utilisation, mémoire et consommation.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Deux thèmes, Blocs et Capsule, aux couleurs entièrement modifiables
- Moyennes de 1 à 60 secondes, avec minimum et maximum ; les FPS sont toujours en temps réel
- Une horloge à palettes, inspirée des tableaux Solari des gares
- Position, taille et transparence au choix ; graphiques en direct
- Résumé de la dernière session de jeu
- Aucune injection : une fenêtre séparée qui laisse passer les clics

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Installation

Windows 10 / 11, 64 bit

1. Téléchargez `hud.exe` depuis la page Releases, ou compilez-le, puis ouvrez-le.
2. Cliquez sur **Activer FPS et température CPU**. L'application redémarre en administrateur, ce que Windows exige pour compter les images.
3. Pour la température et la consommation des CPU AMD Ryzen, cliquez sur **Installer le pilote de température CPU**. Cela installe [PawnIO](https://pawnio.eu), un pilote tiers.

## Raccourcis

| | |
|---|---|
| Ctrl+Alt+T | changer de thème |
| Ctrl+Alt+G | agrandir ou réduire |
| Ctrl+Alt+H | afficher ou masquer |
| Ctrl+Alt+P | ouvrir le panneau |

Dans le panneau, cliquez sur un raccourci pour l'exécuter, ou sur le crayon à côté pour le modifier. Les réglages sont dans `%APPDATA%\HUD\hud.ini`.

## À savoir

- La consommation du GPU n'est disponible qu'avec NVIDIA. Avec AMD et Intel, c'est celle du CPU seul.
- La température et la consommation du CPU ne sont disponibles qu'avec AMD Ryzen.
- En plein écran exclusif, utilisé par certains anciens jeux, l'overlay peut ne pas apparaître : utilisez le mode sans bordure.
- La compatibilité avec les anti-triche n'a pas été vérifiée. PawnIO est un pilote noyau : en cas de doute, ne l'installez pas.

## Compilation

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licences des composants inclus

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
