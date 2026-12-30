# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · **日本語** · [简体中文](README.zh-CN.md)

Windowsゲーム向けの軽量オーバーレイ。FPS、温度、使用率、メモリ、消費電力を表示します。

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- 色を自由に変えられる2つのテーマ「ブロック」と「カプセル」
- 1〜60秒の平均値と、最小値・最大値。FPSは常にリアルタイム表示
- 駅のソラリー式案内板をイメージした、パタパタ時計
- 位置・サイズ・透明度を自由に設定、拡大するとライブグラフを表示
- 前回のゲームセッションのまとめ
- インジェクションなし。クリックを通す独立したウィンドウです

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## インストール

Windows 10 / 11, 64 bit

1. Releasesページから`hud.exe`をダウンロードするか、自分でビルドして開きます。
2. **FPSとCPU温度を有効にする**を押します。フレーム数の計測にWindowsが必要とするため、管理者として再起動します。
3. AMD Ryzen CPUの温度と消費電力を表示するには、**CPU温度ドライバーをインストール**を押します。サードパーティ製ドライバー[PawnIO](https://pawnio.eu)がインストールされます。

## ショートカット

| | |
|---|---|
| Ctrl+Alt+T | テーマを変更 |
| Ctrl+Alt+G | 拡大・縮小 |
| Ctrl+Alt+H | 表示・非表示 |
| Ctrl+Alt+P | パネルを開く |

パネルでショートカットをクリックすると実行され、横の鉛筆をクリックすると変更できます。設定は`%APPDATA%\HUD\hud.ini`に保存されます。

## 注意点

- GPUの消費電力はNVIDIAでのみ表示できます。AMDとIntelではCPUのみの値です。
- CPUの温度と消費電力はAMD Ryzenでのみ表示できます。
- 一部の古いゲームの排他的フルスクリーンでは表示されないことがあります。ボーダーレスモードを使ってください。
- アンチチートとの互換性は未確認です。PawnIOはカーネルドライバーです。不安な場合はインストールしないでください。

## ビルド

Rust (MSVC):

```
cargo test
cargo build --release
```

## 同梱コンポーネントのライセンス

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
