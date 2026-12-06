# Planejamento Prévio · Acabamentos Realistas, Estúdio de TV e Portabilidade Multi-Engine (`--sorteio`)

- **Data:** 2026-12-01
- **Status:** Etapas 1 (`TASK-RF-032`), 2 (`TASK-RF-033`), 3 (`TASK-RF-034`) e 4 (`TASK-RF-035`) concluídas; pronta para a Etapa 5 opcional (ponte multi-engine) ou novos refinamentos
- **Contexto anterior concluído:** `TASK-RF-031` (`docs-mentor/tarefas/concluidas/2026-12-01--19h00--TASK-RF-031--estudo-humano.md`), `TASK-RF-032` (Etapa 1), `TASK-RF-033` (Etapa 2), `TASK-RF-034` (Etapa 3), `TASK-RF-035` (Etapa 4) e relatório consolidado `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`
- **Referência visual do mantenedor:** `docs-mentor/rascunhos/anexos/2026-12-01--referencia-estudio-tv-sorteio.jpg`

---

## 1. Pedido do Mantenedor

> "agora é fazer acabamentos. Ajustar materiais, iluminação, estilo realista. Criar o cenario na sala, como um sorteio na tv. Aparecendo na tela maior qual numero saiu, musica de fundo. uma coisa de cada vez. Eu vou depois testar isso em várias engines, ver qual fica melhor em grafico e desempenho."

---

## 2. Embasamento das Mudanças Recentes (`TASK-RF-031`, base desta nova fase)

Esta tabela consolida **o porquê físico, matemático e de engenharia** de cada alteração concluída na F6b antes de entrarmos nos acabamentos visuais (detalhes completos e medições em `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`):

| Mudança (commit) | Problema observado | Embasamento técnico / físico | Critério preservado |
|---|---|---|---|
| **Overlay de desempenho `[F9]` e `[X]`/`[F10]`** (`20b912a`, `ee09cc8`) | Quedas de FPS na captura lenta sem visibilidade de causa nem separação entre GPU e solver. | Medição via `Time<Real>` (sem distorção de `max_delta`) em janela fixa de `0,5 s` com `FPS`, `1% low` (P99 de 180 frames), `mín 5s`, `pior 5s`, `ms/passo` de física, ilhas e contatos. | Diagnóstico objetivo antes e depois de qualquer ajuste gráfico ou físico. |
| **Velocidade lenta `6,75 rpm`, curva `smoothstep` e retomada em `270°`** (`eab923b`) | Transições bruscas de rotação, velocidade lenta baixa demais (`4,5 rpm`) e retomada atrasada após a próxima pá passar pelo furo. | Curva em S $S(x)=3x^2-2x^3$ garante derivada (aceleração angular) nula nas extremidades das rampas (`1,4 s` / `1,5 s` / `2,4 s`); detecção de cruzamento da próxima pá em `270°` com `espera_da_catraca_s = 0,5 s` sincroniza a aceleração. | Movimento realista sem trancos mecânicos e captura determinística. |
| **Otimização exata de pilha densa e repouso em `Finishing`** (`2d91a90`) | Na fase lenta (`66–83` pares simultâneos), o passo físico subia para `3,88 ms` (pico `5,34 ms > 4,17 ms`), disparando espiral da morte (`6–10` passos fixos/frame, `25,7 FPS`). | `ZONA_CALHA` isola 15 formas da calha/zigue-zague das 54 bolas na câmara; pré-cálculo de esferas envolventes (1×/subpasso) e rotações dos 6 rotores (1×/micro-passo) sem alocações; reuso de `Toque` e `geom_pares` na 1ª metade do Velocity-Verlet; descarte por `length_squared`; raiz quadrada direta para Hertz $n=1{,}5$ sem `libm::powf`; repouso em `Finishing` ao parar os rotores com `scene.wake` quando `ROTOR_PINO` translada. | **100% exato** (zero aproximação da física), determinismo bit-a-bit intacto; razão no benchmark caiu de `0,708` para **`0,358`** (meta `≤ 0,50`) e FPS na fase lenta subiu para `70–117 FPS`. |
| **Trava `max_delta = 1/30 s`** (`ee09cc8`) | Picos pontuais de SO/GPU podiam acumular passos fixos indefinidamente no `FixedUpdate`. | Limitar `Time::<Virtual>::set_max_delta(1/30 s)` impõe teto de 8 passos fixos/frame a 240 Hz, impedindo espiral da morte sem alterar o passo fixo determinístico de `1/240 s`. | Frame pacing estável mesmo sob picos externos de GPU. |
| **Pás `th-2.8.1` simetrizadas (3×120°)** (`28a49ad`) | As 3 pás editadas manualmente tinham variações entre si e abas altas que amontoavam bolas. | `ferramentas/blender/preparar_globo_th.py` extrai o Setor 0 mais limpo de `globo3-catraca-completo-editato-th-2.8.1-atual.blend` e replica por rotação exata a `0°`, `120°` e `240°` sem tocar o `.blend` fonte. | Simetria geométrica exata e zero retenção de bolas nas pás. |
| **Números grandes sublinhados em SDF** (`af52b75`) | Números pequenos demais e sem traço inferior (referência Mega-Sena da Caixa). | Textura ampliada de `256×192` para `512×384` com compensação UV equiretangular (`1,32×`), dígitos `0–9` gerados por SDF vetorial anti-aliased e barra inferior sob os 2 dígitos. | Leitura nítida em close e plano aberto sem dependência de fontes bitmap externas. |
| **Correção da queda nos 10 tubos (efeito de Routh)** (`af52b75`) | Bolas oscilavam lateralmente por até `1,58 s` na saída dos tubos estreitos (`R = 28,5 mm`, folga `3,5 mm`). | Trace físico comprovou **aprisionamento orbital giroscópico de Routh** (`~1,8 g` centrífugo sustentado por `μ = 0,90` e rolamento plano `0,003`), agravado pela janela radial em `Tambor::toque_parede`. Corrigido silenciando a parede na projeção cilíndrica vertical do furo e aplicando material conformal côncavo (`rolling_resistance_mult: 12.0`, `mu: 0.45 / 0.35`) restrito aos 10 tubos. | 10/10 sementes (`2026..=2035`) esvaziam em `0,33–0,53 s` sem afetar câmara, pás, catraca ou rampas. |
| **Auditoria geral e alinhamento 3D do agitador** (`f0d461b`) | Na semente `2030`, bolas (`21`, `28`) eram atravessadas pela haste visual e bolas (`40`, `44`) paravam sobre prateleira invisível. | Sobreposição Raio-X no Blender revelou haste e pedestal analíticos em `0,00°` contra a malha real `th-2.8.1` (`base -1,49°`, `ponta +5,72°` — desvio de `24,5 mm`, ~1 raio de bola). Adicionados campos polares 3D em `globe.rs`/`globo_stresa.json` (`base/ponta/inicio/pedestal`) e abas rasas (`16 mm`, `42°`), mais auditoria completa do solver (`solver.rs`, `scene.rs`, `ball_contact.rs`, `kinematic.rs`). | 192/192 testes verdes, zero penetração visual/física na haste, 60/60 dormindo a `120 FPS` (`0,17 ms/passo`) pós-sorteio. |

---

## 3. Diretriz Estratégica da Nova Fase: Portabilidade Multi-Engine (*Asset-First*)

Como o mantenedor pretende **testar este mesmo simulador em várias engines** (ex.: **Bevy**, **Godot 4**, **Unreal Engine 5**, **Unity** e eventualmente **Three.js / WebGPU**) para comparar qualidade gráfica e desempenho lado a lado, toda decisão da fase de acabamentos deve seguir 3 regras:

1. **Núcleo de física permanece 100% Rust puro (`src/physics/`):**
   - Zero dependência de Bevy em `src/physics/`.
   - Futuramente, uma fina camada de exportação (FFI C-ABI via `cdylib` ou gravação determinística de keyframes por semente) permitirá dirigir o mesmo sorteio bit-a-bit em qualquer engine para benchmark visual/FPS justo.
2. **Assets 3D, materiais PBR e iluminação em padrões abertos (glTF 2.0 + HDRI/EXR + texturas PNG/KTX2):**
   - Materiais do globo e da sala definidos como **PBR metálico-rugosidade padrão** (`baseColor`, `metallic`, `roughness`, `ior`, `transmission`, `clearcoat`, `emissive`) no pipeline Blender → `.glb`, evitando lógica gráfica presa a shaders exclusivos de uma única engine.
   - Iluminação ambiente baseada em imagem (**IBL / HDRI** padrão equiretangular), que todas as engines alvo importam diretamente.
3. **Orçamento de desempenho sempre conferido com `[F9]`:**
   - Toda melhoria visual (transmissão, bloom, reflexos, sombras, pós-processamento) será medida com o painel `[F9]` (FPS, `1% low`, `frame time` e `ms/passo`) para separar claramente o custo de **renderização (GPU)** do custo de **física (CPU)** — métrica essencial para a futura comparação entre engines.

---

## 4. Análise da Referência Visual e Embasamento das 4 Etapas

Referência salva em: `docs-mentor/rascunhos/anexos/2026-12-01--referencia-estudio-tv-sorteio.jpg`.

Elementos observados nas referências do mantenedor (estúdio claro de TV + 3 fotos reais da Stresa/Caixa):
- **Direção definida pelo mantenedor (01/12/2026):** **estúdio claro de TV**, **sem cidade ao fundo** — uma sala de estúdio luminosa e elegante com luzes, painéis e arquitetura de TV.
- **Globo e materiais (fotos reais da Stresa/Caixa):** acrílico extremamente límpido no miolo com reflexos especulares brancos nítidos nas curvas e bordas (`IOR 1,49`, `clearcoat`); estrutura, suportes, tampo e cubo em alumínio anodizado prata bem claro/acetinado; hastes, eixo e parafusos em aço inox/cromo polido; gabinete/pedestal azul-marinho laqueado; bolas de borracha acetinada vibrante com brilho especular suave sem estourar os números sublinhados.
- **Placar de transmissão (TV):** faixa lateral direita translúcida destacando cada bola sorteada em formato circular grande com brilho esférico e número em altíssimo contraste.

### Divisão em Fatias Independentes ("uma coisa de cada vez")

| Ordem | Fatia proposta | Escopo técnico e embasamento | Artefatos portáteis gerados | Critério principal |
|:-:|---|---|---|---|
| **1** | **Materiais PBR realistas e iluminação de estúdio claro (`TASK-RF-032` — concluída)** | Materiais PBR padrão (`KHR_materials_clearcoat`, `IOR 1,49`, aço inox, alumínio escovado, acrílico cristalino, pedestal laqueado), HDRI portátil `estudio_tv_ibl.hdr` + `GeneratedEnvironmentMapLight`, `Hdr`/`AcesFitted`/`Bloom`/`Msaa::Sample4`, bolas em borracha natural maciça fosca com 6 faces de dado em 3D, visualizador de colisores `[F8]`, remoção da aba do lado do buraco (`-Z`), atrito calibrado e `rpm_lento = 10,125 rpm`. | `assets/sorteio/globo_stresa_th.glb`, `assets/sorteio/estudio_tv_ibl.hdr`, `ferramentas/blender/gerar_estudio_ibl.py`. | **Concluída:** 120 FPS, benchmark `0,333`, 194/194 testes verdes, validada pelo mantenedor. |
| **2** | **Cenário compacto de estúdio/palco de TV em `.glb` portátil (`TASK-RF-033` — concluída)** | Sala compacta fechada 360° (`12,2 m` Ø × `4,1 m` H, sem cidade ao fundo) gerada por `ferramentas/blender/gerar_estudio_tv.py`: pódio em 2 degraus rente a `Y = 0,000 m` com LEDs quente/ciano, piso acetinado polido com frisos champanhe, telão LED curvo `1024×512` embutido, 3 arcos concêntricos sem penetração, 8 colunas champanhe com tubos LED, painéis ripados laterais, forro com sanca, treliça circular (`box truss`), 10 holofotes e 4 softboxes; iluminação interna na treliça em `src/sorteio/mod.rs` + preset `[F4]` e limites de câmera dentro da sala. | `assets/sorteio/estudio_tv.glb` (`1,41 MB`), `ferramentas/blender/gerar_estudio_tv.py`. | **Concluída:** 117–120 FPS em `--release`, 195/195 testes verdes, `src/physics/` intocado, validada pelo mantenedor. |
| **3** | **Placar de TV fixo + `CAM 2` close-up PTZ na mesa (`TASK-RF-034` — concluída)** | Placar televisivo autoral em `src/sorteio/placar_tv.rs`: barra inferior fixa (`702×87 px`) com 6 esferas 2D HD nas cores oficiais e faixa de ordem crescente ao concluir 6/6; mini câmera broadcast 3D PTZ articulada (`cam_mesa_cabeca`) no tampo da mesa em `estudio_tv.glb`; monitor ao vivo `CAM 2 · CLOSE-UP` (`RenderTarget::Image 480×300`, `Msaa::Off`) abrindo somente com bolinha na catraca/calha (3 s), fechando após a queda com retorno suave da cabeça PTZ para a catraca; atalhos `[B]`, `[V]`, `[X]`/`[F10]` e `--sem-hud`. | `assets/sorteio/estudio_tv.glb` atualizado com mini câmera PTZ, `src/sorteio/placar_tv.rs`. | **Concluída:** 120 FPS em `--release`, 198/198 testes verdes, `src/physics/` intocado, validada pelo mantenedor. |
| **4** | **Música de fundo e áudio do sorteio (`TASK-RF-035` — concluída)** | Sintetizador determinístico `ferramentas/audio/gerar_audio_sorteio.py` (Python + GStreamer → Ogg Vorbis) gerando trilha instrumental em loop contínuo (`17,14 s`, `112 BPM`) e 3 SFX balanceados (`sfx_inicio`, `sfx_captura`, `sfx_conclusao`, `356 KB` totais); controlador `src/sorteio/audio_sorteio.rs` sobre `bevy_audio` nativo com volume por fase, *ducking* suave, pausa sincronizada, atalhos `[M]`/`[-]`/`[+]` e `--sem-audio`. | `assets/sorteio/audio/*.ogg` (4 faixas Ogg Vorbis portáteis), `ferramentas/audio/gerar_audio_sorteio.py`, `src/sorteio/audio_sorteio.rs`. | **Concluída:** 120 FPS em `--release`, 201/201 testes verdes, `Cargo.toml` e `src/physics/` intocados, validada pelo mantenedor. |
| **5** *(opcional)* | **Ponte portátil da física para teste multi-engine** | Expor o núcleo `src/physics/globe.rs` via FFI C-ABI (`cdylib`) ou exportador de trajetória determinística (JSON/binário por frame a 60/120/240 Hz) para dirigir Godot 4 / Unreal / Unity / Three.js com o exato mesmo sorteio. | Biblioteca/exportador desacoplado do Bevy. | Mesmo sorteio (mesma semente) reproduzido em outra engine para comparativo objetivo de gráficos × FPS. |

---

## 5. Riscos e Cuidados Técnicos Mapeados

- **Transparência multicamada no acrílico (`AlphaMode::Blend` vs `specular_transmission`):** no Bevy (e em rasterizadores em geral), `specular_transmission` usa render pass separado de refração e não empilha múltiplos vidros transparentes sobrepostos da mesma forma que ray tracing; é preciso validar em `--release` se a combinação `AlphaMode::Blend` + `clearcoat` + `reflectance` + IBL entrega leitura mais cristalina das 60 bolas internas e melhor FPS do que transmissão refrativa completa.
- **Direitos autorais de assets (HDRI, panorama noturno, música):** usar apenas assets gerados proceduralmente ou de licença aberta compatível (CC0 / MIT), registrando origem e licença no repositório.
- **Independência da física:** nenhuma das Etapas 1 a 4 pode alterar `src/physics/` ou quebrar o determinismo bit-a-bit (`192` testes verdes e razão de física `≤ 0,50`).

## Destino

- Aguardando definição do mantenedor para transformar a **Etapa 1** em tarefa formal (`mentor task nova`) e aprovar o plano individual no Portão 1.
- A seção 3 (portabilidade multi-engine) alimenta o **E2 · Teste da plataforma web** do roteiro `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (05/12/2026).
