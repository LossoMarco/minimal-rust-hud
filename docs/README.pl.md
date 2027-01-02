# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · **Polski** · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Lekka nakładka wydajności do gier w Windows, z eksperymentalną wersją dla systemu Linux. Jeden mały plik, bez instalacji.

![Minimal Rust HUD](images/overlay.gif)

## Trzy motywy

**Bloki**

![Bloki](images/overlay-blocks.png)

**Kapsuła**

![Kapsuła](images/overlay-capsule.png)

**Solari**. Dworcowa tablica odjazdów. Jest duża, więc najlepiej wygląda na drugim ekranie.

![Solari](images/overlay-solari.png)

## Wygaszacz ekranu

![Wygaszacz ekranu](images/screensaver.png)

<details>
<summary>Więcej zrzutów ekranu</summary>

![Panel, Bloki](images/panel.png)

![Panel, Kapsuła](images/panel-capsule.png)

![Panel, Solari](images/panel-solari.png)

![Kapsuła](images/capsule.png)

![Solari](images/solari.png)

![Wygaszacz ekranu](images/panel-screensaver.png)

![Kartka po zakończeniu gry](images/card.png)

</details>

## Co potrafi

- **W grze**: FPS, rytm klatek, temperatury, użycie, taktowanie, pamięć, pobór mocy, ping i utrata pakietów
- **Po grze**: kartka ze średnimi i szacunkiem, co hamowało, oraz historia sesji
- **Zegar**: klapkowy, z minutnikiem, budzikiem i tykaniem, które można wyłączyć
- **Muzyka**: utwór odtwarzany w aplikacji Spotify, widoczny w HUD, panelu i wygaszaczu ekranu. Pauza i zmiana utworu z panelu lub skrótami, bez logowania
- **Alerty**: wysoka temperatura, pełna pamięć, przycięcia, utracone pakiety. Są wyłączone, dopóki ich nie włączysz
- **Twój wygląd**: gotowe palety, kolory z gry, inny wygląd dla każdej gry
- **Wygaszacz ekranu**: sześć stylów, po dwa na motyw, z dużym zegarem i twoimi wartościami. Włącza się tuż przed wyłączeniem ekranu przez Windows, nigdy podczas gry ani filmu. Ustawisz go w zakładce **Więcej**
- **Aktualizacje**: gdy wyjdzie nowa wersja, HUD zapyta, czy ją chcesz. Zainstaluje ją tylko za twoją zgodą
- **Bez wstrzykiwania**: to osobne okno, które przepuszcza kliknięcia

## Szybki start

1. **Otwórz.** Pobierz `hud.exe` z [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) i uruchom. Potrzebny jest Windows 10 / 11, 64 bity. Plik nie jest podpisany, więc Windows może pokazać ostrzeżenie.
2. **Włącz FPS.** Naciśnij **Włącz FPS i temperaturę CPU**. Aplikacja uruchomi się ponownie jako administrator, czego Windows wymaga do liczenia klatek.
3. **Procesor AMD Ryzen?** Naciśnij **Zainstaluj sterownik temperatury CPU**, aby widzieć jego temperaturę i pobór mocy. Zainstaluje to [PawnIO](https://pawnio.eu), sterownik innej firmy.
4. **Dopasuj.** W zakładce **Wygląd** wybierz motyw, wartości i kolory. Przy otwartym panelu przeciągnij HUD, gdzie chcesz, także na inny ekran.
5. **Graj.** HUD sam znajdzie grę. Jeśli pograsz co najmniej minutę, po zamknięciu gry pojawi się kartka.

| Skróty | |
|---|---|
| Ctrl+Alt+T | zmień motyw |
| Ctrl+Alt+G | rozwiń lub zwiń |
| Ctrl+Alt+H | pokaż lub ukryj |
| Ctrl+Alt+P | otwórz panel |
| Ctrl+Alt+M | wstrzymaj lub wznów muzykę |
| Ctrl+Alt+, | poprzedni utwór |
| Ctrl+Alt+. | następny utwór |

Zmienisz je w zakładce **Więcej**. Skróty muzyki działają tylko przy otwartym Spotify. Ustawienia są w `%APPDATA%\HUD\hud.ini`.

## Linux (wersja eksperymentalna)

![HUD na pulpicie systemu Linux, z przykładowymi danymi](images/linux.png)

**Ta wersja była mało testowana.** Nie mam komputera z Linuksem, więc udało się ją sprawdzić tylko w maszynie wirtualnej: nigdy z prawdziwą kartą graficzną, grą ze Steama ani Steam Deckiem. Obraz pokazuje przykładowe dane.

Jeśli coś nie działa, [otwórz zgłoszenie](https://github.com/LossoMarco/minimal-rust-hud/issues): każde jest mile widziane, a błędy postaramy się naprawić. Podaj dystrybucję, środowisko graficzne, kartę graficzną i grę.

1. Pobierz `hud-linux-x86_64` z [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Nadaj mu prawo uruchamiania, we właściwościach pliku lub poleceniem `chmod +x hud-linux-x86_64`.
3. Otwórz. FPS działa od razu, bez uprawnień administratora i sterowników.

- Potrzebny jest 64-bitowy komputer z procesorem Intel lub AMD i system z 2020 roku lub nowszy, np. Ubuntu 20.04 lub Debian 11, z X11 albo Wayland z XWayland.
- Motyw zmienisz skrótem **Ctrl+Alt+Y**: Ctrl+Alt+T zwykle otwiera terminal.
- Gry rysujące bezpośrednio w Waylandzie nie pokazują FPS. W Waylandzie skróty mogą nie działać poza grami.
- GNOME nie ma ikony przy zegarze: zamknij HUD w zakładce **Więcej**.
- Muzykę sprawdzono tylko z symulowanym Spotify, a okładka nie jest wyświetlana.
- Aby odinstalować, wyłącz **Uruchamiaj po zalogowaniu**, zamknij HUD i usuń plik oraz `~/.config/hud`, gdzie są ustawienia.

Kolejne trzy sekcje dotyczą Windows.

## Jak mało zużywa

| W grze | CPU | RAM | GPU | Strata FPS |
|---|---|---|---|---|
| Bloki | 0,01% | 30 MB | 0% | < 1% |
| Kapsuła | 0,01% | 31 MB | 0% | < 1% |
| Solari | 0,2% | 32 MB | 0% | < 1% |
| Rozwinięty, z wykresami | 0,35% | 38 MB | 0% | < 1% |

Pomiar na Ryzen 7 7800X3D i RTX 5070, z prawdziwą aplikacją i symulowaną grą przy 120–144 fps. CPU to udział w całym procesorze, RAM to wartość z Menedżera zadań.

HUD jest rysowany przez CPU i odświeżany raz na sekundę, więc nie odbiera grze karty graficznej. Strata FPS to średnia, mieści się w granicach błędu pomiaru. Przy otwartych wykresach najwolniejsze klatki (1% low) spadły o maksymalnie 6%.

Przy otwartym wygaszaczu CPU to od 0,2% do 2,1% zależnie od stylu, a RAM około 60 MB. Muzyka zajmuje dodatkowo około 2 MB.

## Warto wiedzieć

- Pobór mocy GPU jest dostępny tylko dla kart NVIDIA. Dla AMD i Intel widać tylko pobór CPU.
- Temperatura i pobór mocy CPU są dostępne tylko dla AMD Ryzen.
- Szybkość RAM to wartość ustawiona w BIOS-ie: nie zmienia się podczas gry. Jeśli jest niższa niż powinna, XMP lub EXPO może być wyłączone.
- W wyłącznym trybie pełnoekranowym niektórych starszych gier nakładka może się nie pojawić: użyj trybu bez ramek.
- Zgodność z systemami anti-cheat nie została sprawdzona. PawnIO to sterownik jądra: w razie wątpliwości nie instaluj go.

## Odinstalowanie

1. Jeśli opcja **Uruchamiaj z Windows** jest włączona, wyłącz ją w panelu: usuwa to zaplanowane zadanie i kopię w `C:\Program Files\HUD`.
2. Zakończ HUD z ikony obok zegara, a potem usuń `hud.exe`, `%APPDATA%\HUD` i, jeśli nadal istnieje, `C:\Program Files\HUD`.
3. Jeśli zainstalowałeś PawnIO i nie używa go żaden inny program, usuń go w **Ustawienia > Aplikacje** systemu Windows.

## Prywatność

Bez konta, bez telemetrii: ustawienia i sesje zostają na twoim komputerze. Podczas gry online HUD wysyła jeden pusty ping na sekundę do serwera gry lub do najbliższego punktu, który odpowiada, aby zmierzyć opóźnienie. Aby to zatrzymać, wyłącz **Ping** i alert **Utrata pakietów**. Przycisk sterownika rozpoczyna pobieranie PawnIO, tylko gdy go naciśniesz. Gdy **Muzyka** jest włączona, HUD pyta system, co gra Spotify: niczego nie zapisuje ani nie wysyła.

Raz dziennie HUD pyta GitHub, czy jest nowa wersja, nie wysyłając niczego o tobie ani o twoim komputerze. Aby to zatrzymać, wyłącz **Szukaj aktualizacji** w zakładce **Więcej**. Kopie zainstalowane przez winget nie sprawdzają: aktualizuje je winget.

Pełny tekst po angielsku: [polityka prywatności](../PRIVACY.md).

Podpis kodu: [Code signing policy](../README.md#code-signing-policy) (po angielsku).

## Kompilacja

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licencje dołączonych komponentów

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
