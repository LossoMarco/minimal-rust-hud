# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Español** · [Português](README.pt.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Un overlay de rendimiento ligero para juegos en Windows, con una versión experimental para Linux. Un solo archivo pequeño, sin instalar nada.

![Minimal Rust HUD](images/overlay.gif)

## Tres temas

**Bloques**

![Bloques](images/overlay-blocks.png)

**Cápsula**

![Cápsula](images/overlay-capsule.png)

**Solari**. Un panel de salidas de estación. Es grande, así que luce más en una segunda pantalla.

![Solari](images/overlay-solari.png)

## Salvapantallas

![Salvapantallas](images/screensaver.png)

<details>
<summary>Más capturas</summary>

![Panel, Bloques](images/panel.png)

![Panel, Cápsula](images/panel-capsule.png)

![Panel, Solari](images/panel-solari.png)

![Cápsula](images/capsule.png)

![Solari](images/solari.png)

![Salvapantallas](images/panel-screensaver.png)

![Tarjeta al acabar la partida](images/card.png)

</details>

## Qué hace

- **En el juego**: FPS, ritmo de fotogramas, temperaturas, uso, frecuencias, memoria, consumo, ping y paquetes perdidos
- **Al terminar**: una tarjeta con tus medias y una estimación de qué te frenó, además del historial de sesiones
- **Reloj**: de paletas, con temporizador, alarma y un tictac que puedes apagar
- **Música**: la canción que suena en la app de Spotify, en el HUD, el panel y el salvapantallas. Pausa o cambia de canción desde el panel o con los atajos, sin iniciar sesión
- **Avisos**: calor, memoria llena, tirones, paquetes perdidos. Están apagados hasta que los actives
- **Tu aspecto**: combinaciones listas, colores tomados del juego, un aspecto distinto para cada juego
- **Salvapantallas**: seis estilos, dos por tema, con un reloj grande y tus valores. Empieza justo antes de que Windows apague la pantalla, nunca durante un juego o un vídeo. Se ajusta en **Más**
- **Actualizaciones**: cuando sale una versión nueva, el HUD te pregunta si la quieres. Solo la instala si dices que sí
- **Sin inyección**: es una ventana aparte que deja pasar los clics

## Guía rápida

1. **Ábrelo.** Descarga `hud.exe` desde [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) y ejecútalo. Necesitas Windows 10 / 11, 64 bits. El archivo no está firmado, así que Windows puede mostrar un aviso.
2. **Activa los FPS.** Pulsa **Activar FPS y temperatura CPU**. La aplicación se reinicia como administrador: Windows lo exige para contar los fotogramas.
3. **¿CPU AMD Ryzen?** Pulsa **Instalar el controlador de temperatura CPU** para ver su temperatura y consumo. Instala [PawnIO](https://pawnio.eu), un controlador de terceros.
4. **Hazlo tuyo.** En **Aspecto** eliges tema, valores y colores. Con el panel abierto, arrastra el HUD adonde quieras, incluso a otra pantalla.
5. **Juega.** El HUD encuentra el juego solo. Si juegas al menos un minuto, al cerrar el juego aparece la tarjeta.

| Atajos | |
|---|---|
| Ctrl+Alt+T | cambiar tema |
| Ctrl+Alt+G | ampliar o reducir |
| Ctrl+Alt+H | mostrar u ocultar |
| Ctrl+Alt+P | abrir el panel |
| Ctrl+Alt+M | pausar o reanudar la música |
| Ctrl+Alt+, | canción anterior |
| Ctrl+Alt+. | canción siguiente |

Se cambian en **Más**. Los de la música solo funcionan con Spotify abierto. Los ajustes se guardan en `%APPDATA%\HUD\hud.ini`.

## Linux (experimental)

![El HUD en un escritorio Linux, con datos de ejemplo](images/linux.png)

**Esta versión se ha probado poco.** No tengo un PC con Linux, así que solo he podido probarla en una máquina virtual: nunca con una tarjeta gráfica real, un juego de Steam o una Steam Deck. La imagen muestra datos de ejemplo.

Si algo no funciona, [abre una incidencia](https://github.com/LossoMarco/minimal-rust-hud/issues): todas son bienvenidas, e intentaremos corregir los errores. Indica qué distribución, escritorio, tarjeta gráfica y juego usas.

1. Descarga `hud-linux-x86_64` desde [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Hazlo ejecutable, desde las propiedades del archivo o con `chmod +x hud-linux-x86_64`.
3. Ábrelo. Los FPS funcionan enseguida, sin permisos de administrador ni controladores.

- Necesitas un PC Intel o AMD de 64 bits y un sistema de 2020 o posterior, como Ubuntu 20.04 o Debian 11, con X11, o Wayland con XWayland.
- Para cambiar de tema pulsa **Ctrl+Alt+Y**: Ctrl+Alt+T suele abrir el terminal.
- Los juegos que dibujan directamente en Wayland no muestran los FPS. En Wayland, los atajos pueden no responder fuera de los juegos.
- GNOME no tiene icono junto al reloj: sal desde **Más**.
- La música solo se ha probado con un Spotify simulado, y la portada no se muestra.
- Para desinstalarlo, desactiva **Iniciar con la sesión**, sal y borra el archivo y `~/.config/hud`, donde están los ajustes.

Las tres secciones siguientes se refieren a Windows.

## Cuánto consume

| En el juego | CPU | RAM | GPU | FPS perdidos |
|---|---|---|---|---|
| Bloques | 0,01 % | 30 MB | 0 % | < 1 % |
| Cápsula | 0,01 % | 31 MB | 0 % | < 1 % |
| Solari | 0,2 % | 32 MB | 0 % | < 1 % |
| Ampliado, con gráficas | 0,35 % | 38 MB | 0 % | < 1 % |

Medido en un Ryzen 7 7800X3D con una RTX 5070, con la aplicación real y un juego simulado a 120–144 fps. La CPU es la parte del procesador entero; la RAM, la que muestra el Administrador de tareas.

El HUD lo dibuja la CPU y se actualiza una vez por segundo, así que no le quita la tarjeta gráfica al juego. Los FPS perdidos son una media, dentro del margen de error de la prueba. Con las gráficas abiertas, los fotogramas más lentos (1 % bajo) bajaron hasta un 6 %.

Con el salvapantallas abierto, la CPU va del 0,2 % al 2,1 % según el estilo, y la RAM es de unos 60 MB. La música añade unos 2 MB.

## Conviene saber

- El consumo de la GPU solo está disponible con NVIDIA. Con AMD e Intel se muestra solo el de la CPU.
- La temperatura y el consumo de la CPU solo están disponibles con AMD Ryzen.
- La velocidad de la RAM es la configurada en la BIOS: no cambia mientras juegas. Si es más baja de lo esperado, puede que XMP o EXPO esté desactivado.
- En la pantalla completa exclusiva de algunos juegos antiguos el overlay puede no verse: usa el modo sin bordes.
- La compatibilidad con los sistemas antitrampas no se ha verificado. PawnIO es un controlador del núcleo: en caso de duda, no lo instales.

## Desinstalar

1. Si **Iniciar con Windows** está activado, desactívalo en el panel: elimina la tarea programada y la copia en `C:\Program Files\HUD`.
2. Sal del HUD desde su icono junto al reloj y borra `hud.exe`, `%APPDATA%\HUD` y, si sigue ahí, `C:\Program Files\HUD`.
3. Si instalaste PawnIO y ningún otro programa lo usa, quítalo en **Configuración > Aplicaciones** de Windows.

## Privacidad

Sin cuenta, sin telemetría: los ajustes y las sesiones se quedan en tu PC. Durante un juego en línea, el HUD envía un ping vacío por segundo al servidor del juego, o al punto más cercano que responda, para medir el retraso. Para detenerlo, desactiva **Ping** y el aviso **Paquetes perdidos**. El botón del controlador inicia la descarga de PawnIO, solo cuando lo pulsas. Con **Música** activado, el HUD pregunta al sistema qué suena en Spotify: no guarda ni envía nada.

Una vez al día, el HUD pregunta a GitHub si hay una versión nueva, sin enviar nada sobre ti ni sobre tu PC. Para detenerlo, desactiva **Buscar actualizaciones** en **Más**. Las copias instaladas con winget no lo comprueban: las actualiza winget.

Texto completo, en inglés: [política de privacidad](../PRIVACY.md).

Firma del código: [Code signing policy](../README.md#code-signing-policy) (en inglés).

## Compilar

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licencias de los componentes incluidos

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
