# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · **Türkçe** · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Windows oyunları için hafif bir performans katmanı: FPS, sıcaklıklar, kullanım, bellek ve güç.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Renkleri tamamen düzenlenebilen iki tema: Bloklar ve Kapsül
- 1 ile 60 saniye arası ortalamalar, minimum ve maksimum ile; FPS her zaman anlıktır
- İstasyonlardaki Solari panolarından esinlenen yapraklı saat
- İstediğin konum, boyut ve saydamlık; genişletilebilir canlı grafikler
- Son oyun oturumunun özeti
- Enjeksiyon yok: tıklamaları geçiren ayrı bir pencere

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Kurulum

Windows 10 / 11, 64 bit

1. `hud.exe` dosyasını Releases sayfasından indir veya kendin derle ve aç.
2. **FPS ve CPU sıcaklığını etkinleştir** düğmesine bas. Uygulama yönetici olarak yeniden başlar; Windows kare saymak için bunu gerektirir.
3. AMD Ryzen işlemcilerin sıcaklığı ve gücü için **CPU sıcaklığı sürücüsünü yükle** düğmesine bas. Üçüncü taraf bir sürücü olan [PawnIO](https://pawnio.eu) kurulur.

## Kısayollar

| | |
|---|---|
| Ctrl+Alt+T | temayı değiştir |
| Ctrl+Alt+G | genişlet veya küçült |
| Ctrl+Alt+H | göster veya gizle |
| Ctrl+Alt+P | paneli aç |

Panelde çalıştırmak için kısayola, değiştirmek için yanındaki kaleme tıkla. Ayarlar `%APPDATA%\HUD\hud.ini` dosyasındadır.

## Bilinmesi gerekenler

- GPU gücü yalnızca NVIDIA ile görünür. AMD ve Intel'de yalnızca CPU gücü gösterilir.
- CPU sıcaklığı ve gücü yalnızca AMD Ryzen ile görünür.
- Bazı eski oyunların özel tam ekran modunda katman görünmeyebilir: kenarlıksız modu kullan.
- Hile önleme sistemleriyle uyumluluk doğrulanmadı. PawnIO bir çekirdek sürücüsüdür: emin değilsen kurma.

## Derleme

Rust (MSVC):

```
cargo test
cargo build --release
```

## Dahil edilen bileşenlerin lisansları

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
