# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · **Русский** · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Лёгкий оверлей для игр в Windows: FPS, температуры, загрузка, память и мощность.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Две темы, «Блоки» и «Капсула», с полностью настраиваемыми цветами
- Средние значения за 1–60 секунд, с минимумом и максимумом; FPS всегда в реальном времени
- Перекидные часы в стиле вокзальных табло Solari
- Любое положение, размер и прозрачность; разворачиваемые графики
- Сводка последней игровой сессии
- Без внедрения в игру: отдельное окно, пропускающее щелчки

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Установка

Windows 10 / 11, 64 bit

1. Скачайте `hud.exe` со страницы Releases или соберите сами и откройте.
2. Нажмите **Включить FPS и температуру CPU**. Приложение перезапустится от имени администратора: Windows требует этого для подсчёта кадров.
3. Для температуры и мощности процессоров AMD Ryzen нажмите **Установить драйвер температуры CPU**. Будет установлен сторонний драйвер [PawnIO](https://pawnio.eu).

## Горячие клавиши

| | |
|---|---|
| Ctrl+Alt+T | сменить тему |
| Ctrl+Alt+G | развернуть или свернуть |
| Ctrl+Alt+H | показать или скрыть |
| Ctrl+Alt+P | открыть панель |

В панели щёлкните сочетание, чтобы выполнить команду, или карандаш рядом, чтобы изменить его. Настройки хранятся в `%APPDATA%\HUD\hud.ini`.

## Полезно знать

- Мощность GPU доступна только для NVIDIA. Для AMD и Intel показывается только мощность CPU.
- Температура и мощность CPU доступны только для AMD Ryzen.
- В эксклюзивном полноэкранном режиме некоторых старых игр оверлей может не отображаться: используйте режим без рамки.
- Совместимость с античитами не проверялась. PawnIO — драйвер уровня ядра: если сомневаетесь, не устанавливайте его.

## Сборка

Rust (MSVC):

```
cargo test
cargo build --release
```

## Лицензии включённых компонентов

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
