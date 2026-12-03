# TASK-RF-041 — Padrao grafico SMAA sem SSR, correcao de Feixes Volumetricos, estrutura cinza fosca, catraca acrilica e digitos 3 e 8

## Plano de Engenharia (Portao 1 aprovado)

### Escopo e arquivos alterados
- `src/sorteio/graficos_ui.rs`
  - Atualiza `ConfigGrafica::default()` para o padrao aprovado pelo usuario: estúdio `Escuro`, `Câmeras TV: ON`, `RectLight: ON`, `Feixes Volumétr.: ON`, `Sombras: ON (Gaussian)`, `Sombras Contato: ON`, `LEDs Neon Globo: ON`, `IBL: ON (160)`, `Rugosidade Piso: 0.08`, **`Reflexos SSR: OFF`**, **`Oclusão SSAO: ON`**, **`Modo AA: SMAA`**, **`Nitidez CAS: ON`**, **`Tonemapping: ACES Fitted`**, `Bloom: ON (0.14)`, `Vinheta: ON`, `Deband Dither: ON`, `Exposição: +0.0`, `Saturação: 1.08`.
  - Audita todos os efeitos graficos do painel `[G]` e corrige `Feixes Volumétr.` (`FogVolume` + `SpotShowEsq`/`SpotShowDir` + `VolumetricFog`): substitui `light_tint: Color::BLACK` / `light_intensity: 0.0` (que multiplicavam o termo de luz volumetrica por zero no shader `volumetric_fog.wesl` do Bevy 0.20) por `light_tint: Color::WHITE` e `light_intensity: 10.5` com `density_factor: 0.030`, `absorption: 0.008`, `scattering: 0.42`, `scattering_asymmetry: 0.35`, caixa `FogVolume` posicionada no palco (`z ∈ [-3.95, +1.45]`) e `shadow_maps_enabled = config.volumetric_fog` nos dois holofotes diagonais (`SpotShowEsq` e `SpotShowDir`, cones `0.06..0.23 rad`).
  - Atualiza testes unitarios em `src/sorteio/graficos_ui.rs` (`padrao_aces_fitted_smaa_sem_ssr_e_cores_led_sincronizadas`, `compatibilidade_msaa_e_recursos_deferred`, `ciclo_aa_restaura_ssr_e_ssao_ao_voltar_para_taa`).
- `src/sorteio/mod.rs`
  - Corrige as primitivas SDF em `dist_digito(3)` e `dist_digito(8)` para que os arcos superior e inferior sejam estritamente tangentes na cintura (`v = -0.06` no `3`, `v = -0.08` com `r_t = 0.46` e `r_b = 0.54` no `8`), eliminando o caroço/sobreposicao espessa visivel nas bolas `03` e `18`.
  - Adiciona teste unitario `digitos_3_e_8_tem_cintura_unica_sem_sobreposicao` e flag de diagnostico `--sem-volumetric` para capturas A/B deterministicas.
- `ferramentas/blender/preparar_globo_th.py` e `assets/sorteio/globo_stresa_th.glb`
  - Altera material `estrutura` de metalico brilhante para ferro pintado cinza claro fosco (`Base Color: (0.50, 0.53, 0.56, 1.0)`, `Metallic: 0.04`, `Roughness: 0.64`, `Coat Weight: 0.0`), fiel a foto real da maquina Stresa fornecida pelo usuario.
  - Migra a peca central da catraca (`cadeira` dentro de `catraca_rotativa`) de `aluminio` para `acrilico_calha` com acabamento de bordas usinadas (`bordas_do_acrilico`, 490 faces) e reexporta `assets/sorteio/globo_stresa_th.glb`.

### Restricoes e invariantes
- Zero alteracoes em `src/physics/`.
- Zero dependencias novas em `Cargo.toml`.
- Nenhum arquivo `.blend` nao rastreado tocado ou versionado.

## Desfecho e Validacao Real

### Auditoria dos efeitos graficos e causa raiz dos Feixes Volumetricos
A auditoria de ponta a ponta dos controles do painel `[G]` confirmou que todos os demais efeitos (`RectLight`, `Sombras`, `Filtro`, `ContactShadows`, `LEDs Neon`, `IBL`, `Rugosidade Piso`, `SSR`, `SSAO`, `AA`, `CAS`, `Tonemapping`, `Bloom`, `DOF`, `MotionBlur`, `Vinheta`, `Aberracao Cromatica`, `Deband`, `Exposicao`, `Saturacao`, `Câmeras TV`) estavam ativos e reagindo no pipeline, **exceto `Feixes Volumétr.`**, que tinha dois problemas reais:
1. No shader `volumetric_fog.wesl` do Bevy 0.20 (linha 421), `light_factors_per_step` multiplica diretamente por `light_tint * light_intensity`. Como `FogVolume` estava configurado com `light_tint: Color::BLACK` e `light_intensity: 0.0`, **100% da luz dos holofotes volumetricos era multiplicada por zero** — o raymarch rodava na GPU (~5 ms de custo) apenas atenuando levemente o fundo sem desenhar nenhum cone de luz.
2. `SpotShowDir` tinha `shadow_maps_enabled = false`, desabilitando o recorte volumetrico de sombra no feixe dourado.

Apos corrigir `FogVolume` (`light_tint: Color::WHITE`, `light_intensity: 10.5`, `density_factor: 0.030`, `absorption: 0.008`, `scattering: 0.42`) e calibrar os dois cones cruzados (`SpotShowEsq` ciano e `SpotShowDir` dourado, `outer_angle: 0.23`), a comparacao A/B em release (`--captura` vs `--sem-volumetric --captura`) na RX 6600 confirmou:
- **`Feixes Volumétr. = ON`:** cones diagonais dourado e ciano claramente visiveis atravessando o palco atras do globo, sem veu leitoso sobre as bolas (`58 FPS` / `17.4 ms`, com `Câmeras TV = ON`).
- **`Feixes Volumétr. = OFF`:** ar completamente limpo e ganho imediato de desempenho (`84 FPS` / `11.8 ms`).

### Validacao visual dos materiais e digitos SDF
- **Blender (`preparar_globo_th.py`):** exportacao limpa de `assets/sorteio/globo_stresa_th.glb` com `65 objetos, 117675 faces`, folga minima agitador vs camara `+5.49 mm`, `estrutura` em ferro cinza claro fosco e `cadeira` da catraca em acrilico usinado translucido (`490` faces de borda fosca).
- **Digitos `3` e `8`:** inspecao visual em `rf041-digitos-3-e-8.png` e teste unitario `digitos_3_e_8_tem_cintura_unica_sem_sobreposicao` confirmam cintura unica e nitida tanto nas bolas 3D quanto nos sprites 2D, sem o borrao temporal anterior do TAA+SSR.

### Achados fora do escopo (lista fechada)
- Nenhum achado novo de seguranca, dado pessoal, requisito contradito ou gate vazio alem do bug latente de `FogVolume` ja corrigido nesta tarefa.

```json mentor:memoria
{
  "resultado": "Concluido com sucesso: padrao grafico SMAA sem SSR aplicado, Feixes Volumetricos corrigidos e validados em A/B (58 FPS ON vs 84 FPS OFF na RX 6600), estrutura cinza fosca + catraca acrilica exportados no Blender, digitos SDF 3 e 8 corrigidos e 4 gates verdes com src/physics/ intacto.",
  "aprendizados": [
    "No shader volumetric_fog.wesl do Bevy 0.20, FogVolume.light_tint e FogVolume.light_intensity multiplicam diretamente a in-scattering dos VolumetricLight (nao sao luz ambiente); deixar light_intensity = 0.0 ou light_tint = BLACK anula completamente todos os feixes volumetricos mantendo o custo de raymarch na GPU.",
    "Sob Exposure::BLENDER do Bevy (~0.001 de ganho linear), combinar density_factor baixo (0.030) + absorption minima (0.008) + light_intensity artistica alta (10.5) produz cones volumetricos nitidos sem criar nevoa leitosa na frente do globo nem estourar a luz direta no piso.",
    "SMAA + CAS sem TAA/SSR elimina o arrasto temporal (motion smear) sobre bolas numeradas girando em alta velocidade e recupera ~20 FPS em relacao a TAA+SSR."
  ],
  "armadilhas": [
    "No Bevy 0.20, nao confundir VolumetricFog.ambient_intensity (luz ambiente do volume) com FogVolume.light_intensity (ganho das luzes volumetricas).",
    "Evitar sobreposicao geometrica entre arcos superior e inferior em glifos SDF (3 e 8): o ponto de encontro precisa ser tangente ou cortado para nao gerar uma mancha espessa na cintura."
  ],
  "limites_conhecidos": [
    "VolumetricFog raymarched no Bevy 0.20 consome ~5-6 ms na RX 6600 (~84 FPS -> ~58 FPS com Cameras TV ativas), permanecendo opcional em 1 clique no painel [G]."
  ]
}
```
