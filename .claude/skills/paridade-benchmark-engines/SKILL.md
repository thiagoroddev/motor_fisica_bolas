---
name: paridade-benchmark-engines
description: Checklist e armadilhas de paridade com o Bevy ao implementar ou revisar engines do benchmark E11 (Godot Web, Unity, Unreal, Babylon, Three.js): largada manual, câmeras, TVs/CAM 2, placar animado, atalhos, registro v1 e validação visual.
---

# Habilidade · Paridade de Engines do Benchmark (`E11`)

Ative esta habilidade sempre que trabalhar em qualquer engine candidata de `benchmark/engines/` (Godot, Unity, Unreal, Babylon ou Three.js) para garantir paridade exata com o aplicativo de referência em Bevy (`src/sorteio/`) e evitar desalinhamentos manuais repetidos.

Referência técnica completa: [benchmark/PARIDADE_ENGINES.md](../../../benchmark/PARIDADE_ENGINES.md).

## Fluxo obrigatório ao implementar ou revisar uma engine

1. **Ler as fontes canônicas antes de codar:**
   - Contrato gráfico e roteiro: `benchmark/contrato/painel.json` (versão 4).
   - Esquema de medição: `benchmark/esquema/registro.schema.json` e `benchmark/registro.mjs`.
   - Atalhos e UI de referência: `src/sorteio/atalhos.rs`, `src/sorteio/mod.rs`, `src/sorteio/benchmark.rs`, `src/sorteio/placar_tv.rs`, `src/sorteio/multi_globo.rs`.
   - Checklist consolidado de armadilhas: `benchmark/PARIDADE_ENGINES.md`.

2. **Conferir os 7 invariantes de paridade:**
   - **Largada & tempo:** iniciar parado em `t = 0`; suportar `[P]` pausa e `[C]` `0,25×` fora da medida; `Medir` sempre restaura sementes de referência `1..N` (`u64` trafegada em string se a linguagem não tiver `uint64` nativo).
   - **Carga completa:** `1..7` globos (`Q`/`E`), TVs 3D da mesa (2D estática ociosa / `CAM 2` ao vivo só na captura ou `[V]`), PiP lateral `CAM 2` restrito a `n_globos == 1`, áudio ligado por padrão em todos os modos (inclusive `--benchmark-engines` / `--medir`, salvo `--sem-audio`).
   - **Câmeras v4:** exatamente `["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]`; `globo_frontal` e `geral_movel` com enquadramento fechado (`fov = 45°`, `alvo.y = 0,84`, `pitch = 0,04`, `dist = 2,40 m` — base da mesa/TV inteira até topo do globo, sem chão sobrando nem tubos superiores); `X`/`Shift+X` só alterna dentro do grupo atual.
   - **UI & placares animados:** barra superior (`Atalhos [K]`, `Gráficos [G]`, `Info [I]`, `Música [M]`, `Local [L]`, selo de modo/semente), cartão `[N]` (oculto enquanto `[K]` ou `[I]` estiverem abertos), modais `[K]` e `[I]` rolável, cards `G1..G7` alinhados com largura uniforme e semente abreviada, e **quadrado arredondado dourado animado** para bolas em exibição (`y >= 0,689 m`) antes de entrarem nos 6 círculos (`y < 0,689 m`).
   - **Atalhos:** implementar 100% da tabela (`Espaço`, `1/2/3`, `R`, `P`, `C`, `Q/E`, `F1..F7`, `0`, `X/Shift+X`, `V`, `A/D`, `Setas`, `Roda`, `K`, `G`, `I`, `F/F9`, `B`, `N`, `T`, `H/F10`, `M`, `-/+`, `Esc`).
   - **Registro & métricas:** `custo_s` e `r` em multi-globo usando tempo de parede paralelo (`max_k`), nunca soma de threads; fallback desktop chamando `node benchmark/registro.mjs gravar` quando `servir.mjs` não estiver no ar; validação de esquema em 100% dos JSONs.
   - **Calibração visual:** comparar captura `escuro` e `claro` contra o Bevy via `node benchmark/calibracao/comparar.mjs` (`±5%`).

3. **Validação visual obrigatória antes de reportar ao usuário:**
   - Gerar capturas automatizadas da engine (padrão, `[I]`, `[K]`, `7 globos`, `globo_frontal`, `geral_movel`, `--reproduzir`) e **inspecionar as imagens geradas** procurando sobreposições, desalinhamentos de cards, opções truncadas/sobrescritas e cortes na TV da mesa.
   - Rodar `node --test benchmark/registro.test.mjs` e `node mentor.mjs task gates <ID>` após a última edição.
