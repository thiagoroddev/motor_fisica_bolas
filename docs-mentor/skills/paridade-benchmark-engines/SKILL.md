---
name: paridade-benchmark-engines
description: Checklist de paridade com o Bevy e otimização justa de FPS ao implementar ou revisar engines do benchmark E11 (Godot Web, Unity, Unreal, Babylon, Three.js): largada manual, câmeras, TVs/CAM 2, placar animado, atalhos, instancing de 1..7 globos e 420 bolas, modelos enxutos, sombras/PrePass, registro v1 e validação visual.
---

# Habilidade · Paridade e Desempenho de Engines do Benchmark (`E11`)

Ative esta habilidade sempre que trabalhar em qualquer engine candidata de `benchmark/engines/` (Godot, Unity, Unreal, Babylon ou Three.js) para garantir paridade exata com o aplicativo de referência em Bevy (`src/sorteio/`), evitar desalinhamentos manuais repetidos e impedir gargalos artificiais de FPS em `1..7` globos.

Referência técnica completa: [benchmark/PARIDADE_ENGINES.md](../../../benchmark/PARIDADE_ENGINES.md).

## Fluxo obrigatório ao implementar ou revisar uma engine

1. **Ler as fontes canônicas e auditar a versão real da engine instalada antes de codar:**
   - Contrato gráfico e roteiro: `benchmark/contrato/painel.json` (versão 4).
   - Esquema de medição: `benchmark/esquema/registro.schema.json` e `benchmark/registro.mjs`.
   - Atalhos e UI de referência: `src/sorteio/atalhos.rs`, `src/sorteio/mod.rs`, `src/sorteio/benchmark.rs`, `src/sorteio/placar_tv.rs`, `src/sorteio/multi_globo.rs`.
   - Checklist consolidado de armadilhas e otimização: `benchmark/PARIDADE_ENGINES.md`.
   - **Auditoria direta da versão instalada no disco:** nunca confiar apenas em documentação de versão anterior — inspecionar o código-fonte/API da engine instalada para listar **100% dos recursos gráficos nativos** que ela possui (ex.: Unity 6.7 URP 17.7.0 adicionou `VolumetricFogRendererFeature` e `SurfaceCacheGIRendererFeature` RT GI; Babylon 9.0+ adicionou Frame Graph v1.0 com `FrameGraphVolumetricLightingTask`).

2. **Conferir os 8 invariantes de paridade:**
   - **Largada & tempo:** iniciar parado em `t = 0`; suportar `[P]` pausa e `[C]` `0,25×` fora da medida; `Medir` sempre restaura sementes de referência `1..N` (`u64` trafegada em string se a linguagem não tiver `uint64` nativo) e espera **todos os `N` slots** atingirem `BLOCO_INICIAL_S` (`0,25 s`) antes de largar o cronômetro.
   - **Carga completa:** `1..7` globos (`Q`/`E`), TVs 3D da mesa (2D estática ociosa / `CAM 2` ao vivo só na captura ou `[V]`), PiP lateral `CAM 2` restrito a `n_globos == 1`, áudio ligado por padrão em todos os modos (inclusive `--benchmark-engines` / `--medir`, salvo `--sem-audio`).
   - **Presets comuns + modo `Personalizado` com TODOS os recursos da engine:**
     - `Mínima`, `Média` e `Alta` fixam apenas o conjunto comum de `painel.json` para comparação justa de FPS.
     - **Todo recurso nativo da engine que ficar fora dos 3 presets** (Volumetric Fog/Beams, GI Ray Tracing / SDFGI / SSIL / Lumen, SSR Temporal/Alta, Bloom, DoF Bokeh, Motion Blur, Vinheta, Aberração Cromática, Lens Flare, Film Grain, AgX, escalonadores STP/FSR/TSR, SMAA/MSAA, etc.) **DEVE estar implementado e visível no painel `[G]`**, desligado nos presets padrão e **livremente ligável no `Personalizado`** (registrar novas chaves em `painel.json` sob `"grupo": "exclusivo"` com `false` nos 3 presets).
     - Exibir no topo de `[G]` a **pílula do preset ativo** (`MÍNIMA` / `MÉDIA` / `ALTA` / `PERSONALIZADO (<base>)`) e o **botão `Personalizado`** ao lado de `Mínima | Média | Alta`, além de atualizar o cartão `[N]` e o JSON de medição quando `personalizado = true`.
   - **Câmeras v4, FOV e limites do estúdio:** exatamente `["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]`; FOV vertical **`45°`** para `1..4` globos (`51°`/`55°`/`58°` para `5/6/7`); `globo_frontal` e `geral_movel` com enquadramento fechado (`fov = 45°`, `alvo.y = 0,84`, `pitch = 0,04`, `dist = 2,40 m`); `X`/`Shift+X` só alterna dentro do grupo atual; **câmera livre travada dentro do estúdio** quando `Estúdio: ON` (`dist ∈ [0,40, 5,65] m`, raio horizontal `sqrt(x² + z²) <= 5,65 m` dentro da parede de `6,10 m`, `y ∈ [0,08, 3,65] m`), liberando até `12 m` com `Estúdio: OFF`.
   - **Iluminação de estúdio, luminárias acesas e pós-processamento real:**
     - **Luminárias do teto e softboxes:** tornar emissivos em HDR os nós `holofote_lente_0..9`, `uplight_lente_0..5` e `softbox_luz_0..3` proporcionais a `Holofotes Força` (acesas refletem no piso via SSR e disparam Bloom/Lens Flare; com força `0` apagam).
     - **Separação entre iluminação geral e feixes volumétricos focais:** `key`/`rim` iluminam os objetos **sem** gerar névoa atmosférica global; `Feixes Volumétr.` projeta **cones focais estreitos** vindos das luminárias de show do teto (`show_esq`/`show_dir`) + luzes de banho de cor (`banho_esq`/`banho_dir`/`neon_globo`) mantendo densidade global mínima (sem transformar o estúdio inteiro em névoa cinza).
     - **Pós-processamento validado no executável final (não só no Editor):** garantir que o build não remova shaders/variantes de `Bloom`, `DoF`, `MotionBlur`, `Vinheta`, `Aberração Cromática`, `Lens Flare` ou `Film Grain` (ex.: `VolumeProfile` serializado na cena + stripping de pós desativado no URP), e manter **foco automático dinâmico do `DoF (Bokeh)`** na distância do globo focado ao mover ou trocar de câmera.
   - **UI, placares animados e alinhamento 2D:** barra superior (`Atalhos [K]`, `Gráficos [G]`, `Info [I]`, `Música [M]`, `Local [L]`, selo de modo/semente), cartão `[N]` (oculto enquanto `[K]` ou `[I]` estiverem abertos), modais `[K]` e `[I]` rolável, cards `G1..G7` alinhados com largura uniforme e semente abreviada, **quadrado arredondado dourado animado** (`y >= 0,689 m` → `y < 0,689 m`), e **números 2D perfeitamente centralizados** tanto nos círculos do placar (zerar `margin`/`padding` padrão do tema e usar diâmetro interno par) quanto nas TVs 2D (amostragem SDF bilinear com proporções exatas de `bola.json` e traço inferior).
   - **Atalhos:** implementar 100% da tabela (`Espaço`, `1/2/3`, `R`, `P`, `C`, `Q/E`, `F1..F7`, `0`, `X/Shift+X`, `V`, `A/D`, `Setas`, `Roda`, `K`, `G`, `I`, `F/F9`, `B`, `N`, `T`, `H/F10`, `M`, `-/+`, `Esc`).
   - **Registro, métricas & calibração visual:** `custo_s` e `r` em multi-globo usando tempo de parede paralelo (`max_k`), nunca soma de threads; `draw_calls` resetado por quadro; fallback desktop chamando `node benchmark/registro.mjs gravar`; calibração `escuro` e `claro` via `node benchmark/calibracao/comparar.mjs` (`±5%`); validar SSR em metais, especular de `RectAreaLight` e LEDs distinguíveis sob ACES.

3. **Checklist obrigatório de otimização justa de FPS (sem reduzir qualidade nem trapacear parado):**
   - **Modelos enxutos atuais:** usar sempre `assets/sorteio/globo_stresa_th.glb` (~101k tris) e `assets/sorteio/estudio_tv.glb` (~22k tris após `dedup`), nunca os GLBs antigos do E2 (~217k tris). Na web, gerar `meshopt` diretamente de `assets/sorteio/`.
   - **Instancing nos `1..7` globos:** usar `InstancedMesh` / GPU instancing nas malhas compartilhadas dos globos, clonando **apenas `tv_mesa_tela`** (material independente 2D/ao vivo por globo).
   - **Bolas (`60..420`) em 1 único draw call:** usar `ThinInstance` / `InstancedMesh` / `MultiMesh` com **1 malha** (tesselação alinhada ao Bevy `Sphere::uv(40, 24)` ≈ 1.760–1.950 tris), **1 material PBR** e atributo por instância `vec4(r, g, b, numero)` para o shader SDF — nunca 420 meshes/materiais separados.
   - **`CAM 2` RTT desligado fora da captura/`[V]`:** remover/desativar o render target da pipeline quando `!cam2Ativa`; restringir lista de desenho ao globo alvo + bolas, em baixa resolução (`320×200`) e meia taxa (`1/2` quadros), sem pós-processamento.
   - **Sombras, luzes, estáticos e picking:** não criar shadow maps para luzes permanentemente apagadas (ex.: `show_esq`/`show_dir` sem volumetria); pausar `refreshRate` do shadow map quando `sombras = false`; limitar `maxSimultaneousLights` às luzes realmente ativas (≤ 6); congelar matrizes de mundo (`freezeWorldMatrix` / `Static`) nas malhas estáticas do estúdio e globos; desligar picking em `pointermove` se não usado.
   - **UI/DOM sem thrashing:** fazer cache de `style.transform`, `hidden` e texto nos 42 slots dos placares para só mutar DOM quando o valor realmente mudar.

4. **Validação visual, de desempenho e gates antes de entregar ao usuário:**
   - Medir em `Alta` com **1 globo e 7 globos** (parado, durante sorteio e antes/durante/depois da `CAM 2`), verificando draw calls, triângulos, FPS estável e 0 erros de console/HTTP.
   - Gerar capturas automatizadas do **executável/build final** cobrindo: vista padrão (`escuro` e `claro`), `[I]`, `[K]`, `7 globos`, `globo_frontal`, `geral_movel`, `--reproduzir`, **bolas sorteadas 2D no placar e na TV** (conferindo centralização dos números), **modo `Personalizado` com pós-processamento ligado** (`Bloom`, `DoF`, `Aberração`, `Vinheta`, `Lens Flare`, `Film Grain`, `GI`) e **`Feixes Volumétr.` focais** (verificando cones nas luminárias do teto sem névoa cinza global). **Inspecionar visualmente todas as imagens** procurando sobreposições, efeitos sem efeito visual real, desalinhamentos, opções truncadas, metal preto ou cortes na TV da mesa.
   - Rodar `node --test benchmark/registro.test.mjs`, `node benchmark/calibracao/comparar.mjs` (`escuro` e `claro`) e `node mentor.mjs task gates <ID>` após a última edição.
