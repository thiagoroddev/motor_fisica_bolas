# TASK-RF-039 · Multiplicacao de globos (1 a 6 em linha reta) para estresse 240 Hz, TVs 3D individuais e auditoria de aleatoriedade

## Plano Tecnico Integral (Portao 1 + Replanejamento Validado)

1. **Modulo `src/sorteio/multi_globo.rs`:**
   - Constantes `MAX_GLOBOS = 6` e `ESPACAMENTO_GLOBOS_M = 1.02`, funcoes puras `posicoes_x_globos(n)`, `escala_x_podio(n)`, `enquadramento_camera_para_globos(n)` e `fov_vertical_para_globos(n)`.
   - `AuditoriaAleatoriedade` calculando em tempo real dezenas unicas ativas, percentual de divergencia entre globos, cobertura do universo (1..60), jogos concluidos e pares de combinacoes identicas.
   - **UI adaptativa sem espaco fantasma (`Display::None`):**
     - Com **1 globo**: pilula compacta colada (~7 px) logo acima do placar classico com **`Quantidade de Globos`** + **`Aumentar [Q]`** `:` **`Diminuir [E]`** (subindo apenas quando aparece a faixa de ordem crescente 6/6).
     - Com **2..6 globos**: expande automaticamente para o deck completo com contador `N / 6`, `Iniciar Todos`, `Reiniciar`, resumo de aleatoriedade e cards individuais `G1 [1]` .. `G6 [6]`.
2. **Orquestracao paralela e ECS multi-instancia (`src/sorteio/mod.rs`):**
   - `EstadoSorteio` refatorado para `globos: Vec<InstanciaGlobo>` com sementes distintas (`+1009` por instancia) e `RecursosVisuaisGlobo` compartilhando 1 malha de esfera + 60 materiais de bola + 1 handle de cena glTF entre todos os globos.
   - `sincronizar_cena_multi_globo` cria/remove entidades `RaizGlobo3d` e `BolaVisual { globo, indice }`, reposiciona os globos em X, alonga `podio_*` em X (`PodioEstudioEscalavel`) e reenquadra camera/FOV automaticamente para caberem todos os `1..6` globos lado a lado.
   - `passo_fixo` paraleliza os `2..6` globos via `bevy::tasks::ComputeTaskPool::get().scope` a 240 Hz (4 subpassos) e registra cada sorteio concluido na auditoria.
   - Atalhos `Q` (aumentar) / `E` (diminuir), `1..6` (disparo/reinicio individual), `Espaco` (iniciar todos), `R` (reiniciar todos com novas sementes) e flag CLI `--globos <1..6>`.
3. **Blender (`ferramentas/blender/gerar_estudio_tv.py` e `ferramentas/blender/preparar_globo_th.py`):**
   - Remove a mini camera fixa do `estudio_tv.glb` e incorpora `cam_mesa_*` + no articulado `cam_mesa_cabeca` dentro de `globo_stresa_th.glb`, garantindo que cada uma das 1..6 mesas tenha sua propria camera posicionada exatamente sobre o tampo.
   - Modela a **TV broadcast 3D em relevo** na face frontal azul do pedestal logo abaixo da caixa coletora zig-zag (`tv_mesa_suporte`, `tv_mesa_moldura` chanfrada, frisos metalicos, `tv_mesa_led_base` sincronizado com a cor LED personalizavel e tela plana 16:10 UV-mapeada `tv_mesa_tela`).
   - Melhora a leitura geometrica do acrilico na calha (`caixa-coletara-principal`) e na placa lateral da catraca (`placa-lateral`) com `acrilico_calha` (`Alpha: 0.30`) + bordas cortadas lapidadas (`bordas_do_acrilico`, `Alpha: 0.58`), mantendo a cupula do globo (`camara`) cristalina (`Alpha: 0.06`).
4. **TVs 3D individuais por globo e integracao grafica (`placar_tv.rs`, `graficos_ui.rs`, `audio_sorteio.rs`):**
   - Cria 6 instancias de `EstadoMonitorPip`, 6 cameras `CameraCatracaPip { globo }` (`RenderTarget::Image`, `480x300` para G1 e `320x200` para G2..G6) e 6 materiais `unlit` aplicados automaticamente a `tv_mesa_tela` de cada globo (`marcar_telas_tv_mesa`).
   - Gira cada `cam_mesa_cabeca` em coordenadas locais do seu globo (`GloboId`) e alterna entre 60 FPS (ate 2 capturas), 30 FPS intercalado (3..6 capturas simultaneas) e rodizio ocioso (1 camera/frame) para manter 50–60 FPS reais.
   - `graficos_ui.rs` sincroniza `DeferredPrepass`/`DepthPrepass`/`Tonemapping` em **todas** as 6 `CameraCatracaPip` (via `for pip_ent in &q_cam_pip`) e vincula `tv_mesa_led_base` a cor LED primaria.

## Decisoes tomadas

- **Paralelismo nativo via `ComputeTaskPool::get().scope`:** manteve 6 globos completos (**360 bolas a 240 Hz**) em `~2,43–2,93 ms/passo` (< `4,17 ms` de orcamento) sem adicionar nenhuma crate externa.
- **TV diegetica 3D + mini-camera dentro de `globo_stresa_th.glb`:** resolve o deslocamento da mini-camera em multi-globo e permite acompanhar o close-up individual de todos os 6 globos simultaneamente na propria frente de cada mesa, sem poluir a tela com 6 janelas HUD.
- **Intercalamento 60/30 FPS das subcameras TV:** mantem 50 FPS em `--release` mesmo com os 6 globos capturando ao mesmo tempo com toda a pilha Bevy 0.20 ligada (`ACES Fitted`, `SSR`, `SSAO`, `RectLight`, `VolumetricFog`, `TAA+CAS`, `Bloom`).

## O que nao foi feito, e por que

- Nenhuma alteracao no solver fisico em `src/physics/` nem nos arquivos `.blend` originais do mantenedor.

## Testes de descoberta

- `src/sorteio/multi_globo.rs > posicoes_simetricas_para_1_a_6_globos_em_linha_reta`: valida simetria, espacamento, cabimento na sala e escala X do podio.
- `src/sorteio/multi_globo.rs > auditoria_aleatoriedade_mede_divergencia_e_jogos_identicos`: valida contagem de dezenas unicas, divergencia, cobertura e deteccao de jogos identicos.
- Auditoria Blender em `preparar_globo_th.py`: valida `cam_mesa_cabeca`, `tv_mesa_tela` com camada UV, folga do agitador (`+5,49 mm`) e zero faces coplanares no motor/pedestal.

## Aprendizados

- `bevy::tasks::Scope::spawn` recebe `async move { ... }` (Future), nao closure sincrono.
- No modo `Deferred`, `q_cam_pip.single()` falhava silenciosamente ao existir >1 `CameraCatracaPip`, deixando as subcameras sem `DeferredPrepass` (renderizando apenas malhas transparentes sobre fundo preto); iterar com `for pip_ent in &q_cam_pip` restaurou a renderizacao completa em todas as 6 TVs e na `CAM 2`.
- Em Bevy UI FlexBox, `Visibility::Hidden` preserva a altura do container; usar `Display::None` nos elementos multi-globo eliminou o espaco vazio entre a pilula inicial e o placar do sorteio.
- O caractere Unicode minus `U+2212` nao existe em `NotoSans-Regular.ttf`; usar ASCII `-`.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Execute `cargo run --release -- --sorteio` e confira a pilula compacta **`Quantidade de Globos  Aumentar [Q] : Diminuir [E]`** colada logo acima do placar, alem da TV frontal na mesa e da calha/catraca de acrilico mais legivel.
2. Pressione **`Q`** ate `6 / 6` globos (e **`E`** para diminuir): confira todas as 6 mini-cameras posicionadas corretamente sobre cada mesa e as 6 TVs frontais exibindo sua propria camera.
3. Pressione **`1`..`6`** (ou clique em **`G1`..`G6`**) para disparar globos isolados, ou **`Espaco`** / **`Iniciar Todos`** para disparar todos os 6 juntos — observe cada TV mostrar o close-up da sua propria bolinha caindo na calha enquanto o deck inferior audita a aleatoriedade.
4. Pressione **`G`** (troque a cor LED primaria e veja o filete da base da TV acompanhar) e **`H`** para modo palco limpo.

## Desfecho e Validacao Real

- **Capturas reais em `--release` (`--sem-audio`, RX 6600 Vulkan):**
  - `1 globo` inicial (`multi-v3-1globo-compacta.png`): pilula **`Quantidade de Globos  Aumentar [Q] : Diminuir [E]`** colada logo acima do placar, zero espaco fantasma, mini-camera e TV frontal montadas na mesa.
  - `1 globo` em captura (`multi-v3-1globo-captura-tv.png` e `multi-v3-closeup-calha.png`): **56–58 FPS**, `1,25 ms/passo`, bola `49` nitida na `CAM 2` e acrilico da calha (`acrilico_calha` + 197 bordas lapidadas) e da catraca (`placa-lateral` + 1116 bordas) com geometria imediatamente legivel sem ocultar o globo.
  - `6 globos` simultaneos (`multi-v3-6globos-tvs.png`, **360 bolas a 240 Hz** + **6 TVs 3D ao vivo** + pilha grafica completa): **50 FPS** durante 6 capturas simultaneas, **`2,43 / 4,17 ms`** de fisica paralela, todas as 6 mini-cameras no lugar exato, todas as 6 TVs exibindo ao vivo sua propria bolinha (`49`, `53`, `28`, `43`, `01`, `59` — **6/6 unicas, 100% divergencia, 0 jogos iguais**).
- **Integridade da fisica:** `git diff --stat src/physics/` vazio.
- **Gates formais:** verificados via `node mentor.mjs task gates TASK-RF-039` e `node mentor.mjs verificar`.

```json mentor:memoria
{
  "resultado": "Modo multi-globo (1 a 6 globos em linha reta, 360 bolas a 240 Hz em paralelo via ComputeTaskPool) entregue com mini-camera PTZ e TV broadcast 3D individual por mesa (RenderTarget::Image ao vivo), acrilico de calha/catraca com leitura geometrica aprimorada, UI inicial compacta colada ao placar (Aumentar [Q] : Diminuir [E]) e auditoria de aleatoriedade ao vivo.",
  "aprendizados": [
    "No pipeline Deferred do Bevy 0.20, todas as cameras RenderTarget::Image precisam receber DepthPrepass+DeferredPrepass; usar iteracao (for pip_ent in &q_cam_pip) em vez de single() evita cameras secundarias renderizarem so geometria transparente.",
    "Em Bevy UI FlexBox, ocultar elementos opcionais com Display::None (e nao apenas Visibility::Hidden) evita espaco fantasma no layout.",
    "Intercalar subcameras TV ativas (60 FPS ate 2 globos, 30 FPS em 3..6 capturas simultaneas e rodizio ocioso) mantem 50-60 FPS mesmo com 6 TVs 3D ao vivo + pilha grafica completa."
  ],
  "limites_conhecidos": [
    "Com 2..6 globos, o monitor HUD CAM 2 da lateral direita e o placar unico ficam ocultos porque cada mesa passa a exibir seu proprio close-up na TV 3D frontal e o deck inferior mostra os resultados de G1..G6."
  ]
}
```
