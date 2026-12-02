# TASK-RF-033 · Acabamento 2 · Cenário compacto de estúdio/palco de TV em glTF portátil (`--sorteio`)

## Plano Técnico Preservado (Portão 1)

1. **Cenário portátil Asset-First em Blender (`ferramentas/blender/gerar_estudio_tv.py` → `assets/sorteio/estudio_tv.glb`):**
   - Sala cilíndrica compacta 100% fechada 360° (`RAIO_SALA = 6,10 m`, diâmetro `12,2 m`, altura `4,10 m`), no mesmo porte do piso provisório anterior, **sem cidade ao fundo**.
   - **Pódio heroico central em 2 degraus** com topo exato em `Y = 0,000 m` (contato rente sob o pedestal de `globo_stresa_th.glb`), frisos metálicos champanhe e anéis de LED embutidos (quente no degrau superior, ciano no degrau intermediário).
   - **Piso polido acetinado de palco de TV** (`piso_estudio_polido`, clearcoat `0,88`, roughness `0,18`) com contraste sobre o pódio claro, 3 anéis concêntricos champanhe e 8 raios metálicos.
   - **Telão LED curvo cenográfico (`-60°..+60°`)** com textura procedural HD `1024×512` embutida no GLB (halo luminoso claro-azulado ao centro atrás do globo, ondas diagonais suaves de programa de TV, micro-linhas finas sem moiré grosso e moldura broadcast com filetes LED).
   - **3 arcos esculturais concêntricos** à frente do telão com filetes LED alternados (quente / ciano / quente), 6 barras uplight inclinadas no piso, 8 colunas metálicas champanhe com tubos verticais de LED e painéis ripados acústicos laterais.
   - **Forro de estúdio com sanca iluminada**, treliça circular de alumínio (`box truss` com 24 montantes verticais e 6 tirantes em `Y = 3,32 m`), 10 holofotes apontados para o globo com lentes emissivas e 4 softboxes inclinadas no teto.
   - Normais recalculadas via `bmesh.ops.recalc_face_normals` (com solda de costura em superfícies 360° e tampas laterais em painéis abertos) e `EDGE_SPLIT` a `35°` para arestas vivas limpas em glTF 2.0.

2. **Integração e Iluminação de Palco de TV (`src/sorteio/mod.rs`):**
   - Substituir o `Plane3d` provisório pelo carregamento de `assets/sorteio/estudio_tv.glb`.
   - Trocar `DirectionalLight` externas (que seriam bloqueadas pelo teto fechado da sala) por iluminação interna de palco: 3 `SpotLight`s na treliça (Key quente com `shadow_maps_enabled: true`, Fill frio e Rim traseiro sem shadow map), 1 `PointLight` amplo de softbox no teto e 2 `PointLight`s de banho cenográfico quente/ciano nos arcos traseiros — preservando luz neutra de alto CRI no globo para não alterar as cores das 60 bolas.
   - Adicionar preset de câmera `[F4] Palco` (plano aberto do palco) e limitar a posição da câmera dentro da sala (`R <= 4,90 m`, `Y ∈ [0,08, 3,65] m`).
   - Adicionar teste unitário `estudio_tv_glb_existe_e_e_valido` validando existência, porte e cabeçalho binário `glTF`.
   - **Zero alterações em `src/physics/`.**

## Decisoes tomadas

- **Iluminação interna a partir da treliça (`SpotLight` + `PointLight`) em vez de `DirectionalLight`:** em uma sala 100% fechada 360° com teto sólido (`Y = 4,10 m`), uma luz direcional com shadow map projeta a sombra do próprio forro sobre toda a cena. Posicionar o Key `SpotLight` dentro da sala (`Y = 3,22 m`, na altura da treliça) gera sombras reais do globo sobre o pódio sem bloqueio do teto e mantém apenas 1 shadow map ativo para sustentar `117–120 FPS`.
- **Iteração visual v1 → v2 orientada por capturas reais em `--release`:**
  - Na v1, os arcos traseiros (`arco_tv_2` e `arco_tv_3`) ultrapassavam a corda do telão curvo (`R = 5,08 m`) nas extremidades laterais e a textura `512×256` exibia quadriculado grosso; o piso claro-médio se confundia com o pódio.
  - Na v2, os 3 arcos foram recalculados com verificação geométrica de corda (`hypot(rx, z) <= 4,92 < 5,05 m`), a textura do telão subiu para `1024×512` com gradiente luminoso suave de estúdio de TV, o piso recebeu tom acetinado grafite-azulado para destacar o pódio claro e os anéis LED, a treliça ganhou 24 montantes verticais e foi adicionado banho cenográfico duplo (quente à esquerda + ciano à direita) atrás do pódio.

## O que nao foi feito, e por que

- **Placar televisivo na HUD ("tela maior") e trilha/efeitos sonoros:** fora do escopo desta tarefa; permanecem isolados nas Etapas 3 e 4 do plano `docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`.
- **Alterações na física (`src/physics/`):** explicitamente preservada intocada para isolar o risco visual e manter o benchmark validado na `TASK-RF-032`.

## Testes de descoberta

- `src/sorteio/mod.rs > estudio_tv_glb_existe_e_e_valido`: garante que `assets/sorteio/estudio_tv.glb` existe em disco, tem porte compatível (`> 100 KB`) e cabeçalho binário glTF 2.0 válido (`glTF`).

## Aprendizados

- Em Bevy 0.20, `SpotLight` e `PointLight` usam o campo `shadow_maps_enabled` (mesma nomenclatura de `DirectionalLight`), e não `shadows_enabled`.
- Em cilindros e arcos exportados pelo Blender para glTF 2.0, aplicar `use_smooth = True` sem `EDGE_SPLIT` (35°) causa artefatos escuros de normal interpolada nas tampas planas de 90° (piso e degraus do pódio).
- Em cenários fechados com telão curvo, calcular explicitamente `hypot(raio_x_arco, z_arco) < raio_telao` antes de exportar elimina qualquer intersecção lateral nas vistas amplas.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rodar `cargo run --release -- --sorteio`.
2. Alternar entre `[F4]` (plano aberto do palco), `[F1]` (3/4), `[F3]` (frontal de transmissão) e `[F2]` (macro na catraca).
3. Orbitar 360° (botão direito ou `A`/`D`) e testar o zoom máximo com a roda do mouse, conferindo que a câmera nunca atravessa paredes, piso ou teto e que a sala permanece fechada em todos os ângulos.
4. Pressionar `[Espaço]` para rodar um sorteio observando a legibilidade das bolas de borracha fosca, o brilho sutil dos LEDs do palco e o painel `[F9]` mantendo ~115–120 FPS.

## Desfecho e Validacao Real

- **Artefato gerado:** `assets/sorteio/estudio_tv.glb` (`156` objetos, `21.206` faces, `1.441,8 KB`, textura LED `1024×512` embutida, padrão glTF 2.0 PBR portátil).
- **Validação visual multi-ângulo em `--release` (AMD Radeon RX 6600, 1480×920, MSAA 4×, ACES + Bloom):**
  - `[F4]` Palco amplo: **120 FPS** (`8,3 ms/frame`) — pódio em 2 degraus com LEDs visíveis, 3 arcos limpos sem penetrar no telão curvo, treliça circular com holofotes e banho quente/ciano equilibrado.
  - `[F3]` Frontal: **120 FPS** (`1% low: 103 FPS`, `8,4 ms/frame`) — enquadramento simétrico de transmissão de TV.
  - `[F1]` 3/4: **117 FPS** (`8,6 ms/frame`) — contato rente do pedestal em `Y = 0,000 m`.
  - `[F2]` Macro catraca: **119 FPS** (`8,4 ms/frame`) — cores e numeração 6-faces das bolas preservadas com nitidez, colunas champanhe e ripado acústico visíveis ao fundo.
- **Gates executados e aprovados:**
  - `cargo clippy -- -D warnings`: 0 avisos, 0 erros.
  - `cargo test --quiet`: `195 passed; 0 failed; 4 ignored`.
  - `cargo build --release --quiet`: sucesso sem erros.
  - `git diff --stat src/physics/`: vazio (zero alterações na física).
- **Validação humana:** aguardando inspeção e aprovação do usuário no Portão 2.

```json mentor:memoria
{
  "resultado": "Cenário compacto 360° de estúdio/palco de TV exportado em glTF 2.0 portátil (assets/sorteio/estudio_tv.glb, 1,41 MB, textura LED 1024×512 embutida), iluminação interna de palco na treliça + duplo banho quente/ciano, preset [F4] Palco e limites internos de câmera em src/sorteio/mod.rs, mantendo 117–120 FPS em --release, 195/195 testes verdes e src/physics/ intocado.",
  "aprendizados": [
    "Cenário de estúdio fechado 360° deve usar luzes internas (SpotLight a partir da treliça) para evitar sombra do forro bloqueando a cena.",
    "Em Bevy 0.20, SpotLight e PointLight usam shadow_maps_enabled em vez de shadows_enabled.",
    "Aplicar EdgeSplit (35°) e bmesh.ops.recalc_face_normals no Blender ao exportar cilindros e arcos procedurais para glTF 2.0 elimina sombreamento escuro em tampas planas e faces invertidas.",
    "Arcos planos atrás do globo devem obedecer hypot(raio_x, z) < raio_telao para nunca cruzar o telão cilíndrico nas extremidades."
  ],
  "limites_conhecidos": [
    "Placar televisivo na HUD (Etapa 3) e música de fundo/efeitos sonoros (Etapa 4) permanecem fora deste escopo para as próximas fatias."
  ]
}
```
