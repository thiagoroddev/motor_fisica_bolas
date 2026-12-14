# TASK-SPIKE-020 · E11 Bevy A1 · régua no painel [G]: Contraste e as forças de holofotes, luz de área e neon; os presets Mínima, Média e Alta do contrato v2 com o Personalizado; o contrato com Média em FXAA, Alta com o melhor AA de cada engine, teclas do Bevy e valor comum com ajuste fino por engine

Ponto de partida: seção 14 do rascunho `docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`.

## Plano aprovado no Portão 1 (14/12/2026)

### O que a leitura mostrou

**Contrato (`benchmark/contrato/painel.json`, v2):**
- Contraste e as forças de holofotes, luz de área e neon já estavam lá, mas as três forças estavam `null`
  na calibração do Bevy.
- A Média estava em MSAA e a Alta fixava TAA para todas as engines. O Bevy 0.20 não liga MSAA com SSAO
  ou SSR e troca para TAA (`normalizar_compatibilidade`).
- As ações usavam C para câmera, que no Bevy é câmera lenta.
- **Falha de justiça:** o preset só fixava o que listava. A Godot deixava como estava o que o preset
  não citava (`aplicar_preset` em `principal.gd`): SDFGI ligado no Personalizado continuava ligado ao
  apertar Mínima, e a rodada saía rotulada "Mínima".
- Nada separava rodadas de regras diferentes: com a Média passando a FXAA, uma "Média" de antes e uma
  de depois teriam o mesmo nome.

**Bevy (`src/sorteio/graficos_ui.rs`):**
- O "Só Chão" apagava no próprio render: tirava o HDR e todo o pós da câmera, escondia o neon e
  removia o IBL, além das flags.
- A correção de cor do Bevy 0.20 tem `contrast` por faixa (sombras, meios-tons, realces): o Contraste
  entra sem dependência nova.
- As forças de holofote, área e neon são valores fixos no código (460.000 no holofote principal,
  emissivo 7,2 no neon). O IBL do Bevy é 160; o da Godot, perto de 1: as unidades não batem entre
  engines.

### Decisões do mantenedor no Portão 1

1. **Estúdio é uma configuração, não um cenário.** O "Só Chão" sai do painel. No lugar entra a liga
   "Estúdio" do contrato, que os presets fixam: desligada, somem as malhas e as luzes do estúdio e fica
   o chão com a luz direcional; desligá-la não mexe nos outros efeitos. No Personalizado dá para mudar.
   O estúdio pesa no FPS, por isso o contrato o determina.
2. **Mínima:** sem estúdio e suas luzes, sem as luzes do globo (o neon: efeito, não as malhas), sem
   imagem nas TVs e sem câmera da mesa, sem IBL. FXAA e ACES ficam.
3. **TVs na Média, câmera da mesa (CAM 2 ao vivo, que redesenha a cena) na Alta.** Cada degrau soma
   um custo que dá para separar na medida.
4. **Tema claro e escuro fica.**
5. **Atalhos iguais em todas as engines, no desktop e na web.**
6. **Forças como multiplicador nas cinco** (IBL, bloom, holofotes, área, neon): 0 a 3×, passo 0,1,
   padrão 1,00×, igual em todas; a base de cada engine fica na calibração dela (a TASK-SPIKE-023 ajusta
   pela imagem).
7. **Uma régua só no app:** Mínima, Média e Alta, mais o Personalizado. O app abre no Personalizado
   com o visual de hoje (o Show Máx com SMAA). Equilibrado e Base saem.
8. **Contrato v3 e a versão em cada rodada:** campo opcional `configuracao.versao_contrato` no
   registro; rodada sem ele conta como v2.

### Presets do contrato v3

| | Mínima | Média | Alta |
|---|---|---|---|
| Estúdio e suas luzes | não | sim | sim |
| Neon do globo | não | sim | sim |
| IBL | não | sim | sim |
| TVs da mesa | não | sim | sim |
| Câmera da mesa (CAM 2) | não | não | sim |
| SSAO | não | sim | sim |
| Sombras dos holofotes | não | não | sim |
| SSR | não | não | sim |
| AA | FXAA | FXAA | o melhor de cada engine |
| Tonemapping | ACES | ACES | ACES |
| Deband | não | sim | sim |
| Bloom, luz de área, feixes, sombras de contato, DOF | não | não | não |
| O que nem todas as engines têm | não | não | não |
| Forças, exposição, saturação, contraste | padrão | padrão | padrão |

Todo preset fixa todas as configurações: o que só uma ou duas engines têm vai desligado.

### O que muda, arquivo por arquivo

**Contrato e registro**
- `benchmark/contrato/painel.json` → v3: liga `estudio` no lugar de `cenario`; forças com faixa e
  padrão comuns no próprio item; calibração como ajuste fino por engine; presets que fixam todas as
  configurações; Média em FXAA; Alta com `aa: "melhor"` e `aa_melhor` por engine; ações com as teclas
  do Bevy (F1 a F4 nas câmeras, T no tema, Q/E nos globos), cada uma com `tem` por engine; nota de onde
  cada força atua.
- `benchmark/esquema/registro.schema.json`: campo opcional `versao_contrato`.
- `benchmark/registro.mjs`: o índice leva o `versao_contrato`.
- `benchmark/registro.test.mjs`: cada preset cobre todas as configurações; `aa_melhor` resolve para
  toda engine; as teclas das ações existem; as rodadas gravadas continuam válidas.

**Godot (`benchmark/engines/godot/projeto/`), só o necessário para ler o v3**
- `painel.gd`: ação com várias teclas; esconde a ação que a Godot ainda não tem.
- `principal.gd`: F1 a F3 escolhem a câmera (F4, Palco, fica para a 017); resolve o "melhor" AA.
- `efeitos.gd`: a chave `estudio` no lugar de `cenario`.
- `medida.gd`: grava o `versao_contrato`.

**Bevy**
- `src/sorteio/graficos_ui.rs`: liga Estúdio no lugar do Cenário; Contraste; Holofotes, Área e Neon
  Força; IBL e Bloom como multiplicador; presets novos; estúdio separado dos efeitos (o HDR sai da
  câmera só quando nada pede HDR); teste que confere os presets contra o `painel.json`.
- `src/sorteio/mod.rs`: `--so-chao` e `--stress-graficos` com a chave nova e os presets novos.

**Documentação**
- `benchmark/servidor/web/nativo.html`: a linha de teclas e "melhor de cada engine" na tabela.
- `docs-mentor/padroes-de-stack/godot.md` (novo, curto): faltava desde a TASK-SPIKE-012.

### Critérios de aceite
1. No painel [G] do Bevy aparecem a liga Estúdio, Contraste (0,5 a 1,5, passo 0,02, padrão 1) e as
   cinco forças como multiplicador, cada uma mudando a cena.
2. O teste em Rust confere os três presets do Bevy contra o `painel.json`.
3. Mínima, Média e Alta seguem a tabela acima no Bevy.
4. `node --test benchmark/` passa, inclusive com as rodadas já gravadas.
5. Na Godot, F1 a F3 trocam de câmera, C não troca mais, e a Alta aplica o TAA pelo "melhor".
6. Gates de tipos, lint e testes verdes.
7. Validação manual do mantenedor: o visual dos presets e das forças no Bevy, e as teclas na Godot.

### Riscos
- Separar o estúdio dos efeitos mexe no HDR e no IBL da câmera; o `--stress-graficos` e os testes de
  `ConfigGrafica` cobrem as transições.
- O painel do Bevy passa a ler IBL e Bloom em × (160 vira 1,00×).
- O Bevy tem 4 câmeras e a Godot 3: as estatísticas por câmera do roteiro de 70 s vão diferir
  (anotado para a 022).
- F1 a F4 na web acionam atalhos do navegador se a engine não impedir o padrão (016 e 018).

### Avaliação
- Tamanho M/M; complexidade moderada; dimensão dominante: acoplamento (um contrato lido por cinco
  engines e pelo Bevy); perfil geral, effort médio.
- **Proporcionalidade:** pediram a régua, os presets e o contrato; proponho também o `versao_contrato`
  e o teste em Rust contra o contrato. É do tamanho do pedido porque sem eles a comparação justa não é
  verificável.

### Avisos (núcleo §6)
- Requisito contradito pelo código: o preset da Godot deixava intactas as configurações que não citava.
  Corrigido pelo contrato v3 (todo preset fixa tudo).
- O teste do contrato (`node --test benchmark/`) não está em nenhum gate declarado.

### Ajustes da validação manual (14/12/2026, aprovados pelo mantenedor)

- **Exposição padrão 0,5** (antes 0), valor comum a todas as engines.
- **Luz de área ligada na Alta**: sem ela a Alta ficava escura, porque o v3 desliga os feixes e, no
  Bevy, os holofotes de show e os banhos só acendem com os feixes (TASK-RF-054). Como o Unity URP não
  tem luz de área em tempo real, ela entra como exceção escrita no preset (`presets.alta.excecoes`,
  com o motivo): o Unity roda a Alta sem ela e a rodada grava `luz_area` em `indisponiveis`.
- **Laterais do tubo das bolas cinzas**: vêm do material `estrutura` no gerador do globo, não desta
  tarefa. Anotado na TASK-REF-008, que já vai mexer no gerador e regerar o `.glb`.

## A resposta

O contrato v3 ficou verificável nas duas pontas: o `registro.test.mjs` prende as regras do contrato,
e o teste `presets_do_bevy_iguais_ao_contrato` prende o Bevy a ele. Uma mutação de prova (a Média de
volta a MSAA no `painel.json`) derrubou o teste do Bevy com "media: aa = fxaa, o contrato pede msaa".

O estúdio virou configuração sem custo de compatibilidade: a câmera do Bevy usa a mesma pilha com e sem
estúdio. Antes, o Só Chão tirava o HDR e todo o pós; agora o HDR fica sempre, como na Godot.

## O que foi descartado

- O cenário "Só Chão (antes)" e o retrato dos efeitos que ele guardava (`EstadoAntesSoChao`).
- Os presets Show Máx, Equilibrado e Base do app. O visual de abertura continua o mesmo, agora como
  Personalizado.
- As faixas próprias do Bevy (IBL até 900, exposição ±2, saturação 0,4 a 1,8): valem as do contrato.

## A tarefa que isto destrava
TASK-SPIKE-022 (modo de benchmark do Bevy) e TASK-SPIKE-023 (calibração por imagem).

## Desfecho e Validação Real

**Gates:** tipos, lint, testes, build e determinismo aprovados por `mentor task gates` (14/12/2026).
`node --test benchmark/`: 8 de 8.

**Bateria `--stress-graficos`:** as 14 transições passam, incluindo a Mínima sem estúdio com TAA, SSR,
SSAO, DOF e motion blur religados por cima. Ela já falhava na `main` na etapa 4 (supunha começar no
antigo Show Máx); agora parte da Alta.

**Godot:** `preparar.mjs --exportar` refez o `painel.json` do projeto e o executável Linux
(`benchmark/engines/godot/exportado/linux/e11-godot.x86_64`). O projeto sobe sem erro de script
(`godot --headless ... -- --preset=alta`). As teclas só se conferem com janela: fica para a validação
manual.

**Armadilhas:**
- O "Só Chão" do Bevy mexia no render além das flags (HDR, IBL, neon). Quem lê só as flags acha que
  ligar o neon basta.
- Com a desindentação do ramo antigo da câmera, o recuo das linhas de dentro mudou. O script de edição
  conferia cada trecho e parou antes de gravar.
- `include_str!` do `painel.json` no teste do Bevy recompila o teste quando o contrato muda: é o que
  liga as duas pontas.

**Validação manual (mantenedor, 14/12/2026):** primeira rodada pediu exposição 0,5 e a luz de área na
Alta (aplicados) e achou o tubo cinza (anotado na TASK-REF-008). Segunda rodada pendente.

```json mentor:memoria
{
  "resultado": "Contrato do painel v3 (presets que fixam tudo, Média em FXAA, Alta com o melhor AA, forças como multiplicador comum, liga Estúdio, teclas do Bevy, versão em cada rodada) e o painel [G] do Bevy alinhado a ele, com teste que confere os presets contra o painel.json.",
  "aprendizados": [
    "O Só Chão do Bevy apagava HDR, IBL e neon no render, não só nas flags; separar cenário de efeitos exigiu tirar o ramo próprio da câmera.",
    "O --stress-graficos estava quebrado na main desde a troca do padrão do app para SMAA sem SSR; precisa de janela e GPU, então nenhum gate o roda.",
    "Teste em Rust com include_str! do contrato prende o Bevy ao benchmark/contrato/painel.json."
  ],
  "limites_conhecidos": [
    "A Godot ainda não tem tema, forças, câmera Palco nem globos por tecla (017 e 021).",
    "Bevy sem escala de resolução no painel (escala a_confirmar no contrato).",
    "F1 a F4 na web dependem de a engine impedir os atalhos do navegador (016 e 018)."
  ]
}
```
