# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · **简体中文**

适用于 Windows 游戏的轻量级性能悬浮层：FPS、温度、占用率、内存和功耗。

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- “方块”和“胶囊”两种主题，颜色均可自定义
- 1 到 60 秒的平均值，并显示最小值和最大值；FPS 始终为实时数值
- 翻页时钟，灵感来自火车站的 Solari 翻牌显示屏
- 位置、大小和透明度随意调整；可展开查看实时图表
- 上次游戏会话的汇总
- 不注入游戏：独立窗口，鼠标点击可穿透

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## 安装

Windows 10 / 11, 64 bit

1. 从 Releases 页面下载 `hud.exe`，或自行编译，然后打开。
2. 点击**启用 FPS 和 CPU 温度**。应用会以管理员身份重新启动，这是 Windows 统计帧数的要求。
3. 如需 AMD Ryzen CPU 的温度和功耗，请点击**安装 CPU 温度驱动**。这会安装第三方驱动 [PawnIO](https://pawnio.eu)。

## 快捷键

| | |
|---|---|
| Ctrl+Alt+T | 切换主题 |
| Ctrl+Alt+G | 展开或收起 |
| Ctrl+Alt+H | 显示或隐藏 |
| Ctrl+Alt+P | 打开面板 |

在面板中点击快捷键即可执行，点击旁边的铅笔可修改。设置保存在 `%APPDATA%\HUD\hud.ini`。

## 须知

- GPU 功耗仅支持 NVIDIA。使用 AMD 和 Intel 显卡时只显示 CPU 功耗。
- CPU 温度和功耗仅支持 AMD Ryzen。
- 在部分老游戏的独占全屏模式下，悬浮层可能不显示：请使用无边框模式。
- 尚未验证与反作弊系统的兼容性。PawnIO 是内核驱动：如有疑虑，请勿安装。

## 编译

Rust (MSVC):

```
cargo test
cargo build --release
```

## 内含组件的许可证

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
