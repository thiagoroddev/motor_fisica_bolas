# Guia de Paridade Multi-Engine do Benchmark (`E11`)

Checklist operacional consolidado a partir do Bevy (referência em `src/sorteio/`), da Godot (`TASK-SPIKE-021`/`016`), da Babylon.js (`TASK-SPIKE-018`) do Unity 6.7 URP (`TASK-SPIKE-025`) e do Unreal 5.9 (`TASK-SPIKE-028`) para que **Godot, Unity, Unreal, Babylon e Three.js** já nasçam alinhados em carga, câmeras, iluminação, modo Personalizado, UI, atalhos, áudio, registro e **desempenho limpo sem gargalos artificiais** — sem retrabalho manual item a item.

> Habilidade correspondente para agentes: [`.claude/skills/paridade-benchmark-engines/SKILL.md`](../.claude/skills/paridade-benchmark-engines/SKILL.md) (fonte canônica do projeto em [`docs-mentor/skills/paridade-benchmark-engines/SKILL.md`](../docs-mentor/skills/paridade-benchmark-engines/SKILL.md))

---

## 1. Largada, relógio e determinismo multi-globo

1. **Largada manual por padrão:** ao abrir o app, todos os globos permanecem congelados em `t = 0` aguardando o usuário (nunca iniciar o sorteio sozinho no bootstrap). Só iniciar automaticamente com `--iniciar`, `--medir` ou `--captura`.
2. **Relógio controlável:** manter tempo simulado acumulativo (`tempo_sim_s`) em vez de diferença direta de relógio de parede fora da medição, para suportar:
   - `P`: pausar / retomar simulação (desabilitado durante `Medir`).
   - `C`: câmera lenta `0,25×` / `1,0×` (desabilitado durante `Medir`).
   - Durante `Medir [Espaço]`: travar em `1,0×`, não pausado, e bloquear `P`, `C`, `Q/E`, `T` e `1/2/3`.
3. **Instância `1..7` em paralelo via `nucleo_nativo`:**
   - Globo `0` usa semente `1` (ou `--semente=N`); globos `k = 1..6` usam `nn_referencia_semente(k)`.
   - Ao reduzir com `E`, encerrar explicitamente o slot (`encerrar_slot(k)`) e liberar seus nós 3D e materiais.
4. **Precisão `u64` de sementes (`--reproduzir`):**
   - Em linguagens sem inteiro sem sinal de 64 bits (GDScript `int` é `i64`; JavaScript `Number` perde bits acima de `2^53`), trafegar a semente como **texto decimal** (igual `u64_em_texto` em `src/sorteio/registro.rs` e `iniciar_slot_str` em `fisica_godot`).
5. **Fronteira entre `--reproduzir` e `Medir`:**
   - Em `--reproduzir`, `Espaço` inicia apenas a reprodução (não grava rodada de benchmark).
   - Se `Medir` for acionado explicitamente, restaurar antes as sementes de referência (`1..N`) para não gravar `digest_ok: false` em `benchmark/resultados/`.
6. **Série de quadros a partir da largada:** a medida conta quadros só depois da largada e descarta o quadro da própria largada (o do reset dos slots), como a Godot (`medida.gd`, `comecar`). Contar a espera do primeiro bloco da física põe na série um quadro longo que não é da cena (achado da `TASK-SPIKE-028`).

---

## 2. Carga visual e sonora do produto (`configuracao.carga`)

| Item | Regra canônica do Bevy | Armadilhas comuns |
|---|---|---|
| **Globos (`Q`/`E`)** | `1..7` em linha (`espacamento = 1,02 m`, centrado na origem) | Esquecer de reaplicar tema/efeitos e re-enquadrar câmera após adicionar/remover globo |
| **TVs da mesa** | Mostram feed 3D ao vivo da `CAM 2` durante captura (`est in [4, 5, 6]` + cauda `0,65 s`) ou preview `[V]`; fora disso mostram tela 2D estática (`AGUARDANDO` / `BOLA SORTEADA XX`) com `0 ms` de render 3D | Iniciar com feed 3D sempre ligado (derruba FPS) ou deixar TV preta/travada na `CAM 2` o tempo todo |
| **`CAM 2` (PiP lateral)** | Render target único compartilhado (`fov = 32°`, `near = 0,015`, lente avançada `0,050 m` a partir do pivô `PIVO_CAMERA_MESA`, suavizando entre catraca e ponta da calha). O card lateral **`CAM 2` na UI só aparece quando `n_globos == 1`** e `camera_mesa == true` | Apontar do centro do suporte de plástico (a malha tapa a visão) ou abrir o monitor PiP lateral com 2..7 globos |
| **`tvs_mesa` / `camera_mesa`** | `tvs_mesa = false` apaga as TVs; `camera_mesa = false` desliga `CAM 2` e força modo 2D estático | Ignorar o estado do tema (`Estúdio OFF` / `Mínima` apaga a mesa) |
| **Áudio (`[M]`, `-/+`)** | `trilha_sorteio.ogg` em loop + `sfx_inicio.ogg`, `sfx_captura.ogg`, `sfx_conclusao.ogg` **ativos por padrão em todos os modos** (inclusive `--benchmark-engines` / `--medir`), desligando apenas com `--sem-audio` ou `[M]` | Iniciar mutado no modo benchmark (gera comparação injusta se outra engine estiver com `carga.som = true`) |

---

## 3. Câmeras e enquadramento (`contrato v4`)

1. **Roteiro fixo de 70 s (troca a cada 10 s):** ordem exata de `benchmark/contrato/painel.json`:
   `["geral_3_4", "globo1_catraca", "globo1_frontal", "geral_frente", "geral_movel"]`.
2. **Grupos de câmera (`X` / `Shift+X` só gira dentro do grupo em uso):**
   - **Geral (`0`):** `geral_3_4`, `geral_frente`, `geral_movel`.
   - **Por globo (`F1..F7`):** `globo_frontal`, `globo_catraca`, `globo_3_4` relativas à posição do globo focado.
3. **Enquadramento fechado obrigatório em `globo_frontal` e `geral_movel`:**
   - `fov = 45°`, `alvo.y = 0,84 m`, `pitch = 0,04`, `distância = 2,40 m`.
   - Objetivo visual: enquadrar **da base da mesa (TV frontal inteira visível) até a borda superior do globo acrílico**, sem desperdício de chão e sem mostrar os tubos superiores.
   - Na `geral_movel`, manter `fov = 45°` mesmo com `7` globos (panorâmica próxima ao longo da fileira).
4. **Câmera livre e limites do estúdio (idênticos a `orbitar_camera`, em `src/sorteio/mod.rs`: raio de 5,65 m com estúdio, altura de 0,08 a 3,65 m, zoom de 0,40 a 5,65 m):**
   - `A`/`D`, setas, botão direito (órbita), botão do meio (pan) e roda do mouse (zoom) bloqueados quando o cursor está sobre o painel `[G]` e travados durante `Medir`.
   - **FOV vertical:** **`45°`** para `1..4` globos (`51°`/`55°`/`58°` para `5/6/7` globos) — não estreitar `1` globo para `40°`, preservando a visão ampla do estúdio (truss, luminárias, arcos e piso).
   - **Trava dentro do estúdio (`Estúdio: ON`):** `distância ∈ [0,40, 5,65] m`, raio horizontal `sqrt(x² + z²) <= 5,65 m` (dentro da parede de `6,10 m`) e altura `y ∈ [0,08, 3,65] m` — nunca permitir que o zoom ou pan atravesse a parede ou o teto. Com `Estúdio: OFF`, liberar o zoom até `12 m` mantendo `y >= 0,08 m`.

---

## 4. Interface alinhada ao Bevy (sem reinventar leiaute)

1. **Barra superior pública centralizada:**
   - `SORTEIO · STRESA` + botões clicáveis acesos em laranja quando abertos: `Atalhos [K]`, `Gráficos [G]`, `Info [I]`, `Música [M]: ON/OFF`.
   - Pílula azul `Local [L]` (`Sorteio de referência (ISA), -- · 20°C · 50% · 1013 hPa`, ou cidade/clima do `--reproduzir`) + selo roxo de modo/semente.
2. **Cartão flutuante `BENCHMARK DE ENGINES [N]`:** centralizado logo abaixo da barra superior com `Medir [Espaço]`, `Reiniciar [R]`, progresso ao vivo e caminho da última gravação. **Ocultar automaticamente enquanto `[K]` ou `[I]` estiverem abertos** para evitar sobreposição em 1280×720.
3. **Modais `[K]` e `[I]`:**
   - `ATALHOS [K]`: grade em 3 colunas fechável com `Esc` e botão `Fechar [Esc]`.
   - `INFO TÉCNICA [I]`: posicionado imediatamente à direita de `[G]` (ou à esquerda quando `[G]` fechado), dentro de área rolável com altura limitada acima da barra inferior.
4. **Gaveta `GRÁFICOS [G]` e modo `Personalizado`:**
   - Exibir no topo a **pílula do preset ativo** (`MÍNIMA` / `MÉDIA` / `ALTA` / `PERSONALIZADO (<base>)`) e os botões **`Mínima` | `Média` | `Alta` | `Personalizado`** + toggles `ON` (laranja) / `OFF` (ardósia).
   - **Regra obrigatória de completude (contrato v4):** os 3 presets fixam apenas o conjunto comum de todas as engines, mas **todo recurso gráfico nativo da engine** (mesmo os desligados nos presets — ex.: Feixes Volumétricos, GI Ray Tracing / Surface Cache / SDFGI / SSIL / Lumen, SSR Temporal/Alta, Bloom, DoF Bokeh, Motion Blur, Vinheta, Aberração Cromática, Lens Flare, Film Grain, AgX, escalonadores STP/FSR/TSR, SMAA/MSAA, Frame Graph no Babylon 9+) **deve estar implementado e disponível no painel `[G]`** (desligado nos presets, livre no `Personalizado`, com novos exclusivos registrados em `painel.json` sob `"grupo": "exclusivo"`).
   - **Atenção em UI tipada por herança** (ex.: `OptionButton` herda de `Button` na Godot): atualizar `OptionButton` **antes** de `Button` genérico no loop de estado para não sobrescrever o texto das opções com `"ON"`/`"OFF"`.
5. **Placares animados (1 globo e `G1..G7`) e centralização 2D:**
   - **Regra física do destaque vs lista final:** bola sorteada com `pos.y >= 0,689 m` ainda está na catraca/calha — exibir **somente no quadrado arredondado dourado** (`Exibindo XX · qtd/6`); ao cair na caixa coletora (`pos.y < 0,689 m`), retrair o quadrado (`0,26 s`) e animar a entrada no próximo círculo (`0,34 s`, ease-out-back). Rodar a animação em todo quadro (fora do throttle de `200 ms` de texto).
   - **Alinhamento da coluna direita:** usar largura uniforme (`SIZE_FILL` / largura mínima igual na coluna) em `DESEMPENHO`, `CAM 2` e `G1..G7`, com os 6 círculos alinhados à direita e sementes `u64` longas abreviadas no cabeçalho do card (`s125083…`), exibindo a semente inteira em `Info [I]`.
   - **Centralização exata dos números nas bolas 2D:** nos círculos da UI, zerar `margin`/`padding` padrão do tema nos rótulos de dígito (`width: 100%; height: 100%`) e usar diâmetro par no disco interno para margem simétrica; na TV 2D, renderizar os dígitos via SDF bilinear seguindo as proporções exatas de `bola.json` (incluindo o traço inferior).
6. **Ocultar interface (`H` / `F10`):** ocultar/restaurar toda a UI preservando o estado dos painéis.

---

## 5. Tabela completa de atalhos

| Grupo | Teclas obrigatórias |
|---|---|
| **Sorteio** | `Espaço` (Medir / iniciar no `--reproduzir`), `1`/`2`/`3` (Mínima/Média/Alta no benchmark), `R` (Reiniciar), `P` (Pausar), `C` (Câmera lenta `0,25×`) |
| **Globos** | `Q` (Mais globo até 7), `E` (Menos globo) |
| **Câmera** | `F1..F7` (Focar globo), `0` (Visão geral), `X` / `Shift+X` (Próxima/anterior no grupo), `V` (Prévia `CAM 2`), `A`/`D`, `Setas`, `Roda` |
| **Painéis** | `K` (Atalhos), `G` (Gráficos), `I` (Info técnica), `F`/`F9` (Desempenho), `B` (Placar), `N` (Cartão benchmark), `T` (Tema), `H`/`F10` (Ocultar UI), `Esc` (Fechar modal) |
| **Áudio** | `M` (Música ON/OFF), `-` / `+` (Volume) |

---

## 6. Gráficos v4, calibração e registro de medidas

1. **Contrato v4 (`benchmark/contrato/painel.json`) e auditoria real da engine instalada:** sempre conferir na API/código da versão exata instalada (não em docs antigos) quais recursos existem nativamente (ex.: Unity 6.7 URP 17.7.0 tem `VolumetricFogRendererFeature` e `SurfaceCacheGIRendererFeature`; Babylon 9.0+ tem Frame Graph v1.0 com `FrameGraphVolumetricLightingTask`). Implementar e registrar `efeitos_pedidos`, `efeitos_efetivos` e `indisponiveis` para todas as chaves, inclusive tema `claro`/`escuro`, modo `Só Chão` (`estudio = false`) e todos os exclusivos do `Personalizado`.
2. **Iluminação de estúdio fiel ao Bevy (luminárias acesas × feixes volumétricos focais):**
   - **Luminárias do teto e softboxes:** aplicar emissão HDR em `holofote_lente_0..9`, `uplight_lente_0..5` e `softbox_luz_0..3` proporcional a `Holofotes Força` (acendendo no teto, refletindo no piso via SSR e disparando Bloom/Lens Flare; apagando quando a força é `0`).
   - **Separação entre iluminação geral e feixes volumétricos:** `key`/`rim` iluminam os objetos sem gerar névoa atmosférica global. `Feixes Volumétr.` deve projetar **cones focais estreitos** vindos das luminárias do teto (`show_esq`/`show_dir`) + luzes de banho de cor (`banho_esq`/`banho_dir`/`neon_globo`) mantendo densidade global baixíssima para não lavar o estúdio escuro em névoa cinzenta.
3. **Pós-processamento real no build final (sem stripping silencioso):**
   - Confirmar visualmente no binário/exportação final (não só no Editor) que **cada** toggle de pós (`Bloom`, `DoF Bokeh`, `Motion Blur`, `Vinheta`, `Aberração Cromática`, `Lens Flare`, `Film Grain`, `GI`) altera a imagem de fato.
   - No `DoF (Bokeh)`, recalcular `focusDistance` dinamicamente para a distância do globo focado sempre que a câmera mover ou trocar de vista (globo nítido, fundo desfocado).
4. **Calibração por imagem (`TASK-SPIKE-023`):** validar com `node benchmark/calibracao/comparar.mjs` em `escuro` e `claro` (tolerância `±5%`) e gravar apenas ajustes necessários em `calibracao.<engine>.<tema>`. **Exceção: o Unreal é a referência visual** (decisão do mantenedor, 19/12/2026): a comparação com o Bevy é registro, sem meta, e a luz dele é a calibrada a olho.
5. **Métrica multi-globo (`fisica.custo_s` e `fisica.r`):** quando cada globo roda em thread própria, reportar `custo_s = max_k(custo_s_slot)` (tempo de parede paralelo, para que `r < 1` signifique física em tempo real como no Bevy) e salvar a soma de CPU das threads em `extra.custo_cpu_soma_s`.
6. **Gravação automática no desktop:** se `POST /medida` no `servir.mjs` não responder, acionar `node benchmark/registro.mjs gravar <arquivo>` para validar no esquema e gravar em `benchmark/resultados/<engine>/<plataforma>/` + `indice.json`.

---

## 7. Otimização justa de renderização e armadilhas de FPS (`1..7` globos)

Regra de ouro: **nunca trapacear no modo parado nem desligar efeitos do contrato v4** — toda otimização abaixo deve atuar igualmente durante a medição real de 70 s.

1. **Usar sempre os modelos enxutos atuais de `assets/sorteio/`:**
   - Fonte canônica pós-`TASK-REF-008`: `assets/sorteio/globo_stresa_th.glb` (~101k triângulos/globo) e `assets/sorteio/estudio_tv.glb` (~22k triângulos após `dedup`).
   - **Armadilha:** nunca copiar `web-compacta/{globo,estudio}.glb` antigos do laboratório E2 (~217k triângulos/globo por causa de parafusos antigos). Em engines web, gerar `meshopt` diretamente de `assets/sorteio/` no script `preparar.mjs`.
2. **Hardware instancing obrigatório nos `1..7` globos:**
   - Clonar cada globo inteiro multiplica draw calls por 7 (~860+ draw calls/passe só nos globos).
   - Instanciar todas as peças compartilhadas (`InstancedMesh` no Babylon/Three, `MeshInstance3D` compartilhado/GPU instancing no Unity/Unreal) e clonar **apenas `tv_mesa_tela`** (1 malha/globo) para permitir material independente (TV 2D vs feed ao vivo `CAM 2`).
3. **Bolas (`60..420`) em 1 único draw call (ou batch instanciado):**
   - Nunca criar `420` meshes/materiais individuais (em `Alta` isso vira `840+` draw calls somando passe principal e mapa de sombra).
   - Usar `ThinInstance` / `InstancedMesh` / `MultiMesh` / `GPU Instancing` com **1 malha de esfera** (tesselação equivalente ao Bevy `Sphere::uv(40, 24)` ≈ 1.760–1.950 triângulos), **1 material PBR** e atributo por instância `vec4(r, g, b, numero)` alimentando o shader SDF de bola (`bola.wgsl` / GLSL).
4. **RenderTarget da `CAM 2` desligado fora da captura/`[V]`:**
   - Quando `!cam2Ativa` (ou `tvs_mesa == false && !mostrarPip`), **remover/desativar completamente** o `RenderTargetTexture`/`SubViewport` da lista de render targets ativos (não confiar em constantes inexistentes ou `refreshRate` parcial que continuem re-renderizando a cena).
   - Restringir `renderList` / camada da `CAM 2` ao globo alvo + bolas e atualizar a `1/2` dos quadros (`30–60 Hz`) em baixa resolução (`320×200`) sem pós-processamento.
5. **Sombras, luzes, matrizes estáticas e picking:**
   - **Não criar `ShadowGenerator`/shadow map** para luzes permanentemente apagadas (ex.: `show_esq` e `show_dir` em engines sem neblina volumétrica). Quando `sombras == false`, suspender o refresh do shadow map (`refreshRate = 0`).
   - Limitar `maxSimultaneousLights` ao número real de luzes ativas (no máximo **6**: ambiente + `key` + `rim` + 3 áreas), evitando compilar UBOs/shaders maiores para luzes desativadas.
   - Congelar matrizes de mundo (`freezeWorldMatrix` / flag `Static`) nas malhas estáticas do estúdio e nas peças não animadas dos globos (atualizando apenas ao mudar `nGlobos`), e desabilitar picking/raycast automático em `pointermove` quando não usado.
6. **UI/DOM sem thrashing por quadro:**
   - Em UI web (HTML/DOM), fazer cache do último `transform`, `hidden` e texto aplicados em cada slot dos placares (`7 × 6 = 42` esferas): nunca reescrever `style.transform = 'scale(1.000)'` todo quadro quando o slot não estiver animando.
7. **Largada multi-globo sem esperas artificiais na física:**
   - Ao preparar `Medir` com `N > 1` globos em Web Workers / threads, aguardar **todos os `N` slots** atingirem `BLOCO_INICIAL_S` (`0,25 s`) — não apenas o slot `0` — para evitar `fisica.esperas > 0` no 1º segundo.
8. **Qualidade visual PBR / pós-processamento (armadilhas de calibração):**
   - **SSR em metais (`aco`, `arco`):** fornecer `environmentTexture` (HDRI) ao pipeline SSR, usar `reflectivityThreshold`, `selfCollisionNumSkip` e `strength` moderada para não substituir o IBL por reflexo preto em metais de alta metalicidade (`0,98`).
   - **RectAreaLight especular:** verificar se o shader da engine satura ou gera canais negativos quando `intensity × specular > 1` (como no `computeAreaSpecularLighting` do Babylon 9.39).
   - **LEDs sob ACES:** ajustar `emissiveIntensity` e `albedoColor` para que todas as 7 cores de `CORES_LED` continuem distinguíveis sob tone mapping ACES (evitando estouro para branco puro).
   - **Contador de `draw_calls`:** garantir reset por quadro (ex.: `engine._drawCalls.fetchNewFrame()` antes de `scene.render()` no Babylon) para não gravar soma acumulada da sessão inteira no JSON.
   - **Cache de pipelines antes da largada (Vulkan):** empacotar o cache de PSO no build e só largar a medida depois da pré-compilação terminar (Unreal: `FShaderPipelineCache::NumPrecompilesRemaining() == 0`, com `r.Vulkan.EnablePSOFileCacheWhenPrecachingActive=1`). Sem isso, a 1ª medida depois da instalação paga compilação de shader em engasgos que as seguintes não têm.
   - **Luz ambiente sem `HemisphericLight` sobre `clearCoat`:** no Babylon 9.39, `HemisphericLight` ativa entra em `computeClearCoatLighting` usando `diffuse` mesmo com `specular = Black`, estourando materiais com verniz para branco chapado quando `IBL = OFF` (`Mínima`). Usar `scene.ambientColor` + `mat.ambientColor = White` (espelho do `AmbientLight` do Bevy).

---

## 8. Portão obrigatório antes de entregar ao usuário

1. Checagem de sintaxe/compilação da engine sem erros.
2. Conferir métricas de render em `Alta` com **1 globo e 7 globos** (draw calls, triângulos, FPS estável antes/durante/depois da `CAM 2`, zero erros de console/rede).
3. Captura headless/automatizada do **build final** cobrindo: vista padrão (`escuro` e `claro`), `[I]`, `[K]`, `7 globos`, `globo_frontal`, `geral_movel`, `--reproduzir`, bolas sorteadas 2D no placar e na TV, modo **`Personalizado`** com pós-processamento ligado (`Bloom`, `DoF`, `Aberração`, `Vinheta`, `Lens Flare`, `Film Grain`, `GI`) e **`Feixes Volumétr.`** focais — inspecionando visualmente as imagens para garantir efeito real de cada chave, centralização 2D, zero sobreposição, zero truncamento e enquadramento fiel.
4. `node --test benchmark/registro.test.mjs` (todos ok), `node benchmark/calibracao/comparar.mjs` (`±5%` em `escuro` e `claro`; no Unreal, registro) e `node mentor.mjs task gates <ID>` (`100%` aprovados) **após a última edição**.
