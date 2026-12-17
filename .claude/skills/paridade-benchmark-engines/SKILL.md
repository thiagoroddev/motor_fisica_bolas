---
name: paridade-benchmark-engines
description: Checklist de paridade com o Bevy e otimização justa de FPS ao implementar ou revisar engines do benchmark E11 (Godot Web, Unity, Unreal, Babylon, Three.js): largada manual, câmeras, TVs/CAM 2, placar animado, atalhos, instancing de 1..7 globos e 420 bolas, modelos enxutos, sombras/PrePass, registro v1 e validação visual.
---

# Habilidade · Paridade e Desempenho de Engines do Benchmark (`E11`)

Ative esta habilidade sempre que trabalhar em qualquer engine candidata de `benchmark/engines/` (Godot, Unity, Unreal, Babylon ou Three.js) para garantir paridade exata com o aplicativo de referência em Bevy (`src/sorteio/`), evitar desalinhamentos manuais repetidos e impedir gargalos artificiais de FPS em `1..7` globos.

Referência técnica completa: [benchmark/PARIDADE_ENGINES.md](../../../benchmark/PARIDADE_ENGINES.md).

## Fluxo obrigatório ao implementar ou revisar uma engine

1. **Ler as fontes canônicas antes de codar:**
   - Contrato gráfico e roteiro: `benchmark/contrato/painel.json` (versão 4).
   - Esquema de medição: `benchmark/esquema/registro.schema.json` e `benchmark/registro.mjs`.
   - Atalhos e UI de referência: `src/sorteio/atalhos.rs`, `src/sorteio/mod.rs`, `src/sorteio/benchmark.rs`, `src/sorteio/placar_tv.rs`, `src/sorteio/multi_globo.rs`.
   - Checklist consolidado de armadilhas e otimização: `benchmark/PARIDADE_ENGINES.md`.

2. **Conferir os 7 invariantes de paridade:**
   - **Largada & tempo:** iniciar parado em `t = 0`; suportar `[P]` pausa e `[C]` `0,25×` fora da medida; `Medir` sempre restaura sementes de referência `1..N` (`u64` trafegada em string se a linguagem não tiver `uint64` nativo) e espera **todos os `N` slots** atingirem `BLOCO_INICIAL_S` (`0,25 s`) antes de largar o cronômetro.
   - **Carga completa:** `1..7` globos (`Q`/`E`), TVs 3D da mesa (2D estática ociosa / `CAM 2` ao vivo só na captura ou `[V]`), PiP lateral `CAM 2` restrito a `n_globos == 1`, áudio ligado por padrão em todos os modos (inclusive `--benchmark-engines` / `--medir`, salvo `--sem-audio`).
   - **Câmeras v4:** exatamente `["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]`; `globo_frontal` e `geral_movel` com enquadramento fechado (`fov = 45°`, `alvo.y = 0,84`, `pitch = 0,04`, `dist = 2,40 m` — base da mesa/TV inteira até topo do globo, sem chão sobrando nem tubos superiores); `X`/`Shift+X` só alterna dentro do grupo atual.
   - **UI & placares animados:** barra superior (`Atalhos [K]`, `Gráficos [G]`, `Info [I]`, `Música [M]`, `Local [L]`, selo de modo/semente), cartão `[N]` (oculto enquanto `[K]` ou `[I]` estiverem abertos), modais `[K]` e `[I]` rolável, cards `G1..G7` alinhados com largura uniforme e semente abreviada, e **quadrado arredondado dourado animado** para bolas em exibição (`y >= 0,689 m`) antes de entrarem nos 6 círculos (`y < 0,689 m`).
   - **Atalhos:** implementar 100% da tabela (`Espaço`, `1/2/3`, `R`, `P`, `C`, `Q/E`, `F1..F7`, `0`, `X/Shift+X`, `V`, `A/D`, `Setas`, `Roda`, `K`, `G`, `I`, `F/F9`, `B`, `N`, `T`, `H/F10`, `M`, `-/+`, `Esc`).
   - **Registro & métricas:** `custo_s` e `r` em multi-globo usando tempo de parede paralelo (`max_k`), nunca soma de threads; `draw_calls` resetado por quadro (não acumulado); fallback desktop chamando `node benchmark/registro.mjs gravar` quando `servir.mjs` não estiver no ar; validação de esquema em 100% dos JSONs.
   - **Calibração visual:** comparar captura `escuro` e `claro` contra o Bevy via `node benchmark/calibracao/comparar.mjs` (`±5%`); validar SSR em metais (`environmentTexture`/HDRI, `selfCollisionNumSkip`, `strength` moderada), especular de `RectAreaLight` sem canais negativos e LEDs distinguíveis em todas as 7 cores sob ACES.

3. **Checklist obrigatório de otimização justa de FPS (sem reduzir qualidade nem trapacear parado):**
   - **Modelos enxutos atuais:** usar sempre `assets/sorteio/globo_stresa_th.glb` (~101k tris) e `assets/sorteio/estudio_tv.glb` (~22k tris após `dedup`), nunca os GLBs antigos do E2 (~217k tris). Na web, gerar `meshopt` diretamente de `assets/sorteio/`.
   - **Instancing nos `1..7` globos:** usar `InstancedMesh` / GPU instancing nas malhas compartilhadas dos globos, clonando **apenas `tv_mesa_tela`** (material independente 2D/ao vivo por globo).
   - **Bolas (`60..420`) em 1 único draw call:** usar `ThinInstance` / `InstancedMesh` / `MultiMesh` com **1 malha** (tesselação alinhada ao Bevy `Sphere::uv(40, 24)` ≈ 1.760–1.950 tris), **1 material PBR** e atributo por instância `vec4(r, g, b, numero)` para o shader SDF — nunca 420 meshes/materiais separados.
   - **`CAM 2` RTT desligado fora da captura/`[V]`:** remover/desativar o render target da pipeline quando `!cam2Ativa`; restringir lista de desenho ao globo alvo + bolas, em baixa resolução (`320×200`) e meia taxa (`1/2` quadros), sem pós-processamento.
   - **Sombras, luzes, estáticos e picking:** não criar shadow maps para luzes permanentemente apagadas (ex.: `show_esq`/`show_dir` sem volumetria); pausar `refreshRate` do shadow map quando `sombras = false`; limitar `maxSimultaneousLights` às luzes realmente ativas (≤ 6); congelar matrizes de mundo (`freezeWorldMatrix` / `Static`) nas malhas estáticas do estúdio e globos; desligar picking em `pointermove` se não usado.
   - **UI/DOM sem thrashing:** fazer cache de `style.transform`, `hidden` e texto nos 42 slots dos placares para só mutar DOM quando o valor realmente mudar.

4. **Validação visual, de desempenho e gates antes de entregar ao usuário:**
   - Medir em `Alta` com **1 globo e 7 globos** (parado, durante sorteio e antes/durante/depois da `CAM 2`), verificando draw calls, triângulos, FPS estável e 0 erros de console/HTTP.
   - Gerar capturas automatizadas da engine (padrão, `[I]`, `[K]`, `7 globos`, `globo_frontal`, `geral_movel`, `--reproduzir`) e **inspecionar as imagens geradas** procurando sobreposições, desalinhamentos de cards, opções truncadas/sobrescritas, metal preto ou cortes na TV da mesa.
   - Rodar `node --test benchmark/registro.test.mjs`, `node benchmark/calibracao/comparar.mjs` (`escuro` e `claro`) e `node mentor.mjs task gates <ID>` após a última edição.
