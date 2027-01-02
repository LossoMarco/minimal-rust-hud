# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · **简体中文**

适用于 Windows 游戏的轻量性能悬浮窗，另有 Linux 实验版。只有一个小文件，无需安装。

![Minimal Rust HUD](images/overlay.gif)

## 三种主题

**方块**

![方块](images/overlay-blocks.png)

**胶囊**

![胶囊](images/overlay-capsule.png)

**Solari**. 车站翻牌发车屏。它比较大，最适合放在第二块屏幕上。

![Solari](images/overlay-solari.png)

## 屏幕保护

![屏幕保护](images/screensaver.png)

<details>
<summary>更多截图</summary>

![面板, 方块](images/panel.png)

![面板, 胶囊](images/panel-capsule.png)

![面板, Solari](images/panel-solari.png)

![胶囊](images/capsule.png)

![Solari](images/solari.png)

![屏幕保护](images/panel-screensaver.png)

![游戏结束时显示卡片](images/card.png)

</details>

## 功能

- **游戏中**：FPS、帧节奏、温度、占用、频率、内存、功耗、ping 和丢包
- **游戏结束后**：一张卡片，显示平均值和对瓶颈的估计；还有历史记录
- **时钟**：翻牌式，带计时器、闹钟和可关闭的滴答声
- **音乐**：在 HUD、面板和屏幕保护中显示 Spotify 应用正在播放的歌曲。可在面板中或用快捷键暂停和切歌，无需登录
- **提醒**：过热、内存已满、卡顿、丢包。默认关闭，由你开启
- **你的外观**：现成配色、取自游戏的颜色、每个游戏单独的外观
- **屏幕保护**：六种样式，每个主题两种，带大时钟和你选的数值。在 Windows 关闭屏幕前启动，游戏或播放视频时不会启动。可在 **更多** 中设置
- **更新**：有新版本时，HUD 会询问你是否需要。只有你同意才会安装
- **无注入**：它是一个独立窗口，点击会穿透过去

## 快速指南

1. **打开。** 从 [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) 下载 `hud.exe` 并运行。需要 64 位 Windows 10 / 11。文件没有签名，Windows 可能会显示警告。
2. **开启 FPS。** 点击 **启用 FPS 和 CPU 温度**。应用会以管理员身份重新启动，这是 Windows 统计帧数的要求。
3. **AMD Ryzen 处理器？** 点击 **安装 CPU 温度驱动** 即可查看温度和功耗。它会安装第三方驱动 [PawnIO](https://pawnio.eu)。
4. **调成你喜欢的样子。** 在 **外观** 中选择主题、数值和颜色。面板打开时，可以把 HUD 拖到任意位置，包括另一块屏幕。
5. **开始游戏。** HUD 会自动识别游戏。至少玩一分钟，关闭游戏时就会显示卡片。

| 快捷键 | |
|---|---|
| Ctrl+Alt+T | 切换主题 |
| Ctrl+Alt+G | 展开或收起 |
| Ctrl+Alt+H | 显示或隐藏 |
| Ctrl+Alt+P | 打开面板 |
| Ctrl+Alt+M | 暂停或继续音乐 |
| Ctrl+Alt+, | 上一首 |
| Ctrl+Alt+. | 下一首 |

可在 **更多** 中修改。音乐快捷键仅在 Spotify 打开时有效。设置保存在 `%APPDATA%\HUD\hud.ini`。

## Linux（实验版）

![Linux 桌面上的 HUD（示例数据）](images/linux.png)

**此版本测试很少。** 我没有 Linux 电脑，只能在虚拟机中试用：从未在真实显卡、Steam 游戏或 Steam Deck 上运行过。图中为示例数据。

如果有问题，请[提交 issue](https://github.com/LossoMarco/minimal-rust-hud/issues)：欢迎任何反馈，我们会尽力修复。请注明你使用的发行版、桌面环境、显卡和游戏。

1. 从 [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) 下载 `hud-linux-x86_64`。
2. 在文件属性中允许执行，或运行 `chmod +x hud-linux-x86_64`。
3. 打开即可。FPS 立即可用，不需要管理员权限或驱动。

- 需要 64 位 Intel 或 AMD 电脑，以及 2020 年或更新的系统，例如 Ubuntu 20.04 或 Debian 11，使用 X11，或带有 XWayland 的 Wayland。
- 切换主题请按 **Ctrl+Alt+Y**：Ctrl+Alt+T 通常会打开终端。
- 直接在 Wayland 上绘制的游戏不显示 FPS。在 Wayland 下，快捷键在游戏之外可能没有响应。
- GNOME 的时钟旁没有图标：请在 **更多** 中退出。
- 音乐功能只用模拟的 Spotify 试过，并且不显示封面。
- 卸载时，先关闭 **登录时启动** 并退出，然后删除该文件和保存设置的 `~/.config/hud`。

接下来的三节针对 Windows。

## 有多轻量

| 游戏中 | CPU | RAM | GPU | FPS 损失 |
|---|---|---|---|---|
| 方块 | 0.01% | 30 MB | 0% | < 1% |
| 胶囊 | 0.01% | 31 MB | 0% | < 1% |
| Solari | 0.2% | 32 MB | 0% | < 1% |
| 展开，带图表 | 0.35% | 38 MB | 0% | < 1% |

在 Ryzen 7 7800X3D 和 RTX 5070 上，用真实应用和120–144 fps 的模拟游戏测得。CPU 为占整个处理器的比例，RAM 为任务管理器显示的数值。

HUD 由 CPU 绘制，每秒更新一次，因此显卡可以留给游戏。FPS 损失为平均值，在测试误差范围内。打开图表时，最慢的帧（1% low）最多下降 6%。

屏幕保护打开时，CPU 占用因样式而异，为 0.2% 到 2.1%，内存约 60 MB。音乐会多占用约 2 MB。

## 须知

- GPU 功耗仅支持 NVIDIA。使用 AMD 和 Intel 显卡时只显示 CPU 功耗。
- CPU 温度和功耗仅支持 AMD Ryzen。
- 内存频率是 BIOS 中设置的值，游戏时不会变化。如果低于预期，可能是 XMP 或 EXPO 未开启。
- 在部分老游戏的独占全屏模式下，悬浮层可能不显示：请使用无边框模式。
- 尚未验证与反作弊系统的兼容性。PawnIO 是内核驱动：如有疑虑，请勿安装。

## 卸载

1. 如果已开启 **随 Windows 启动**，请在面板中关闭：这会删除计划任务和 `C:\Program Files\HUD` 中的副本。
2. 通过时钟旁的图标退出 HUD，然后删除 `hud.exe`、`%APPDATA%\HUD`，以及仍然存在的 `C:\Program Files\HUD`。
3. 如果安装过 PawnIO 且没有其他程序使用它，请在 Windows 的 **设置 > 应用** 中将其卸载。

## 隐私

无需账号，没有遥测：设置和游戏记录只保存在你的电脑上。在线游戏期间，HUD 每秒向游戏服务器（或最近的有响应的节点）发送一个空的 ping 来测量延迟。如需停止，请关闭 **Ping** 和 **丢包** 提醒。驱动按钮只有在你点击时才会开始下载 PawnIO。开启 **音乐** 时，HUD 会向系统询问 Spotify 正在播放什么：不保存，也不发送。

HUD 每天向 GitHub 询问一次是否有新版本，不会发送任何关于你或电脑的信息。如需停止，请在 **更多** 中关闭 **检查更新**。通过 winget 安装的版本不会检查，由 winget 更新。

完整内容（英文）：[隐私政策](../PRIVACY.md)

代码签名：[Code signing policy](../README.md#code-signing-policy)（英文）

## 编译

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## 内含组件的许可证

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
