# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · **Nederlands** · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Een lichte prestatie-overlay voor games op Windows, met een experimentele versie voor Linux. Eén klein bestand, niets te installeren.

![Minimal Rust HUD](images/overlay.gif)

## Drie thema's

**Blokken**

![Blokken](images/overlay-blocks.png)

**Capsule**

![Capsule](images/overlay-capsule.png)

**Solari**. Een vertrekbord van een station. Het is groot en komt dus het best tot zijn recht op een tweede scherm.

![Solari](images/overlay-solari.png)

## Schermbeveiliging

![Schermbeveiliging](images/screensaver.png)

<details>
<summary>Meer schermafbeeldingen</summary>

![Paneel, Blokken](images/panel.png)

![Paneel, Capsule](images/panel-capsule.png)

![Paneel, Solari](images/panel-solari.png)

![Capsule](images/capsule.png)

![Solari](images/solari.png)

![Schermbeveiliging](images/panel-screensaver.png)

![Kaart na het spelen](images/card.png)

</details>

## Wat het doet

- **Tijdens het spelen**: FPS, beeldritme, temperaturen, gebruik, kloksnelheden, geheugen, verbruik, ping en pakketverlies
- **Na het spelen**: een kaart met je gemiddelden en een schatting van wat je afremde, plus de historie van je sessies
- **Klok**: met klapcijfers, timer, wekker en getik dat je kunt uitzetten
- **Muziek**: het nummer dat in de Spotify-app speelt, in de HUD, het paneel en de schermbeveiliging. Pauzeren en overslaan doe je in het paneel of met de sneltoetsen, zonder in te loggen
- **Meldingen**: hitte, vol geheugen, haperingen, verloren pakketten. Ze staan uit tot je ze aanzet
- **Jouw uiterlijk**: kant-en-klare kleuren, kleuren uit het spel, een ander uiterlijk per spel
- **Schermbeveiliging**: zes stijlen, twee per thema, met een grote klok en jouw waarden. Hij start vlak voordat Windows het scherm uitzet, nooit tijdens een spel of video. Je stelt hem in onder **Meer**
- **Updates**: als er een nieuwe versie is, vraagt de HUD of je die wilt. Hij installeert alleen als je ja zegt
- **Geen injectie**: het is een apart venster dat klikken doorlaat

## Snelle gids

1. **Open het.** Download `hud.exe` van [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) en start het. Je hebt Windows 10 / 11, 64-bits nodig. Het bestand is niet ondertekend, dus Windows kan een waarschuwing tonen.
2. **Zet FPS aan.** Druk op **FPS en CPU-temperatuur inschakelen**. De app start opnieuw als administrator; dat vereist Windows om beelden te tellen.
3. **AMD Ryzen-CPU?** Druk op **Stuurprogramma CPU-temperatuur installeren** om temperatuur en verbruik te zien. Dit installeert [PawnIO](https://pawnio.eu), een stuurprogramma van derden.
4. **Maak het eigen.** Kies onder **Uiterlijk** thema, waarden en kleuren. Sleep met het paneel open de HUD waarheen je wilt, ook naar een ander scherm.
5. **Speel.** De HUD vindt het spel vanzelf. Speel je minstens een minuut, dan verschijnt de kaart als je het spel sluit.

| Sneltoetsen | |
|---|---|
| Ctrl+Alt+T | thema wijzigen |
| Ctrl+Alt+G | uit- of invouwen |
| Ctrl+Alt+H | tonen of verbergen |
| Ctrl+Alt+P | paneel openen |
| Ctrl+Alt+M | muziek pauzeren of hervatten |
| Ctrl+Alt+, | vorig nummer |
| Ctrl+Alt+. | volgend nummer |

Je wijzigt ze onder **Meer**. Die voor de muziek werken alleen als Spotify open is. De instellingen staan in `%APPDATA%\HUD\hud.ini`.

## Linux (experimenteel)

![De HUD op een Linux-bureaublad, met voorbeeldgegevens](images/linux.png)

**Deze versie is weinig getest.** Ik heb geen Linux-pc en kon haar alleen in een virtuele machine proberen: nooit met een echte videokaart, een Steam-game of een Steam Deck. De afbeelding toont voorbeeldgegevens.

Werkt er iets niet, [open dan een issue](https://github.com/LossoMarco/minimal-rust-hud/issues): elke melding is welkom en we proberen de fouten te verhelpen. Vermeld je distributie, bureaublad, videokaart en game.

1. Download `hud-linux-x86_64` van [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Maak het uitvoerbaar, via de bestandseigenschappen of met `chmod +x hud-linux-x86_64`.
3. Open het. FPS werkt meteen, zonder beheerdersrechten of stuurprogramma's.

- Je hebt een 64-bits Intel- of AMD-pc nodig en een systeem uit 2020 of later, zoals Ubuntu 20.04 of Debian 11, met X11, of Wayland met XWayland.
- Het thema wijzig je met **Ctrl+Alt+Y**: Ctrl+Alt+T opent meestal de terminal.
- Games die rechtstreeks op Wayland tekenen, tonen geen FPS. Op Wayland reageren de sneltoetsen buiten games mogelijk niet.
- GNOME heeft geen pictogram bij de klok: sluit af via **Meer**.
- De muziek is alleen geprobeerd met een gesimuleerde Spotify, en de hoes wordt niet getoond.
- Verwijderen: zet **Starten bij aanmelden** uit, sluit af en verwijder het bestand en `~/.config/hud`, waar de instellingen staan.

De volgende drie delen gaan over Windows.

## Zo licht is het

| Tijdens het spelen | CPU | RAM | GPU | FPS-verlies |
|---|---|---|---|---|
| Blokken | 0,01% | 30 MB | 0% | < 1% |
| Capsule | 0,01% | 31 MB | 0% | < 1% |
| Solari | 0,2% | 32 MB | 0% | < 1% |
| Uitgevouwen, met grafieken | 0,35% | 38 MB | 0% | < 1% |

Gemeten op een Ryzen 7 7800X3D met een RTX 5070, met de echte app en een gesimuleerd spel op 120–144 fps. CPU is het aandeel van de hele processor, RAM is wat Taakbeheer toont.

De HUD wordt door de CPU getekend en één keer per seconde bijgewerkt, dus het spel houdt de videokaart voor zich. Het FPS-verlies is een gemiddelde en valt binnen de foutmarge van de test. Met de grafieken open daalden de traagste beelden (1% laag) met hoogstens 6%.

Met de schermbeveiliging open gebruikt de CPU 0,2% tot 2,1%, afhankelijk van de stijl, en is het RAM-gebruik ongeveer 60 MB. De muziek kost ongeveer 2 MB extra.

## Goed om te weten

- GPU-verbruik is alleen beschikbaar met NVIDIA. Met AMD en Intel zie je alleen het CPU-verbruik.
- CPU-temperatuur en -verbruik zijn alleen beschikbaar met AMD Ryzen.
- De RAM-snelheid is die uit het BIOS: ze verandert niet tijdens het spelen. Is ze lager dan verwacht, dan staat XMP of EXPO misschien uit.
- In exclusief volledig scherm van sommige oudere spellen verschijnt de overlay mogelijk niet: gebruik de randloze modus.
- Compatibiliteit met anti-cheat is niet gecontroleerd. PawnIO is een kernelstuurprogramma: installeer het bij twijfel niet.

## Verwijderen

1. Staat **Starten met Windows** aan, zet het dan uit in het paneel: dat verwijdert de geplande taak en de kopie in `C:\Program Files\HUD`.
2. Sluit de HUD af via het pictogram naast de klok en verwijder daarna `hud.exe`, `%APPDATA%\HUD` en, als die er nog is, `C:\Program Files\HUD`.
3. Heb je PawnIO geïnstalleerd en gebruikt geen ander programma het, verwijder het dan in Windows via **Instellingen > Apps**.

## Privacy

Geen account, geen telemetrie: instellingen en sessies blijven op je pc. Tijdens een online spel stuurt de HUD één lege ping per seconde naar de spelserver, of naar het dichtstbijzijnde punt dat antwoordt, om de vertraging te meten. Zet **Ping** en de melding **Pakketverlies** uit om dit te stoppen. De knop voor het stuurprogramma start de download van PawnIO, alleen als je erop drukt. Met **Muziek** aan vraagt de HUD aan het systeem wat Spotify speelt: er wordt niets opgeslagen of verstuurd.

Eén keer per dag vraagt de HUD aan GitHub of er een nieuwe versie is, zonder iets over jou of je pc te sturen. Zet **Zoeken naar updates** onder **Meer** uit om dit te stoppen. Kopieën die met winget zijn geïnstalleerd controleren niet: winget werkt ze bij.

Volledige tekst, in het Engels: [privacybeleid](../PRIVACY.md).

Codeondertekening: [Code signing policy](../README.md#code-signing-policy) (in het Engels).

## Compileren

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licenties van meegeleverde onderdelen

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
