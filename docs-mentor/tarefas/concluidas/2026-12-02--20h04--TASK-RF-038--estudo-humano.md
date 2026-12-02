# TASK-RF-038 · ACES Fitted padrao, LEDs sincronizados, UI publica limpa e mapa de atalhos

## Plano Tecnico Integral (Portao 1)

1. **Padrao ACES Fitted e cores de LED sincronizadas (`src/sorteio/graficos_ui.rs`):**
   - Definir `ModoTonemapping::AcesFitted` como padrao em `ConfigGrafica::default()`, `PresetGrafico::ShowMaximo` e na criacao da camera principal em `src/sorteio/mod.rs`.
   - Substituir `PaletaNeon` por `CorLed` (7 cores distintas: `Ciano`, `Ouro`, `Magenta`, `Esmeralda`, `Azul Royal`, `Vermelho`, `Branco`) com dois controles independentes no painel `[G]` (`Cor LED Principal` e `Cor LED Secund.`), colorindo as pilulas com a amostra real e sincronizando em tempo real os 7 frisos LED do globo, os arcos/podio do estudio e as luzes neon.
2. **UI publica apresentavel sem sobreposicoes (`src/sorteio/mod.rs`, `src/sorteio/graficos_ui.rs`, `src/sorteio/placar_tv.rs`):**
   - Barra superior compacta e centralizada (`top: 12px`, `height: 36px`) com os comandos essenciais.
   - Painel `[G]` em `left: 16px, top: 64px, bottom: 124px, width: 286px`.
   - Card compacto de desempenho `[F]` em `right: 16px, top: 64px, width: 320px`.
   - Monitor `CAM 2 · CLOSE-UP` em `right: 16px, top: 224px` (folga limpa abaixo do card `[F]`).
   - Card de info tecnica e guia de atalhos `[I]` oculto por padrao e reposicionado dinamicamente (`left: 318px` com `[G]` aberto ou `left: 16px` com `[G]` fechado).
3. **Tecla unica `[H]` para ocultar TODA a UI e mapa de atalhos intuitivo:**
   - `[H]` (e `[F10]`) alterna `estado.ocultar_toda_ui`, ocultando simultaneamente barra superior, `[G]`, `[F]`, `[I]`, placar inferior e `CAM 2`, e restaurando exatamente o estado anterior ao pressionar novamente.
   - Reorganizacao dos atalhos sem conflitos: `Espaco/P/C/R` (sorteio), `H/G/T/F/I/B/V/M/-/+` (UI e audio), `F1..F4` exclusivos para cameras, `F8` colisores e `[ / ]`, `; / '` para RPM (deixando `1..6` livres para a `TASK-RF-039`).

## Decisoes tomadas

- Usar dois seletores independentes de cor LED (`Cor LED Principal` e `Cor LED Secund.`) em vez de 3 paletas fixas onde 2 mantinham ciano na frente do globo; agora cada clique muda visivelmente tanto os arcos do palco quanto os aneis neon do globo.
- Mover o bloco tecnico de 7 linhas para o card `[I]` sob demanda, deixando a tela inicial limpa para apresentacao ao publico.

## O que nao foi feito, e por que

- Multiplicacao de globos (1 a 6) e botoes de estresse/aleatoriedade permanecem na tarefa seguinte (`TASK-RF-039`), mantendo a entrega focada e revertivel sozinha.

## Testes de descoberta

- `src/sorteio/graficos_ui.rs > padrao_aces_fitted_e_cores_led_sincronizadas`: garante `AcesFitted` como padrao e ciclo completo das 7 cores de LED sincronizadas.

## Aprendizados

- A fonte `assets/fonts/NotoSans-Regular.ttf` nao contem glifos box-drawing Unicode (`U+2500`); evitar linhas decorativas Unicode em textos Bevy UI e usar espacamento/titulos limpos.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Execute `cargo run --release -- --sorteio` e confira o visual inicial ja em `ACES Fitted`, com a nova barra superior limpa e todos os cards sem sobreposicao.
2. Clique em `Cor LED Principal` e `Cor LED Secund.` no painel `[G]` e veja os LEDs do globo e do estudio acompanharem juntos na hora.
3. Pressione `[H]` para esconder TODA a UI (modo palco puro) e `[H]` novamente para restaurar exatamente o que estava aberto.
4. Pressione `[I]` para abrir o card de info tecnica/atalhos e `[V]` para conferir `CAM 2` sem encostar no card `[F]` de FPS.

## Desfecho e Validacao Real

- **Conferencia visual em `--release` (4 cenarios):**
  - `ui-v1-publica-padrao.png`: layout publico limpo em `ACES Fitted` sem sobreposicao.
  - `ui-v1-led-magenta.png`: `Cor LED Principal = Magenta` colorindo simultaneamente aneis neon do globo, friso da mesa, vitrine, arcos do estudio e reflexos no piso a **82 FPS**.
  - `ui-v2-tudo-aberto-cam2.png`: todos os 6 paineis abertos ao mesmo tempo (`barra topo + [G] + [I] + [F] + CAM 2 + placar`) sem nenhuma colisao e sem glifo faltante.
  - `ui-v1-oculta-toda-ui.png`: modo `[H]` / `--sem-ui` exibindo 100% somente o palco 3D.
- **Integridade da fisica:** `git diff --stat src/physics/` vazio.
- **Gates formais:** verificados via `node mentor.mjs task gates TASK-RF-038` e `node mentor.mjs verificar`.

```json mentor:memoria
{
  "resultado": "ACES Fitted definido como padrao, 7 cores de LED sincronizadas entre globo e estudio (Cor LED Principal e Secund.), UI publica reorganizada sem sobreposicoes, tecla unica [H] ocultando 100% da UI e atalhos reorganizados liberando 1..6 para a TASK-RF-039.",
  "aprendizados": [
    "NotoSans-Regular.ttf nao inclui glifo Unicode U+2500 (box drawing); usar quebra limpa e titulos em texto puro na UI Bevy.",
    "Separar os seletores de Cor LED Principal e Secundaria resolve a percepcao de que os aneis frontais do globo nao acompanhavam a troca de paleta."
  ],
  "limites_conhecidos": [
    "Atalhos 1..6 foram liberados nesta tarefa e serao vinculados aos globos individuais na TASK-RF-039."
  ]
}
```
