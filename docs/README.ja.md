# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · **日本語** · [简体中文](README.zh-CN.md)

Windowsゲーム用の軽量なパフォーマンスオーバーレイ。Linux用の試験版もあります。小さなファイル1つだけで、インストール不要です。

![Minimal Rust HUD](images/overlay.gif)

## 3つのテーマ

**ブロック**

![ブロック](images/overlay-blocks.png)

**カプセル**

![カプセル](images/overlay-capsule.png)

**Solari**. 駅の発車案内板のようなテーマです。大きいので、セカンドスクリーンでの表示が最適です。

![Solari](images/overlay-solari.png)

## スクリーンセーバー

![スクリーンセーバー](images/screensaver.png)

<details>
<summary>その他のスクリーンショット</summary>

![パネル, ブロック](images/panel.png)

![パネル, カプセル](images/panel-capsule.png)

![パネル, Solari](images/panel-solari.png)

![カプセル](images/capsule.png)

![Solari](images/solari.png)

![スクリーンセーバー](images/panel-screensaver.png)

![ゲーム終了時のカード](images/card.png)

</details>

## できること

- **ゲーム中**：FPS、フレームのリズム、温度、使用率、クロック、メモリ、消費電力、ping、パケットロス
- **ゲーム終了後**：平均値と、何が上限になっていたかの推定を載せたカード。セッションの履歴も残ります
- **時計**：パタパタ式。タイマー、アラーム、オフにできる動作音付き
- **音楽**：Spotifyアプリで再生中の曲を、HUD、パネル、スクリーンセーバーに表示します。一時停止や曲の移動は、パネルまたはショートカットでできます。ログインは不要です
- **通知**：高温、メモリ満杯、カクつき、パケットロス。オンにするまでは表示されません
- **好みの外観**：用意された配色、ゲームから取った色、ゲームごとの外観
- **スクリーンセーバー**：テーマごとに2つ、全6スタイル。大きな時計と選んだ項目を表示します。Windowsが画面を消す直前に始まり、ゲーム中や動画の再生中には始まりません。設定は **その他** にあります
- **更新**：新しいバージョンが出ると、更新するかどうかをHUDが確認します。同意したときだけインストールします
- **インジェクションなし**：クリックを通す独立したウィンドウです

## クイックガイド

1. **開く。** [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) から `hud.exe` をダウンロードして実行します。Windows 10 / 11（64ビット）が必要です。署名がないため、Windowsが警告を表示することがあります。
2. **FPSを有効にする。** **FPSとCPU温度を有効にする** を押します。フレームを数えるためにWindowsが求めるので、アプリは管理者として再起動します。
3. **AMD Ryzenの場合。** 温度と消費電力を見るには **CPU温度ドライバーをインストール** を押します。サードパーティ製ドライバーの [PawnIO](https://pawnio.eu) がインストールされます。
4. **好みに合わせる。** **外観** でテーマ、項目、色を選びます。パネルを開いている間は、HUDを好きな場所へ、別の画面へもドラッグできます。
5. **プレイする。** HUDはゲームを自動で見つけます。1分以上プレイすると、ゲームを閉じたときにカードが表示されます。

| ショートカット | |
|---|---|
| Ctrl+Alt+T | テーマを変更 |
| Ctrl+Alt+G | 拡大・縮小 |
| Ctrl+Alt+H | 表示・非表示 |
| Ctrl+Alt+P | パネルを開く |
| Ctrl+Alt+M | 音楽を一時停止・再開 |
| Ctrl+Alt+, | 前の曲 |
| Ctrl+Alt+. | 次の曲 |

**その他** で変更できます。音楽のショートカットは、Spotifyが開いている間だけ使えます。設定は `%APPDATA%\HUD\hud.ini` に保存されます。

## Linux（試験版）

![Linuxデスクトップ上のHUD（サンプルデータ）](images/linux.png)

**この版はあまりテストされていません。** Linux PCを持っていないため、仮想マシンでしか試せていません。実際のグラフィックカード、Steamのゲーム、Steam Deckでは一度も動かしていません。画像はサンプルデータです。

うまく動かないときは [issueを作成](https://github.com/LossoMarco/minimal-rust-hud/issues) してください。どんな報告も歓迎し、不具合の修正に努めます。お使いのディストリビューション、デスクトップ環境、グラフィックカード、ゲームも書いてください。

1. [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) から `hud-linux-x86_64` をダウンロードします。
2. ファイルのプロパティか `chmod +x hud-linux-x86_64` で実行を許可します。
3. 開きます。FPSはすぐに表示され、管理者権限もドライバーも不要です。

- 64ビットのIntelまたはAMDのPCと、Ubuntu 20.04やDebian 11など2020年以降のシステムが必要です。X11、またはXWaylandのあるWaylandで動きます。
- テーマの変更は **Ctrl+Alt+Y** です。Ctrl+Alt+Tは多くの環境でターミナルを開きます。
- Waylandに直接描画するゲームではFPSが表示されません。Waylandでは、ゲーム以外でショートカットが効かないことがあります。
- GNOMEでは時計の近くにアイコンが出ません。**その他** から終了してください。
- 音楽は模擬のSpotifyでしか試していません。ジャケット画像は表示されません。
- アンインストールするには、**ログイン時に起動** をオフにして終了し、ファイルと、設定のある `~/.config/hud` を削除します。

次の3つの項目はWindows向けです。

## 軽さ

| ゲーム中 | CPU | RAM | GPU | FPSの低下 |
|---|---|---|---|---|
| ブロック | 0.01% | 30 MB | 0% | < 1% |
| カプセル | 0.01% | 31 MB | 0% | < 1% |
| Solari | 0.2% | 32 MB | 0% | < 1% |
| 拡大表示（グラフ付き） | 0.35% | 38 MB | 0% | < 1% |

Ryzen 7 7800X3DとRTX 5070で、実際のアプリと120～144 fpsの模擬ゲームを使って測定。CPUはプロセッサ全体に対する割合、RAMはタスクマネージャーに表示される値です。

HUDの描画はCPUが行い、更新は1秒に1回です。そのため、グラフィックカードはゲームに任せられます。FPSの低下は平均値で、測定誤差の範囲内です。グラフを開いた状態では、最も遅いフレーム（1% low）が最大6%低下しました。

スクリーンセーバーの表示中は、CPUがスタイルにより0.2%～2.1%、RAMが約60 MBです。音楽の表示で約2 MB増えます。

## 注意点

- GPUの消費電力はNVIDIAでのみ表示できます。AMDとIntelではCPUのみの値です。
- CPUの温度と消費電力はAMD Ryzenでのみ表示できます。
- RAMの速度はBIOSで設定された値で、ゲーム中は変わりません。想定より低い場合は、XMPまたはEXPOがオフになっている可能性があります。
- 一部の古いゲームの排他的フルスクリーンでは表示されないことがあります。ボーダーレスモードを使ってください。
- アンチチートとの互換性は未確認です。PawnIOはカーネルドライバーです。不安な場合はインストールしないでください。

## アンインストール

1. **Windowsと同時に起動** がオンの場合は、パネルでオフにします。スケジュールされたタスクと `C:\Program Files\HUD` のコピーが削除されます。
2. 時計の近くのアイコンからHUDを終了し、`hud.exe`、`%APPDATA%\HUD`、残っていれば `C:\Program Files\HUD` を削除します。
3. PawnIOをインストールしていて、ほかのプログラムが使っていない場合は、Windowsの **設定 > アプリ** から削除します。

## プライバシー

アカウントもテレメトリもありません。設定とセッションはPC内にのみ保存されます。オンラインゲーム中は、遅延を測るために、ゲームのサーバーまたは応答する最も近い地点へ空のpingを1秒に1回送信します。止めるには **Ping** と **パケットロス** の通知をオフにしてください。ドライバーのボタンは、押したときだけPawnIOのダウンロードを開始します。**音楽** がオンのときは、Spotifyで何が再生中かをシステムに問い合わせます。保存も送信もしません。

HUDは1日1回、新しいバージョンがあるかをGitHubに問い合わせます。あなたやPCに関する情報は送りません。止めるには **その他** の **更新を確認** をオフにしてください。wingetでインストールした場合は確認せず、wingetが更新します。

全文（英語）：[プライバシーポリシー](../PRIVACY.md)

コード署名: [Code signing policy](../README.md#code-signing-policy)（英語）

## ビルド

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## 同梱コンポーネントのライセンス

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
