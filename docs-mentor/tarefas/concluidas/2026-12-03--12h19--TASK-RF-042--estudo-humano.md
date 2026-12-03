# TASK-RF-042 — Unificar parafuso eixo_catraca sem fenda e modo cenario So Chao (Antes) com diagnostico de FPS

## Plano de Engenharia (Portao 1 aprovado)

### Escopo e arquivos alterados
- `ferramentas/blender/preparar_globo_th.py` e `assets/sorteio/globo_stresa_th.glb`
  - Adiciona `unificar_eixo_catraca()` via `bmesh`: remove as duas tampas internas planas da fenda central de `10,54 mm` (`X = -4,45 mm` ate `+6,10 mm`) no objeto `eixo_catraca`, conecta os dois aneis cilindricos abertos com `bmesh.ops.bridge_loops` (32 faces continuas suaves) e recalcula normais. Nenhum `.blend` original e alterado.
- `src/sorteio/mod.rs`
  - Marca a raiz de `estudio_tv.glb` com `RaizEstudioTv`.
  - Spawna o piso fosco original (`PisoSimplesAntes`: `Plane3d(10×8)` em `y = -0.02`, `perceptual_roughness: 0.90`, inicialmente oculto) e as 2 `DirectionalLight` simples originais (`LuzDirecionalAntes`, `9.000` e `4.000` lx, inicialmente ocultas), replicando o modelo `5420f2a`.
  - Adiciona flags CLI `--so-chao` e `--sem-vsync`, log `[CAPTURA]` de FPS/frame/fisica e guards de `Changed<Visibility>` em `atualizar_hud` / `atualizar_hud_desempenho`.
- `src/sorteio/graficos_ui.rs`
  - Adiciona `ModoCenario` (`EstudioTv` | `SoChaoAntes`) com snapshot `EstadoAntesSoChao` que desliga estudio (156 malhas), 11 luzes clustered, `FogVolume`, `IBL` (`GeneratedEnvironmentMapLight` removido), `Hdr`, pos-processamento, `Câmeras TV` e acessorios `cam_mesa_*` / `tv_mesa_*` (`PapelMaterialCena::AcessorioTvCam`), restaurando tudo intacto ao voltar para `EstudioTv`.
  - Adiciona botao **`Cenário`** (`ESTÚDIO TV` / `SÓ CHÃO (ANTES)`) e toggle **`VSync (Monitor)`** (`ON (VSync)` / `OFF (Livre)`) no topo do painel `[G]`, sincronizados pelo sistema dedicado `aplicar_modo_cenario`.
  - Adiciona guards de `Changed` em `interagir_painel_graficos` (incluindo `config.mouse_sobre_painel` para nao marcar `ResMut<ConfigGrafica>` alterado todo frame) e teste unitario `alternar_cenario_so_chao_e_restaurar_estudio`.
- `src/sorteio/placar_tv.rs` e `src/sorteio/multi_globo.rs`
  - Adiciona guards de `Changed` antes de gravar `Node`, `Visibility` e `Camera.is_active` (6 cameras PiP), eliminando relayout Taffy da UI e re-extracao de cameras inativas a cada frame.

## Desfecho e Validacao Real

### 1. Unificacao do parafuso `eixo_catraca`
- Log Blender: `[TH-2.7] eixo_catraca unificado: fenda central de 10.54 mm fechada com 32 faces contínuas` | `[AUDITORIA] OK: 65 objetos, 117705 faces | agitador folga mínima vs camara = +5.49 mm`.
- Close-up frontal em `--release` (`rf042-parafuso-unificado.png`) confirma parafuso continuo de ponta a ponta atraves da catraca acrilica translucida, sem divisao nem emenda de sombreamento.

### 2. Descoberta definitiva sobre o misterio dos FPS (`120 -> 95 FPS`)
A investigacao empirica na RX 6600 (Vulkan / RADV, Ubuntu 26.04 Wayland com 2 monitores: `HDMI-1` `1920x1080 @ 119.93 Hz` e `DP-3` `2560x1080 @ 59.91 Hz`) provou numericamente que **os FPS nao sumiram**:
- Sob `PresentMode::AutoVsync` (`Fifo`), tanto `Só Chão (Antes)` quanto `Estúdio Base` marcavam exatamente **`95.9 FPS` (`10.43 ms`, `1% low: 59 FPS`)** mesmo com `GPU_BUSY = 9%` a `700 MHz`!
- A conta exata revelou a causa: `4 / 5 × 119.93 Hz = 95.94 FPS` (`10.423 ms` de media, `1% low = 59.9 FPS`). Sob Wayland `Fifo` com dois monitores de taxas mistas (`120 Hz` + `60 Hz`), 1 em cada 5 frames era quantizado pelo compositor para `16.68 ms` (`2× VSync`), derrubando artificialmente a leitura de FPS.
- Ao desligar o VSync (`--sem-vsync` / botao **`VSync (Monitor): OFF (Livre)`** em `[G]`):
  - **`Só Chão (Antes)`:** **`280.0 FPS`** (`1% low: 228.1 FPS`, **`3.57 ms/frame`**)!
  - **`Estúdio TV (Base)`:** **`276.2 FPS`** (`1% low: 231.7 FPS`, **`3.62 ms/frame`**) — o estadio completo de 156 malhas custa apenas **`0.05 ms`**!
  - **`Estúdio TV (Padrão SMAA + SSAO + Feixes Volumétricos + Câmeras TV)`:** **`57.3 FPS`** (`17.44 ms/frame`, custo real de GPU dos efeitos de show, principalmente `VolumetricFog` ~5-6 ms e `SSAO` + `SMAA`).
- Adicionalmente, a eliminacao de mutacoes incondicionais por frame de `Node`, `Visibility`, `Camera.is_active` e `ConfigGrafica` removeu relayouts Taffy e re-extracoes desnecessarias.

### Achados fora do escopo (lista fechada)
- Nenhum achado de seguranca, dado pessoal, requisito contradito ou gate vazio.

```json mentor:memoria
{
  "resultado": "Concluido: parafuso eixo_catraca unificado sem fenda (10.54 mm fechada com 32 faces), modo Cenario So Chao (Antes) + toggle VSync (Monitor) adicionados ao painel [G], higiene de Changed em UI/cameras aplicada e diagnostico empirico provou 280 FPS (3.57 ms) em So Chao e 276 FPS (3.62 ms) em Estudio Base sem quantizacao VSync.",
  "aprendizados": [
    "No Ubuntu Wayland com monitores de taxas mistas (119.93 Hz + 59.91 Hz), PresentMode::AutoVsync (Fifo) pode quantizar 1 em cada 5 frames para 2x VSync (4/5 x 119.93 = 95.94 FPS / 10.43 ms) mesmo quando o motor entrega 280 FPS reais (3.57 ms/frame) com GPU a 9%.",
    "Sempre medir gpu_busy_percent + PresentMode::AutoNoVsync antes de atribuir queda de FPS a malhas 3D: o estudio completo de 156 malhas custou apenas 0.05 ms (3.57 ms -> 3.62 ms).",
    "Evitar mutacoes incondicionais por frame em Node, Visibility, Camera.is_active e ResMut<ConfigGrafica> no Bevy 0.20, pois disparam relayout Taffy e deteccao Changed<T> desnecessarios."
  ],
  "armadilhas": [
    "No Bevy 0.20, EntityCommands::remove::<(...)>() aceita tuplas de no maximo 15 componentes (limite do trait Bundle); dividir listas maiores em dois remove::<(...)>().",
    "Executar o binario release diretamente fora de `cargo run` exige CARGO_MANIFEST_DIR apontando para a raiz do projeto para o AssetServer localizar assets/."
  ],
  "limites_conhecidos": [
    "Com VSync OFF (Livre) o app pode ultrapassar 270 FPS em modo Base/So Chao elevando consumo energetico; por isso o padrao permanece VSync ON com alternancia em 1 clique no painel [G]."
  ]
}
```
