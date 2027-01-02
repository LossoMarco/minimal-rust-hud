# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · **Türkçe** · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Windows oyunları için hafif bir performans katmanı; Linux için deneysel bir sürümü de var. Tek küçük dosya, kurulum yok.

![Minimal Rust HUD](images/overlay.gif)

## Üç tema

**Bloklar**

![Bloklar](images/overlay-blocks.png)

**Kapsül**

![Kapsül](images/overlay-capsule.png)

**Solari**. Bir istasyon kalkış panosu. Büyüktür, bu yüzden en güzel ikinci ekranda durur.

![Solari](images/overlay-solari.png)

## Ekran koruyucu

![Ekran koruyucu](images/screensaver.png)

<details>
<summary>Diğer ekran görüntüleri</summary>

![Panel, Bloklar](images/panel.png)

![Panel, Kapsül](images/panel-capsule.png)

![Panel, Solari](images/panel-solari.png)

![Kapsül](images/capsule.png)

![Solari](images/solari.png)

![Ekran koruyucu](images/panel-screensaver.png)

![Oyun bitince kart](images/card.png)

</details>

## Neler yapar

- **Oyunda**: FPS, kare ritmi, sıcaklıklar, kullanım, saat hızları, bellek, güç, ping ve paket kaybı
- **Oyundan sonra**: ortalamaların ve seni neyin yavaşlattığına dair tahminle bir kart, ayrıca oturum geçmişi
- **Saat**: yapraklı, sayaç, alarm ve kapatabileceğin bir tik tak sesiyle
- **Müzik**: Spotify uygulamasında çalan parça; HUD'da, panelde ve ekran koruyucuda görünür. Panelden veya kısayollarla duraklatabilir ya da parça değiştirebilirsin, oturum açman gerekmez
- **Uyarılar**: sıcaklık, dolu bellek, takılmalar, kayıp paketler. Sen açana kadar kapalıdır
- **Senin görünümün**: hazır renkler, oyundan alınan renkler, her oyun için ayrı görünüm
- **Ekran koruyucu**: her tema için iki olmak üzere altı stil, büyük bir saat ve senin değerlerin. Windows ekranı kapatmadan hemen önce başlar, oyun veya video sırasında asla başlamaz. **Diğer** sekmesinden ayarlanır
- **Güncellemeler**: yeni sürüm çıkınca HUD isteyip istemediğini sorar. Yalnızca evet dersen yükler
- **Enjeksiyon yok**: tıklamaları geçiren ayrı bir penceredir

## Hızlı kılavuz

1. **Aç.** `hud.exe` dosyasını [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) sayfasından indir ve çalıştır. Windows 10 / 11, 64 bit gerekir. Dosya imzalı değildir, bu yüzden Windows uyarı gösterebilir.
2. **FPS'yi aç.** **FPS ve CPU sıcaklığını etkinleştir** düğmesine bas. Uygulama yönetici olarak yeniden başlar; Windows kareleri saymak için bunu ister.
3. **AMD Ryzen işlemci mi?** Sıcaklığını ve gücünü görmek için **CPU sıcaklığı sürücüsünü yükle** düğmesine bas. Üçüncü taraf bir sürücü olan [PawnIO](https://pawnio.eu) yüklenir.
4. **Kendine göre ayarla.** **Görünüm** sekmesinde temayı, değerleri ve renkleri seç. Panel açıkken HUD'u istediğin yere, başka bir ekrana bile sürükle.
5. **Oyna.** HUD oyunu kendisi bulur. En az bir dakika oynarsan, oyunu kapatınca kart görünür.

| Kısayollar | |
|---|---|
| Ctrl+Alt+T | temayı değiştir |
| Ctrl+Alt+G | genişlet veya küçült |
| Ctrl+Alt+H | göster veya gizle |
| Ctrl+Alt+P | paneli aç |
| Ctrl+Alt+M | müziği duraklat veya sürdür |
| Ctrl+Alt+, | önceki parça |
| Ctrl+Alt+. | sonraki parça |

**Diğer** sekmesinden değiştirebilirsin. Müzik kısayolları yalnızca Spotify açıkken çalışır. Ayarlar `%APPDATA%\HUD\hud.ini` dosyasındadır.

## Linux (deneysel)

![Örnek verilerle bir Linux masaüstünde HUD](images/linux.png)

**Bu sürüm az test edildi.** Linux bilgisayarım yok, bu yüzden onu yalnızca sanal makinede deneyebildim: gerçek bir ekran kartıyla, bir Steam oyunuyla veya Steam Deck ile hiç denenmedi. Görselde örnek veriler var.

Bir şey çalışmazsa [bir issue aç](https://github.com/LossoMarco/minimal-rust-hud/issues): her bildirim memnuniyetle karşılanır, hataları düzeltmeye çalışacağız. Kullandığın dağıtımı, masaüstünü, ekran kartını ve oyunu yaz.

1. `hud-linux-x86_64` dosyasını [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) sayfasından indir.
2. Dosyanın özelliklerinden veya `chmod +x hud-linux-x86_64` komutuyla çalıştırılabilir yap.
3. Aç. FPS hemen çalışır; yönetici izni veya sürücü gerekmez.

- 64 bit Intel veya AMD bir bilgisayar ve Ubuntu 20.04 ya da Debian 11 gibi 2020 veya sonrası bir sistem gerekir; X11 veya XWayland'li Wayland ile.
- Temayı değiştirmek için **Ctrl+Alt+Y** kullan: Ctrl+Alt+T genellikle terminali açar.
- Doğrudan Wayland üzerinde çizen oyunlar FPS göstermez. Wayland'de kısayollar oyun dışında yanıt vermeyebilir.
- GNOME'da saatin yanında simge yoktur: **Diğer** sekmesinden çık.
- Müzik yalnızca simüle edilmiş bir Spotify ile denendi ve kapak gösterilmez.
- Kaldırmak için **Oturum açılınca başlat** seçeneğini kapat, çık, sonra dosyayı ve ayarların bulunduğu `~/.config/hud` klasörünü sil.

Sonraki üç bölüm Windows içindir.

## Ne kadar hafif

| Oyunda | CPU | RAM | GPU | FPS kaybı |
|---|---|---|---|---|
| Bloklar | %0,01 | 30 MB | %0 | < %1 |
| Kapsül | %0,01 | 31 MB | %0 | < %1 |
| Solari | %0,2 | 32 MB | %0 | < %1 |
| Genişletilmiş, grafiklerle | %0,35 | 38 MB | %0 | < %1 |

Ryzen 7 7800X3D ve RTX 5070 üzerinde, gerçek uygulama ve 120–144 fps'lik benzetilmiş bir oyunla ölçüldü. CPU, tüm işlemcideki paydır; RAM, Görev Yöneticisi'nin gösterdiği değerdir.

HUD'u CPU çizer ve saniyede bir yeniler, bu yüzden ekran kartını oyunun elinden almaz. FPS kaybı ortalamadır ve testin hata payı içindedir. Grafikler açıkken en yavaş kareler (%1 düşük) en fazla %6 düştü.

Ekran koruyucu açıkken CPU, stile göre %0,2 ile %2,1 arasındadır; RAM yaklaşık 60 MB'dır. Müzik yaklaşık 2 MB ekler.

## Bilinmesi gerekenler

- GPU gücü yalnızca NVIDIA ile görünür. AMD ve Intel'de yalnızca CPU gücü gösterilir.
- CPU sıcaklığı ve gücü yalnızca AMD Ryzen ile görünür.
- RAM hızı BIOS'ta ayarlanan hızdır: oyun sırasında değişmez. Beklenenden düşükse XMP veya EXPO kapalı olabilir.
- Bazı eski oyunların özel tam ekran modunda katman görünmeyebilir: kenarlıksız modu kullan.
- Hile önleme sistemleriyle uyumluluk doğrulanmadı. PawnIO bir çekirdek sürücüsüdür: emin değilsen kurma.

## Kaldırma

1. **Windows ile başlat** açıksa panelden kapat: zamanlanmış görevi ve `C:\Program Files\HUD` içindeki kopyayı siler.
2. Saatin yanındaki simgesinden HUD'dan çık, sonra `hud.exe` dosyasını, `%APPDATA%\HUD` klasörünü ve hâlâ duruyorsa `C:\Program Files\HUD` klasörünü sil.
3. PawnIO'yu kurduysan ve başka bir program kullanmıyorsa Windows'ta **Ayarlar > Uygulamalar** bölümünden kaldır.

## Gizlilik

Hesap yok, telemetri yok: ayarlar ve oturumlar bilgisayarında kalır. Çevrimiçi bir oyun sırasında HUD, gecikmeyi ölçmek için oyunun sunucusuna veya yanıt veren en yakın noktaya saniyede bir boş ping gönderir. Durdurmak için **Ping** değerini ve **Paket kaybı** uyarısını kapat. Sürücü düğmesi PawnIO indirmesini yalnızca sen bastığında başlatır. **Müzik** açıkken HUD, Spotify'da ne çaldığını sisteme sorar: hiçbir şey kaydedilmez veya gönderilmez.

HUD günde bir kez GitHub'a yeni sürüm olup olmadığını sorar; senin veya bilgisayarın hakkında hiçbir şey göndermez. Durdurmak için **Diğer** sekmesinde **Güncellemeleri ara** seçeneğini kapat. winget ile yüklenen kopyalar denetlemez: onları winget günceller.

Tam metin (İngilizce): [gizlilik politikası](../PRIVACY.md).

Kod imzalama: [Code signing policy](../README.md#code-signing-policy) (İngilizce).

## Derleme

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Dahil edilen bileşenlerin lisansları

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
