# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Español** · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay ligero para juegos de Windows: FPS, temperaturas, uso, memoria y consumo.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Dos temas, Bloques y Cápsula, con colores totalmente editables
- Medias de 1 a 60 segundos, con mínimo y máximo; los FPS son siempre en tiempo real
- Un reloj de paletas, inspirado en los paneles Solari de las estaciones
- Posición, tamaño y transparencia a tu gusto; gráficas en directo ampliables
- Resumen de la última sesión de juego
- Sin inyección: es una ventana aparte que deja pasar los clics

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Instalación

Windows 10 / 11, 64 bit

1. Descarga `hud.exe` de la página Releases, o compílalo, y ábrelo.
2. Pulsa **Activar FPS y temperatura CPU**. La aplicación se reinicia como administrador, algo que Windows exige para contar fotogramas.
3. Para la temperatura y el consumo de las CPU AMD Ryzen, pulsa **Instalar el controlador de temperatura CPU**. Instala [PawnIO](https://pawnio.eu), un controlador de terceros.

## Atajos

| | |
|---|---|
| Ctrl+Alt+T | cambiar tema |
| Ctrl+Alt+G | ampliar o reducir |
| Ctrl+Alt+H | mostrar u ocultar |
| Ctrl+Alt+P | abrir el panel |

En el panel, haz clic en un atajo para ejecutarlo o en el lápiz de al lado para cambiarlo. Los ajustes están en `%APPDATA%\HUD\hud.ini`.

## Conviene saber

- El consumo de la GPU solo está disponible con NVIDIA. Con AMD e Intel se muestra solo el de la CPU.
- La temperatura y el consumo de la CPU solo están disponibles con AMD Ryzen.
- En la pantalla completa exclusiva de algunos juegos antiguos el overlay puede no verse: usa el modo sin bordes.
- La compatibilidad con los sistemas antitrampas no se ha verificado. PawnIO es un controlador del núcleo: en caso de duda, no lo instales.

## Compilar

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licencias de los componentes incluidos

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
