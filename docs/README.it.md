# Minimal Rust HUD

[English](../README.md) · **Italiano** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay leggero per i giochi su Windows, con una versione sperimentale per Linux. Un solo file piccolo, niente da installare.

![Minimal Rust HUD](images/overlay.gif)

## Tre temi

**Blocchi**

![Blocchi](images/overlay-blocks.png)

**Capsula**

![Capsula](images/overlay-capsule.png)

**Solari**. Un tabellone delle partenze. È grande, quindi dà il meglio su un secondo schermo.

![Solari](images/overlay-solari.png)

## Salvaschermo

![Salvaschermo](images/screensaver.png)

<details>
<summary>Altre schermate</summary>

![Pannello, Blocchi](images/panel.png)

![Pannello, Capsula](images/panel-capsule.png)

![Pannello, Solari](images/panel-solari.png)

![Capsula](images/capsule.png)

![Solari](images/solari.png)

![Salvaschermo](images/panel-screensaver.png)

![Cartolina a fine partita](images/card.png)

</details>

## Cosa fa

- **In gioco**: FPS, ritmo dei fotogrammi, temperature, utilizzo, frequenze, memoria, consumi, ping e pacchetti persi
- **A fine partita**: una cartolina con le medie e una stima di cosa ti ha frenato, più lo storico delle sessioni
- **Orologio**: a palette, con timer, sveglia e un ticchettio che puoi spegnere
- **Musica**: il brano in corso nell'app di Spotify, nella HUD, nel pannello e nel salvaschermo. Pausa e cambio brano dal pannello o con le scorciatoie, senza fare accessi
- **Avvisi**: calore, memoria piena, scatti, pacchetti persi. Sono spenti finché non li attivi
- **Il tuo aspetto**: combinazioni pronte, colori presi dal gioco, un aspetto diverso per ogni gioco
- **Salvaschermo**: sei stili, due per tema, con un grande orologio e i tuoi valori. Parte poco prima che Windows spenga lo schermo, mai durante un gioco o un video. Si regola in **Altro**
- **Aggiornamenti**: quando esce una versione nuova, la HUD ti chiede se la vuoi. La installa solo se dici di sì
- **Nessuna iniezione**: è una finestra separata che lascia passare i clic

## Guida rapida

1. **Aprilo.** Scarica `hud.exe` da [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) e avvialo. Serve Windows 10 / 11, 64 bit. Il file non è firmato, quindi Windows può mostrare un avviso.
2. **Accendi gli FPS.** Premi **Attiva FPS e temperatura CPU**. L'app riparte come amministratore: Windows lo richiede per contare i fotogrammi.
3. **Hai una CPU AMD Ryzen?** Premi **Installa il driver per la temperatura CPU** per vederne temperatura e consumo. Installa [PawnIO](https://pawnio.eu), un driver di terze parti.
4. **Rendilo tuo.** In **Aspetto** scegli tema, valori e colori. Con il pannello aperto trascina la HUD dove vuoi, anche su un altro schermo.
5. **Gioca.** La HUD trova il gioco da sola. Se giochi per almeno un minuto, quando chiudi il gioco compare la cartolina.

| Scorciatoie | |
|---|---|
| Ctrl+Alt+T | cambia tema |
| Ctrl+Alt+G | espandi o riduci |
| Ctrl+Alt+H | mostra o nascondi |
| Ctrl+Alt+P | apri il pannello |
| Ctrl+Alt+M | pausa o riprendi la musica |
| Ctrl+Alt+, | brano precedente |
| Ctrl+Alt+. | brano successivo |

Si cambiano in **Altro**. Quelle della musica valgono solo con Spotify aperto. Le impostazioni sono in `%APPDATA%\HUD\hud.ini`.

## Linux (sperimentale)

![La HUD su un desktop Linux, con dati di esempio](images/linux.png)

**Questa versione è stata provata poco.** Non ho un PC Linux, quindi ho potuto provarla solo in una macchina virtuale: mai con una scheda grafica vera, un gioco di Steam o uno Steam Deck. La foto mostra dati di esempio.

Se qualcosa non funziona, [apri una segnalazione](https://github.com/LossoMarco/minimal-rust-hud/issues): sono tutte gradite, e cercheremo di correggere i bug. Scrivi quali distribuzione, desktop, scheda grafica e gioco usi.

1. Scarica `hud-linux-x86_64` da [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Rendilo eseguibile, dalle proprietà del file o con `chmod +x hud-linux-x86_64`.
3. Aprilo. Gli FPS funzionano subito, senza permessi di amministratore né driver.

- Servono un PC Intel o AMD a 64 bit e un sistema del 2020 o più recente, come Ubuntu 20.04 o Debian 11, con X11, oppure Wayland con XWayland.
- Per cambiare tema premi **Ctrl+Alt+Y**: Ctrl+Alt+T di solito apre il terminale.
- I giochi che disegnano direttamente su Wayland non mostrano gli FPS. Su Wayland le scorciatoie possono non rispondere fuori dai giochi.
- Su GNOME non c'è l'icona vicino all'orologio: esci da **Altro**.
- La musica è stata provata solo con uno Spotify simulato, e la copertina non si vede.
- Per disinstallare spegni **Avvia all'accesso**, esci, poi cancella il file e `~/.config/hud`, dove sono le impostazioni.

Le prossime tre sezioni riguardano Windows.

## Quanto pesa

| In gioco | CPU | RAM | GPU | FPS persi |
|---|---|---|---|---|
| Blocchi | 0,01% | 30 MB | 0% | < 1% |
| Capsula | 0,01% | 31 MB | 0% | < 1% |
| Solari | 0,2% | 32 MB | 0% | < 1% |
| Espansa, con i grafici | 0,35% | 38 MB | 0% | < 1% |

Misure su Ryzen 7 7800X3D e RTX 5070, con l'app vera e un gioco simulato a 120–144 fps. La CPU è la quota dell'intero processore, la RAM è quella che mostra Gestione attività.

La HUD è disegnata dalla CPU e si aggiorna una volta al secondo: così non toglie la scheda grafica al gioco. Gli FPS persi sono una media, entro il margine di errore della prova. Con i grafici aperti i fotogrammi più lenti (1% bassi) sono calati fino al 6%.

Con il salvaschermo aperto la CPU va dallo 0,2% al 2,1% secondo lo stile, e la RAM è circa 60 MB. La musica aggiunge circa 2 MB.

## Da sapere

- Il consumo della GPU è disponibile solo con NVIDIA. Con AMD e Intel il consumo è quello della sola CPU.
- Temperatura e consumo della CPU sono disponibili solo con AMD Ryzen.
- La velocità della RAM è quella impostata nel BIOS: non cambia mentre giochi. Se è più bassa del previsto, XMP o EXPO potrebbe essere spento.
- Nello schermo intero esclusivo di alcuni vecchi giochi l'overlay può non vedersi: usa la finestra senza bordi.
- La compatibilità con gli anti-cheat non è stata verificata. PawnIO è un driver di sistema: nel dubbio non installarlo.

## Disinstallare

1. Se **Avvia con Windows** è acceso, spegnilo nel pannello: toglie l'attività pianificata e la copia in `C:\Program Files\HUD`.
2. Esci dalla HUD dall'icona vicino all'orologio, poi cancella `hud.exe`, `%APPDATA%\HUD` e, se c'è ancora, `C:\Program Files\HUD`.
3. Se hai installato PawnIO e nessun altro programma lo usa, toglilo da **Impostazioni > App** di Windows.

## Privacy

Nessun account, nessuna telemetria: impostazioni e sessioni restano sul tuo PC. Durante un gioco online la HUD manda un ping vuoto al secondo al server del gioco, o al punto più vicino che risponde, per misurare il ritardo. Per fermarlo spegni **Ping** e l'avviso **Pacchetti persi**. Il pulsante del driver avvia il download di PawnIO, solo quando lo premi. Con **Musica** acceso, la HUD chiede al sistema cosa suona Spotify: non salva e non manda nulla.

Una volta al giorno la HUD chiede a GitHub se c'è una versione nuova, senza mandare nulla su di te o sul tuo PC. Per fermarla spegni **Cerca aggiornamenti** in **Altro**. Le copie installate con winget non controllano: le aggiorna winget.

Testo completo, in inglese: [informativa sulla privacy](../PRIVACY.md).

Firma del codice: [Code signing policy](../README.md#code-signing-policy) (in inglese).

## Compilare

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licenze dei componenti inclusi

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
