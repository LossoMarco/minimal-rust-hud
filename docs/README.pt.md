# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Português** · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Um overlay leve para jogos no Windows: FPS, temperaturas, uso, memória e consumo.

![Blocks](images/overlay-blocks.png)

![Capsule](images/overlay-capsule.png)

![Blocks](images/overlay.gif)

![Capsule](images/capsule.png)

- Dois temas, Blocos e Cápsula, com cores totalmente editáveis
- Médias de 1 a 60 segundos, com mínimo e máximo; os FPS são sempre em tempo real
- Um relógio de palhetas, inspirado nos painéis Solari das estações
- Posição, tamanho e transparência à escolha; gráficos ao vivo expansíveis
- Resumo da última sessão de jogo
- Sem injeção: é uma janela separada que deixa passar os cliques

![Panel](images/panel.png)

![Panel](images/panel-capsule.png)

## Instalação

Windows 10 / 11, 64 bit

1. Descarregue `hud.exe` da página Releases, ou compile-o, e abra-o.
2. Prima **Ativar FPS e temperatura CPU**. A aplicação reinicia como administrador, o que o Windows exige para contar fotogramas.
3. Para a temperatura e o consumo das CPU AMD Ryzen, prima **Instalar o driver de temperatura CPU**. Instala o [PawnIO](https://pawnio.eu), um driver de terceiros.

## Atalhos

| | |
|---|---|
| Ctrl+Alt+T | mudar tema |
| Ctrl+Alt+G | expandir ou reduzir |
| Ctrl+Alt+H | mostrar ou ocultar |
| Ctrl+Alt+P | abrir o painel |

No painel, clique num atalho para o executar, ou no lápis ao lado para o alterar. As definições ficam em `%APPDATA%\HUD\hud.ini`.

## Convém saber

- O consumo da GPU só está disponível com NVIDIA. Com AMD e Intel é mostrado apenas o da CPU.
- A temperatura e o consumo da CPU só estão disponíveis com AMD Ryzen.
- No ecrã inteiro exclusivo de alguns jogos antigos o overlay pode não aparecer: use o modo sem margens.
- A compatibilidade com sistemas anti-cheat não foi verificada. O PawnIO é um driver de kernel: em caso de dúvida, não o instale.

## Compilar

Rust (MSVC):

```
cargo test
cargo build --release
```

## Licenças dos componentes incluídos

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
