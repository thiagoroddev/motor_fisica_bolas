# TASK-RF-036 · Showcase Gráfico Bevy 0.20 · Modo Claro/Escuro, LEDs neon no globo e painel interativo [G]

## Plano Tecnico Integral (Portao 1)

1. **Habilitacao de features nativas do Bevy 0.20 (`Cargo.toml`):**
   - Ativar `area_light_luts` (tabelas LTC obrigatorias para `RectLight` funcionar corretamente) e `bluenoise_texture` (amostragem de alta qualidade para reflexos SSR rugosos) na propria dependencia `bevy = "0.20.0"`, sem adicionar nenhuma crate externa.
2. **LEDs neon no acrilico e mesa do globo (`ferramentas/blender/preparar_globo_th.py` e `assets/sorteio/globo_stresa_th.glb`):**
   - Adicionar 7 frisos emissivos portateis ao gerador Blender do globo (`globo_neon_boca`, `globo_neon_emenda`, `globo_neon_tubos_topo`, `globo_neon_mesa_frente`, `globo_neon_mesa_esq`, `globo_neon_mesa_dir`, `globo_neon_vitrine_base`) com materiais emissivos padronizados, reexportando `assets/sorteio/globo_stresa_th.glb` e validando a auditoria geometrica.
3. **Modulo grafico e painel lateral interativo (`src/sorteio/graficos_ui.rs`):**
   - `ConfigGrafica`, `TemaEstudio` (`Escuro` / `Claro`), `PaletaNeon` (`Ciano + Ouro`, `Cyber Magenta`, `Esmeralda TV`, `Branco Studio`), `ModoAA` (`Off`, `MSAA 4x`, `FXAA`, `SMAA`, `TAA`), `ModoTonemapping` (`AgX`, `AcesFitted`, `TonyMcMapface`, `BlenderFilmic`, `None`), `ModoFiltroSombra` (`Hardware2x2`, `Gaussian`, `Castano13`) e `PresetGrafico` (`ShowMaximo`, `Equilibrado`, `Base`).
   - Iluminacao de palco 100% nativa: `SpotLight` + `VolumetricLight`, `RectLight` (softboxes e telao LED curvo via LTC), `PointLight` (banhos neon e teto) e `FogVolume`.
   - Painel lateral rolavel (`[G]`) inspirado no PlayCanvas com botao de alternancia instantanea `ESCURO (SHOW)` / `CLARO (TV)` (tambem no atalho `[T]`), botoes de preset e controles individuais em tempo real para todos os recursos nativos do Bevy 0.20 (SSR, SSAO, ContactShadows, AA, CAS, Tonemapping, Bloom, DOF Bokeh, MotionBlur, Vignette, ChromaticAberration, DebandDither, Exposicao, Saturacao, IBL e Rugosidade do piso).
   - Guardas automaticos de compatibilidade impedindo combinacoes invalidas no Bevy (`MSAA 4x` desliga automaticamente `SSR`, `SSAO` e `TAA`; ligar `SSR`/`SSAO`/`TAA` troca `MSAA 4x` para `TAA`/`SMAA`), sincronizando tambem `DeferredPrepass` e `Tonemapping` na camera `CAM 2` PiP.
4. **Integracao no modo `--sorteio` (`src/sorteio/mod.rs`):**
   - Conectar sistemas de `graficos_ui` em segundo bloco `.add_systems(Update, (...))`, adicionar atalhos `[G]` e `[T]`, flags CLI (`--tema claro`, `--preset base|equilibrado`, `--sem-painel`) e bloquear zoom da roda do mouse enquanto o cursor estiver sobre o painel `[G]`.
   - Preservar `src/physics/` 100% intocado.

## Decisoes tomadas

- **100% recursos nativos do Bevy 0.20 (zero shaders WGSL customizados):** garante que o comparativo futuro com outras engines avalie exatamente o que cada engine entrega pronta de fabrica, mantendo tambem zero novas dependencias externas.
- **Reclassificacao por nome proprio ou do no pai (`ChildOf`):** no glTF exportado pelo Blender, primitivas como `piso_estudio`, `podio_superior` e `parede_estudio_360` deixam o nome semantico no no pai enquanto o filho `Mesh3d` herda `Cylinder.xxx`/`Cube.xxx`. Consultar o nome proprio com fallback para o pai garantiu troca instantanea 100% fiel entre Modo Escuro e Modo Claro em 1 frame, sem recarregar o `.glb`.
- **Remocao de `VolumetricLight` da luz frontal (`SpotKey`) e `FogVolume::light_intensity = 0.0`:** evitou o veu esbranquicado na frente das 60 bolas mantendo nitidos os dois feixes volumetricos diagonais de show (`SpotShowEsq` e `SpotShowDir`) atras do globo.
- **Calibracao de passos GPU (`VolumetricFog.step_count = 24`, `SSR linear_steps = 20 / bisection = 3`, `SSAO Low`, `ContactShadows 8`, 2 mapas de sombra):** elevou o desempenho do preset `Show Maximo` de 42 FPS (v1) para 83 FPS estaveis (`12,1 ms`, `min 5s: 82`) em `--release` rodando junto a fisica 240 Hz das 60 bolas.

## O que nao foi feito, e por que

- Nao foram adicionados shaders WGSL customizados nem crates externas de UI (`egui`) para preservar o benchmark justo das capacidades nativas da engine e zero dependencias novas.
- Nao houve alteracao em `src/physics/` nem na logica de sorteio/catraca/audio.

## Testes de descoberta

- `src/sorteio/graficos_ui.rs > compatibilidade_msaa_e_recursos_deferred`: cobre a normalizacao automatica entre `MSAA 4x` e recursos Deferred (`SSR`, `SSAO`, `TAA`).
- `src/sorteio/graficos_ui.rs > alternar_tema_claro_escuro_e_presets`: cobre alternancia `Escuro <-> Claro` e aplicacao dos 3 presets (`ShowMaximo`, `Equilibrado`, `Base`).
- `src/sorteio/graficos_ui.rs > ciclo_aa_restaura_ssr_e_ssao_ao_voltar_para_taa`: cobre a preservacao e restauracao automatica de `SSR` e `SSAO` ao ciclar `Modo AA` (`TAA -> SMAA -> FXAA -> Off -> MSAA 4x -> TAA`), garantindo que voltar ao `TAA` reproduza fielmente o estado inicial.

## Aprendizados

- No Bevy 0.20, `RectLight` exige a feature `area_light_luts` em `Cargo.toml` para carregar as tabelas LTC; sem ela o Bevy emite aviso em runtime e a luz de area nao renderiza corretamente.
- `FogVolume::light_intensity` controla auto-emissao do volume de neblina (e nao intensidade dos holofotes). Para feixes volumetricos dramaticos em estudio escuro sem lavar o contraste, `light_intensity` deve ficar em `0.0` e `VolumetricLight` deve ser usado apenas nos holofotes cenograficos fora do eixo camera-objeto.
- Em Bevy 0.20 com `-D warnings`, `bevy::ui::Button` e `Interaction` estao obsoletos; usar `bevy::picking::hover::Hovered` + `MouseButton::Left`.
- **Armadilha critica de transicao Deferred <-> Forward em runtime no Bevy 0.20:** `PreparedMaterial` grava `OpaqueRendererMethod` a partir de `DefaultOpaqueRendererMethod` apenas quando o asset `StandardMaterial` e criado ou modificado. Trocar `DefaultOpaqueRendererMethod` para `Forward` e remover `DeferredPrepass` da camera sem tocar os `StandardMaterial` ja carregados gera `Option::unwrap()` panic em `bevy_pbr::prepass::queue_prepass_material_meshes` (crash ao desligar SSR, trocar para `Equilibrado`/`Base` ou ciclar `Modo AA` passando por `MSAA 4x`). Iterar `materiais.iter_mut()` ao alternar o metodo opaco dispara `AssetEvent::Modified` e re-extrai todos os materiais no mesmo frame, eliminando o crash em 100% das transicoes; alem disso, remover `(TemporalAntiAliasing, TemporalJitter, MipBias)` ao sair de TAA evita residuo de jitter subpixel.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Execute `cargo run --release -- --sorteio` e observe o estudio escuro de show com os LEDs neon no globo, reflexos SSR no piso espelhado e o painel `[G]` aberto a esquerda.
2. Clique em `ESCURO (SHOW)` no topo do painel (ou pressione `[T]`) para alternar instantaneamente para `CLARO (TV)` e volte para o modo escuro.
3. Teste os 3 presets (`Show Max`, `Equilib.`, `Base`) observando simultaneamente o impacto visual e o FPS ao vivo no canto superior direito (`[F9]`).
4. Role o painel `[G]` para baixo e ligue/desligue efeitos individuais (`Area (RectLight)`, `Feixes Volumetr.`, `Reflexos SSR`, `Oclusao SSAO`, `LEDs Neon Globo`, `Paleta Neon`, `Modo AA`, `Tonemapping`, `Foco (DOF Bokeh)`, `Motion Blur`, `Vinheta`, `Aberracao Crom.`).
5. Pressione `[G]` para ocultar/exibir o painel e `[X]` para assistir em modo TV limpo (com `CAM 2` e placar).

## Desfecho e Validacao Real

- **Validacao visual em `--release` (`--sem-audio`, 5 capturas inspecionadas):**
  - `Show Maximo (Escuro)`: **83 FPS** (`12,1 ms`, `1% low: 63`, `min 5s: 82`), piso espelhado com reflexos SSR em tempo real dos arcos e luzes de area LTC, 7 frisos neon no globo, feixes volumetricos diagonais limpos sem veu nas bolas, zero avisos do Bevy.
  - `Modo TV Limpo (Escuro + CAM 2)`: quadro frontal limpo com placar `SORTEIO · AO VIVO`, `CAM 2 · CLOSE-UP` nitida acompanhando a bola sorteada e reflexos SSR no piso escuro.
  - `Claro (TV)`: **81 FPS** (`12,3 ms`, `1% low: 78`, `min 5s: 81`), transicao imediata para estudio de TV claro mantendo todos os efeitos ativos.
  - `Equilibrado`: **121 FPS** (`8,2 ms`), `RectLight` + sombras + `ContactShadows` + `SSAO` + `SMAA` + `CAS` + `ACES Fitted` + `Bloom`.
  - `Base (Minimo)`: **119 FPS** (`8,4 ms`), todos os efeitos desligados e sem aviso de `Tonemapping::None`.
- **Validacao de transicoes em runtime na GPU (`--stress-graficos` com `CAM 2` ativa):** reproduzido o panic real (`bevy_pbr-0.20.0/src/prepass/mod.rs:1425:56`, `queue_prepass_material_meshes`) ao desligar SSR/trocar preset; apos forcar re-extracao dos `StandardMaterial` via `iter_mut()` na mudanca `Deferred <-> Forward` e limpar `TemporalJitter`/`MipBias`/`NormalPrepass`, todas as 14 transicoes ao vivo (`TAA -> SMAA -> FXAA -> Off -> MSAA 4x -> TAA` com restauracao automatica de `SSR`/`SSAO`, `SSR ON/OFF`, `Show Maximo`, `Equilibrado`, `Base`, `TAA` direto do `Base`, `SSAO`/`DOF`/`MotionBlur`/`ChromaticAberration`, `Claro <-> Escuro`) concluiram com zero crashes e zero avisos do Bevy.
- **Refino visual AA/Acrilico:** desligado `VolumetricFog.jitter` e elevado `SSAO` para `Medium` quando `TAA` esta inativo (eliminando granulado/pixelado das luzes azuis ao desligar AA), reposicionada `PointNeonGlobo` atras/abaixo do globo e calibrado `clearcoat`/`reflectance` de `camara` em Forward para eliminar reflexo ofuscante na frente das 60 bolas.
- **Integridade da fisica:** `git diff --stat src/physics/` vazio (zero linhas alteradas).
- **Gates formais:** verificados via `node mentor.mjs task gates TASK-RF-036` e `node mentor.mjs verificar`.

```json mentor:memoria
{
  "resultado": "Showcase grafico 100% nativo Bevy 0.20 entregue no modo --sorteio com painel interativo [G], alternancia Claro/Escuro [T], 7 frisos LED neon no globo e 83 FPS em Show Maximo (121 FPS em Equilibrado) sem tocar na fisica.",
  "aprendizados": [
    "RectLight no Bevy 0.20 exige a feature area_light_luts em Cargo.toml para carregar as LUTs LTC sem aviso de runtime.",
    "Malhas importadas de glTF do Blender mantem o nome semantico no no pai (ChildOf), exigindo fallback para o pai ao reestilizar materiais em runtime.",
    "FogVolume::light_intensity controla auto-emissao da neblina; manter em 0.0 e restringir VolumetricLight aos holofotes cenograficos elimina o veu sobre as bolas."
  ],
  "limites_conhecidos": [
    "MSAA 4x e mutuamente exclusivo com SSR, SSAO e TAA no pipeline Deferred do Bevy 0.20; o painel normaliza a combinacao automaticamente."
  ]
}
```
