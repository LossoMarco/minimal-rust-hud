# Minimal Rust HUD

[English](../README.md) · [Italiano](README.it.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Español](README.es.md) · **Português** · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Türkçe](README.tr.md) · [Русский](README.ru.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md)

Um overlay de desempenho leve para jogos no Windows, com uma versão experimental para Linux. Um único ficheiro pequeno, nada para instalar.

![Minimal Rust HUD](images/overlay.gif)

## Três temas

**Blocos**

![Blocos](images/overlay-blocks.png)

**Cápsula**

![Cápsula](images/overlay-capsule.png)

**Solari**. Um painel de partidas de estação. É grande, por isso fica melhor num segundo ecrã.

![Solari](images/overlay-solari.png)

## Proteção de ecrã

![Proteção de ecrã](images/screensaver.png)

<details>
<summary>Mais imagens</summary>

![Painel, Blocos](images/panel.png)

![Painel, Cápsula](images/panel-capsule.png)

![Painel, Solari](images/panel-solari.png)

![Cápsula](images/capsule.png)

![Solari](images/solari.png)

![Proteção de ecrã](images/panel-screensaver.png)

![Cartão no fim do jogo](images/card.png)

</details>

## O que faz

- **No jogo**: FPS, ritmo dos quadros, temperaturas, utilização, frequências, memória, consumo, ping e pacotes perdidos
- **No fim do jogo**: um cartão com as suas médias e uma estimativa do que o travou, mais o histórico das sessões
- **Relógio**: de palhetas, com timer, alarme e um tiquetaque que pode desligar
- **Música**: a faixa em reprodução na aplicação Spotify, no HUD, no painel e na proteção de ecrã. Pause ou mude de faixa no painel ou com os atalhos, sem iniciar sessão
- **Alertas**: calor, memória cheia, soluços, pacotes perdidos. Ficam desligados até os ativar
- **O seu aspeto**: combinações prontas, cores tiradas do jogo, um aspeto diferente para cada jogo
- **Proteção de ecrã**: seis estilos, dois por tema, com um relógio grande e os seus valores. Começa pouco antes de o Windows desligar o ecrã, nunca durante um jogo ou um vídeo. Ajusta-se em **Mais**
- **Atualizações**: quando sai uma versão nova, o HUD pergunta se a quer. Só a instala se disser que sim
- **Sem injeção**: é uma janela separada que deixa passar os cliques

## Guia rápido

1. **Abra-o.** Descarregue `hud.exe` em [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest) e execute-o. Precisa do Windows 10 / 11, 64 bits. O ficheiro não está assinado, por isso o Windows pode mostrar um aviso.
2. **Ligue os FPS.** Prima **Ativar FPS e temperatura CPU**. A aplicação reinicia como administrador: o Windows exige-o para contar os quadros.
3. **CPU AMD Ryzen?** Prima **Instalar o driver de temperatura CPU** para ver a temperatura e o consumo. Instala o [PawnIO](https://pawnio.eu), um driver de terceiros.
4. **Ponha-o ao seu gosto.** Em **Aspeto** escolha tema, valores e cores. Com o painel aberto, arraste o HUD para onde quiser, até para outro ecrã.
5. **Jogue.** O HUD encontra o jogo sozinho. Se jogar pelo menos um minuto, o cartão aparece quando fechar o jogo.

| Atalhos | |
|---|---|
| Ctrl+Alt+T | mudar tema |
| Ctrl+Alt+G | expandir ou reduzir |
| Ctrl+Alt+H | mostrar ou ocultar |
| Ctrl+Alt+P | abrir o painel |
| Ctrl+Alt+M | pausar ou retomar a música |
| Ctrl+Alt+, | faixa anterior |
| Ctrl+Alt+. | faixa seguinte |

Mudam-se em **Mais**. Os da música só funcionam com o Spotify aberto. As definições ficam em `%APPDATA%\HUD\hud.ini`.

## Linux (experimental)

![O HUD num ambiente de trabalho Linux, com dados de exemplo](images/linux.png)

**Esta versão foi pouco testada.** Não tenho um PC com Linux, por isso só a pude experimentar numa máquina virtual: nunca com uma placa gráfica real, um jogo da Steam ou uma Steam Deck. A imagem mostra dados de exemplo.

Se algo não funcionar, [abra um issue](https://github.com/LossoMarco/minimal-rust-hud/issues): todos são bem-vindos, e vamos tentar corrigir os erros. Indique a distribuição, o ambiente de trabalho, a placa gráfica e o jogo que usa.

1. Descarregue `hud-linux-x86_64` em [Releases](https://github.com/LossoMarco/minimal-rust-hud/releases/latest).
2. Torne-o executável, nas propriedades do ficheiro ou com `chmod +x hud-linux-x86_64`.
3. Abra-o. Os FPS funcionam logo, sem permissões de administrador nem drivers.

- Precisa de um PC Intel ou AMD de 64 bits e de um sistema de 2020 ou mais recente, como o Ubuntu 20.04 ou o Debian 11, com X11, ou Wayland com XWayland.
- Para mudar de tema prima **Ctrl+Alt+Y**: Ctrl+Alt+T costuma abrir o terminal.
- Os jogos que desenham diretamente em Wayland não mostram os FPS. Em Wayland, os atalhos podem não responder fora dos jogos.
- O GNOME não tem ícone junto ao relógio: saia em **Mais**.
- A música só foi experimentada com um Spotify simulado, e a capa não aparece.
- Para desinstalar, desligue **Iniciar com a sessão**, saia e apague o ficheiro e `~/.config/hud`, onde estão as definições.

As três secções seguintes são sobre o Windows.

## Quanto pesa

| No jogo | CPU | RAM | GPU | FPS perdidos |
|---|---|---|---|---|
| Blocos | 0,01% | 30 MB | 0% | < 1% |
| Cápsula | 0,01% | 31 MB | 0% | < 1% |
| Solari | 0,2% | 32 MB | 0% | < 1% |
| Expandido, com gráficos | 0,35% | 38 MB | 0% | < 1% |

Medido num Ryzen 7 7800X3D com uma RTX 5070, com a aplicação real e um jogo simulado a 120–144 fps. A CPU é a parte do processador inteiro; a RAM é a que o Gestor de Tarefas mostra.

O HUD é desenhado pela CPU e atualiza uma vez por segundo, por isso não tira a placa gráfica ao jogo. Os FPS perdidos são uma média, dentro da margem de erro do teste. Com os gráficos abertos, os quadros mais lentos (1% baixo) desceram até 6%.

Com a proteção de ecrã aberta, a CPU vai de 0,2% a 2,1% conforme o estilo, e a RAM é de cerca de 60 MB. A música acrescenta cerca de 2 MB.

## Convém saber

- O consumo da GPU só está disponível com NVIDIA. Com AMD e Intel é mostrado apenas o da CPU.
- A temperatura e o consumo da CPU só estão disponíveis com AMD Ryzen.
- A velocidade da RAM é a definida na BIOS: não muda enquanto joga. Se for mais baixa do que o esperado, o XMP ou EXPO pode estar desligado.
- No ecrã inteiro exclusivo de alguns jogos antigos o overlay pode não aparecer: use o modo sem margens.
- A compatibilidade com sistemas anti-cheat não foi verificada. O PawnIO é um driver de kernel: em caso de dúvida, não o instale.

## Desinstalar

1. Se **Iniciar com o Windows** estiver ligado, desligue-o no painel: remove a tarefa agendada e a cópia em `C:\Program Files\HUD`.
2. Saia do HUD pelo ícone junto ao relógio e apague `hud.exe`, `%APPDATA%\HUD` e, se ainda existir, `C:\Program Files\HUD`.
3. Se instalou o PawnIO e nenhum outro programa o usa, remova-o em **Definições > Aplicações** do Windows.

## Privacidade

Sem conta, sem telemetria: as definições e as sessões ficam no seu PC. Durante um jogo online, o HUD envia um ping vazio por segundo ao servidor do jogo, ou ao ponto mais próximo que responda, para medir o atraso. Para o parar, desligue **Ping** e o aviso **Pacotes perdidos**. O botão do driver inicia a transferência do PawnIO, apenas quando o prime. Com **Música** ligado, o HUD pergunta ao sistema o que o Spotify está a tocar: nada é guardado nem enviado.

Uma vez por dia, o HUD pergunta ao GitHub se há uma versão nova, sem enviar nada sobre si ou o seu PC. Para o parar, desligue **Procurar atualizações** em **Mais**. As cópias instaladas com o winget não verificam: é o winget que as atualiza.

Texto completo, em inglês: [política de privacidade](../PRIVACY.md).

Assinatura do código: [Code signing policy](../README.md#code-signing-policy) (em inglês).

## Compilar

Rust (Windows: MSVC; Linux: GNU):

```
cargo test
cargo build --release
```

## Licenças dos componentes incluídos

- Archivo, Figtree: [OFL 1.1](../assets/Archivo-OFL.txt)
- `AMDFamily17.bin` ([PawnIO.Modules](https://github.com/namazso/PawnIO.Modules)): [LGPL 2.1](../assets/PawnIO-Modules-COPYING.txt)

Minimal Rust HUD: [MIT](../LICENSE) © 2026 Marco Losso
