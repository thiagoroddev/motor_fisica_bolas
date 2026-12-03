# TASK-RF-040 · Placar multi-globo colorido na lateral com destaque animado, regra de caixa coletora, TVs 2D sob demanda e contraste da mesa

## Plano Tecnico Integral (Portao 1 + Refinamento Validado)

1. **Regra fisica de entrada na caixa coletora, telas 2D e quadrado de destaque em 1 globo (`src/sorteio/placar_tv.rs`):**
   - `bolas_confirmadas_na_caixa(&Globe)`: filtra `globo.numeros_sorteados()` mantendo na lista final de 6 posicoes apenas bolas que ja entraram na caixa coletora (`Lugar::Canaleta | Lugar::Bandeja` ou `y < y_mesa - 0.004`), sem alterar `src/physics/`.
   - `AnimacaoPlacarGlobo`: controla por globo a expansao/retracao suave (`cubic ease-out`) do quadrado de destaque enquanto a bola esta na catraca/calha (`Lugar::Captura | Lugar::Suporte`) e o `pop-in` (`ease-out-back`) de cada bola 2D ao entrar nos 6 slots finais apos cair na caixa.
   - **Placar inferior (1 globo):** adiciona o mesmo quadrado animado de destaque a esquerda (antes dos 6 circulos, `70x70 px`, bola `62x62 px`) e remove o anel/borda grossa da ultima bola ja inserida na lista.
   - **TVs sob demanda (`0 ms` ociosas) + telas 2D broadcast:**
     - `Câmeras TV (PiP) = OFF`: todas as 6 `CameraCatracaPip` ficam `is_active = false`, as TVs ficam totalmente apagadas (escuras), a `CAM 2` fica oculta e as cabecas fisicas `cam_mesa_cabeca` permanecem imoveis.
     - `Câmeras TV (PiP) = ON` e ocioso (`!mon.ativo`): `cam.is_active = false` (`0,00 ms` GPU); cada TV exibe tela 2D procedural cacheada (`"AGUARDANDO SORTEIO"` antes da 1a bola ou `"BOLA SORTEADA"` + esfera 2D colorida + `"BOLA NN"` da ultima bola confirmada).
     - `Câmeras TV (PiP) = ON` e captura ativa (`mon.ativo`): `cam.is_active = true` (60 FPS ate 2 capturas; 30 FPS intercalado em 3..6) com video 3D ao vivo e rastreio PTZ.
2. **Toggle `Câmeras TV (PiP)` e limpeza do modo `Base` (`src/sorteio/graficos_ui.rs`):**
   - Adiciona `ConfigGrafica::cameras_tv` (`true` em `ShowMaximo`/`Equilibrado`, `false` em `Base`) com botao clicavel em `[G]`.
   - Remove `DepthPrepass` (alem de `DeferredPrepass`) das subcameras `CameraCatracaPip` fora do modo Deferred e oculta `RectLight` desligadas com `Visibility::Hidden`.
3. **Placar lateral colorido empilhado sem borda grossa na lista (`src/sorteio/multi_globo.rs` e `src/sorteio/mod.rs`):**
   - Em `2..6` globos, empilha os cards verticalmente na lateral direita (`top: 182 px, right: 16 px`, slide-in suave) com o quadrado animado de destaque a esquerda das 6 esferas 2D HD coloridas (`32x32 px`, todas uniformes sem anel grosso na ultima).
   - Sistemas separados (`atualizar_barra_e_cards_multi_globo` e `atualizar_bolas_e_destaques_multi_globo`) respeitando o teto de 16 parametros do Bevy ECS.
4. **Cores do pedestal e tampo escuro da mesa no Blender (`ferramentas/blender/preparar_globo_th.py` -> `assets/sorteio/globo_stresa_th.glb`):**
   - `pedestal`: azul-bebe neon (`(0.14, 0.56, 0.90)`).
   - `mesa`: material dedicado `tampo_mesa` em grafite escuro fosco (`(0.042, 0.052, 0.072)`, `Metallic: 0.22`, `Roughness: 0.44`).

## Decisoes tomadas

- **Eliminacao do rodizio ocioso continuo das subcameras TV:** o rodizio anterior mantinha 1 camera secundaria ativa em 100% dos frames mesmo ocioso (dobrando o custo de renderizacao com 1 globo); substituir por telas 2D cacheadas (`"AGUARDANDO SORTEIO"` / `"BOLA SORTEADA"`) reduziu o custo ocioso das TVs para `0,00 ms` e entregou uma tela informativa mais bonita.
- **Toggle `Câmeras TV (PiP)` no painel `[G]`:** permite medir ao vivo, com 1 clique, a diferenca exata de FPS com e sem as cameras secundarias, alem de manter o preset `Base` livre de cameras extras.

## Testes de descoberta

- `src/sorteio/placar_tv.rs > animacao_placar_destaque_expande_na_calha_e_retrai_ao_cair_na_caixa`
- `src/sorteio/placar_tv.rs > textura_tv_bola_sorteada_gera_cartao_broadcast_com_texto_e_esfera`
- `src/sorteio/multi_globo.rs > posicoes_simetricas_para_1_a_6_globos_em_linha_reta`

## Aprendizados

- Manter uma `Camera3d` secundaria ativa em 100% dos frames ociosos dobra a carga de renderizacao da cena inteira; desligar a camera fora da captura (`is_active = false`) e exibir uma textura 2D cacheada da ultima bola elimina o gargalo sem deixar telas pretas.
- No modo Forward/`Base`, remover tambem `DepthPrepass` das subcameras e ocultar `RectLight` evita passes residuais na GPU.

## Desfecho e Validacao Real

- **Capturas reais em `--release` (`--sem-audio`, RX 6600 Vulkan):**
  - `rf040-v2-base-fps.png` (`--preset base`, 1 globo): **`Câmeras TV (PiP) OFF`** no topo de `[G]`, TV frontal totalmente apagada, travado no teto VSync **60 / 60 FPS** (`16,7 ms`, sem custo de subcamera).
  - `rf040-v2-1globo-quadrado.png` (1 globo na calha): quadrado dourado animado aberto **a esquerda dos 6 circulos** exibindo bola `49` maior que os circulos enquanto os 6 slots permanecem vazios (`Exibindo bola 49 · 0 / 6`).
  - `rf040-v2-1globo-tv-bola-sorteada.png` (1 globo pos-caixa): quadrado recolhido, bola `49` limpa no slot 1 **sem anel grosso**, com tampo grafite escuro destacando a calha.
  - `rf040-v2-6globos-pos-caixa.png` (multi-globo pos-caixa, **56 FPS**, **`2,11 / 4,17 ms`** de fisica): todas as TVs exibindo ao vivo os cartoes 2D **`BOLA SORTEADA`** + esfera colorida (`49`, `53`, `28`, `43`, `01`) a `0 ms` de GPU, e coluna lateral direita limpa sem anel grosso na ultima bola da lista.
- **Integridade da fisica:** `git diff --stat src/physics/` vazio.
- **Gates formais:** verificados via `node mentor.mjs task gates TASK-RF-040` e `node mentor.mjs verificar`.

```json mentor:memoria
{
  "resultado": "Placar colorido na lateral (2..6 globos) e placar inferior (1 globo) unificados com quadrado animado de destaque antes das 6 posicoes (sem anel grosso na lista), insercao pos-caixa coletora, telas 2D BOLA SORTEADA/AGUARDANDO com 0 ms de GPU fora da captura, toggle Cameras TV (PiP) em [G] (apaga TVs e congela cameras fisicas) e pedestal azul-bebe + tampo escuro.",
  "aprendizados": [
    "Manter subcamera 3D ativa em rodizio ocioso a cada frame dobra o tempo de renderizacao; desligar fora da captura e exibir cartao 2D cacheado reduz custo ocioso a 0 ms.",
    "Remover DepthPrepass das subcameras ao sair do Deferred e ocultar RectLights desligadas limpa completamente o preset Base."
  ],
  "limites_conhecidos": [
    "A janela principal usa VSync padrao (PresentMode::AutoVsync), limitando o teto exibido a taxa de atualizacao do monitor; em monitores 120/144 Hz ou sem VSync, o ganho do modo Base sem subcameras aparece integralmente."
  ]
}
```
