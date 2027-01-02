# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · **Français** · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay de performances léger pour les jeux Windows, avec une version expérimentale pour Linux. Un seul petit fichier, rien à installer.

![Minimal Rust HUD](images/overlay.gif)

## Trois thèmes

**Blocs**

![Blocs](images/overlay-blocks.png)

**Capsule**

![Capsule](images/overlay-capsule.png)

**Solari**. Un tableau des départs. Il est grand, il est donc idéal sur un second écran.

![Solari](images/overlay-solari.png)

## Économiseur d'écran

![Économiseur d'écran](images/screensaver.png)

<details>
<summary>Plus de captures</summary>

![Panneau, Blocs](images/panel.png)

![Panneau, Capsule](images/panel-capsule.png)

![Panneau, Solari](images/panel-solari.png)

![Capsule](images/capsule.png)

![Solari](images/solari.png)

![Économiseur d'écran](images/panel-screensaver.png)

![Carte en fin de partie](images/card.png)

</details>

## Ce qu'il fait

- **En jeu** : FPS, rythme des images, températures, utilisation, fréquences, mémoire, consommation, ping et paquets perdus
- **Après la partie** : une carte avec vos moyennes et une estimation de ce qui vous a freiné, plus l'historique des sessions
- **Horloge** : à palettes, avec minuteur, alarme et un tic-tac que vous pouvez couper
- **Musique** : le titre en cours dans l'application Spotify, affiché dans le HUD, le panneau et l'économiseur d'écran. Pause et changement de titre depuis le panneau ou avec les raccourcis, sans connexion à un compte
- **Alertes** : chaleur, mémoire pleine, saccades, paquets perdus. Elles restent désactivées tant que vous ne les activez pas
- **Votre style** : palettes prêtes, couleurs tirées du jeu, un aspect différent pour chaque jeu
- **Économiseur d'écran** : six styles, deux par thème, avec une grande horloge et vos valeurs. Il démarre juste avant que Windows éteigne l'écran, jamais pendant un jeu ou une vidéo. Il se règle dans **Plus**
- **Mises à jour** : quand une nouvelle version sort, le HUD vous demande si vous la voulez. Il ne l'installe que si vous acceptez
- **Aucune injection** : c'est une fenêtre séparée qui laisse passer les clics

## Guide rapide

1. **Ouvrez-le.** Téléchargez `hud.exe` depuis [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) et lancez-le. Il faut Windows 10 / 11, 64 bits. Le fichier n'est pas signé : Windows peut afficher un avertissement.
2. **Activez les FPS.** Appuyez sur **Activer FPS et température CPU**. L'application redémarre en administrateur, ce que Windows exige pour compter les images.
3. **Un CPU AMD Ryzen ?** Appuyez sur **Installer le pilote de température CPU** pour voir sa température et sa consommation. Cela installe [PawnIO](https://pawnio.eu), un pilote tiers.
4. **Personnalisez-le.** Dans **Aspect**, choisissez le thème, les valeurs et les couleurs. Quand le panneau est ouvert, déplacez le HUD où vous voulez, même sur un autre écran.
5. **Jouez.** Le HUD trouve le jeu tout seul. Si vous jouez au moins une minute, la carte apparaît quand vous fermez le jeu.

| Raccourcis | |
|---|---|
| Ctrl+Alt+T | changer de thème |
| Ctrl+Alt+G | agrandir ou réduire |
| Ctrl+Alt+H | afficher ou masquer |
| Ctrl+Alt+P | ouvrir le panneau |
| Ctrl+Alt+M | mettre en pause ou reprendre la musique |
| Ctrl+Alt+, | titre précédent |
| Ctrl+Alt+. | titre suivant |

Ils se modifient dans **Plus**. Ceux de la musique ne fonctionnent que lorsque Spotify est ouvert. Les réglages sont dans `%APPDATA%\HUD\hud.ini`.

## Linux (expérimental)

![Le HUD sur un bureau Linux, avec des données d'exemple](images/linux.png)

**Cette version a été peu testée.** Je n'ai pas de PC Linux, je n'ai donc pu l'essayer que dans une machine virtuelle : jamais avec une vraie carte graphique, un jeu Steam ou un Steam Deck. L'image montre des données d'exemple.

Si quelque chose ne fonctionne pas, [ouvrez un ticket](https://github.com/LossoMarco/minimal-rust-hud/issues) : tous les retours sont les bienvenus, et nous essaierons de corriger les bugs. Indiquez la distribution, le bureau, la carte graphique et le jeu que vous utilisez.

1. Téléchargez `hud-linux-x86_64` depuis [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Rendez-le exécutable, depuis les propriétés du fichier ou avec `chmod +x hud-linux-x86_64`.
3. Ouvrez-le. Les FPS fonctionnent tout de suite, sans droits d'administrateur ni pilote.

- Il faut un PC Intel ou AMD 64 bits et un système de 2020 ou plus récent, comme Ubuntu 20.04 ou Debian 11, avec X11, ou Wayland avec XWayland.
- Pour changer de thème, appuyez sur **Ctrl+Alt+Y** : Ctrl+Alt+T ouvre en général le terminal.
- Les jeux qui dessinent directement sur Wayland n'affichent pas les FPS. Sous Wayland, les raccourcis peuvent ne pas répondre hors des jeux.
- GNOME n'a pas d'icône près de l'horloge : quittez depuis **Plus**.
- La musique n'a été essayée qu'avec un Spotify simulé, et la pochette ne s'affiche pas.
- Pour désinstaller, désactivez **Lancer à la connexion**, quittez, puis supprimez le fichier et `~/.config/hud`, où sont les réglages.

Les trois sections suivantes concernent Windows.

## Son impact

| En jeu | CPU | RAM | GPU | FPS perdus |
|---|---|---|---|---|
| Blocs | 0,01 % | 30 Mo | 0 % | < 1 % |
| Capsule | 0,01 % | 31 Mo | 0 % | < 1 % |
| Solari | 0,2 % | 32 Mo | 0 % | < 1 % |
| Agrandi, avec les courbes | 0,35 % | 38 Mo | 0 % | < 1 % |

Mesures sur Ryzen 7 7800X3D et RTX 5070, avec la vraie application et un jeu simulé à 120–144 fps. Le CPU est la part du processeur entier, la RAM est celle affichée par le Gestionnaire des tâches.

Le HUD est dessiné par le CPU et s'actualise une fois par seconde : il ne prend pas la carte graphique au jeu. Les FPS perdus sont une moyenne, dans la marge d'erreur du test. Avec les courbes ouvertes, les images les plus lentes (1 % bas) ont baissé de 6 % au maximum.

Avec l'économiseur d'écran ouvert, le CPU va de 0,2 % à 2,1 % selon le style, et la RAM est d'environ 60 Mo. La musique ajoute environ 2 Mo.

## À savoir

- La consommation du GPU n'est disponible qu'avec NVIDIA. Avec AMD et Intel, c'est celle du CPU seul.
- La température et la consommation du CPU ne sont disponibles qu'avec AMD Ryzen.
- La vitesse de la RAM est celle réglée dans le BIOS : elle ne change pas pendant le jeu. Si elle est plus basse que prévu, XMP ou EXPO est peut-être désactivé.
- En plein écran exclusif, utilisé par certains anciens jeux, l'overlay peut ne pas apparaître : utilisez le mode sans bordure.
- La compatibilité avec les anti-triche n'a pas été vérifiée. PawnIO est un pilote noyau : en cas de doute, ne l'installez pas.

## Désinstaller

1. Si **Lancer avec Windows** est activé, désactivez-le dans le panneau : cela supprime la tâche planifiée et la copie dans `C:\Program Files\HUD`.
2. Quittez le HUD depuis son icône près de l'horloge, puis supprimez `hud.exe`, `%APPDATA%\HUD` et, s'il existe encore, `C:\Program Files\HUD`.
3. Si vous avez installé PawnIO et qu'aucun autre programme ne l'utilise, retirez-le dans **Paramètres > Applications** de Windows.

## Confidentialité

Aucun compte, aucune télémétrie : réglages et sessions restent sur votre PC. Pendant un jeu en ligne, le HUD envoie un ping vide par seconde au serveur du jeu, ou au point le plus proche qui répond, pour mesurer le délai. Pour l'arrêter, désactivez **Ping** et l'alerte **Paquets perdus**. Le bouton du pilote lance le téléchargement de PawnIO, uniquement quand vous le pressez. Avec **Musique** activé, le HUD demande au système ce que joue Spotify : rien n'est enregistré ni envoyé.

Une fois par jour, le HUD demande à GitHub s'il existe une nouvelle version, sans rien envoyer sur vous ou votre PC. Pour l'arrêter, désactivez **Chercher les mises à jour** dans **Plus**. Les copies installées avec winget ne vérifient pas : winget les met à jour.

Texte complet, en anglais : [politique de confidentialité](../PRIVACY.md).

Signature du code : [Code signing policy](../README.md#code-signing-policy) (en anglais).

## Compilation

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licences des composants inclus

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
