# TASK-SPIKE-018 · E11 · Babylon.js na web, alinhado ao contrato v4, paridade com o Bevy e esquema v1

## A resposta
O Babylon.js 9.39 na web (WebGPU e WebGL2) roda o sorteio completo de 1 a 7 globos com física determinística `fisica_web.wasm` em Web Workers, paridade visual/UI com o Bevy e registro no esquema v1 (`benchmark/esquema/registro.schema.json`). Com instancing de hardware nos `1..7` globos (`InstancedMesh`, clonando apenas `tv_mesa_tela`), `ThinInstance` em 1 único draw call para todas as `60..420` bolas (atributo por instância `dadosBola` no shader SDF `bola.wgsl`/`bola_glsl.js`) e modelos enxutos de `assets/sorteio/` em `meshopt`, a engine atingiu na RX 6600 (`1853×927` / `1853×905`):
- **7 globos `Alta`:** `74,9 FPS` em WebGPU (Chrome 158, 426 draw calls, 2,96M triângulos) e `77,6 FPS` em WebGL2 (Firefox 154, 425 draw calls), ante `27,4 FPS` e `2.009` draw calls antes da otimização.
- **7 globos `Média` / `Mínima` (WebGPU):** `114,5 FPS` / `118,0 FPS` (teto de 120 Hz).
- **1 globo `Alta` (WebGL2):** `116,8 FPS` (408 draw calls, 535k triângulos).
- **Determinismo:** `100%` dos digests idênticos à referência (`7/7` e `1/1`, G1 `[20, 07, 23, 04, 14, 02]`), `r = 0,47–0,64`.

## O que foi descartado
- O escopo de Babylon Native Android foi separado para `TASK-SPIKE-024` (na reserva), mantendo esta tarefa focada na plataforma web.
- A abordagem inicial sem instancing (`doNotInstantiate: true` nos globos, 420 meshes clonados de bola e 101 `PBRMaterial`s), os GLBs antigos pesados do laboratório E2 (~217k triângulos/globo) e os 10 JSONs diagnósticos pré-otimização foram descartados.
- Sobrevivem: o app completo em `benchmark/engines/babylon/` (`preparar.mjs`, `src/{principal.js,efeitos.js,painel.js,medida.js,reprodutor.js,bola_instanciada.js,fisica.worker.js,index.html}`), a entrada em `benchmark/servidor/web/engines.json`, a calibração e bandeiras de suporte em `benchmark/contrato/painel.json`, as 5 rodadas validadas em `benchmark/resultados/babylon/web/` e o guia/habilidade atualizados (`benchmark/PARIDADE_ENGINES.md` e `docs-mentor/skills/paridade-benchmark-engines/SKILL.md`).

## A tarefa que isto destrava
- `TASK-SPIKE-019` (Three.js na web) e `TASK-SPIKE-024` (Babylon Native no Android), já munidas da habilidade `paridade-benchmark-engines` atualizada com os aprendizados de instancing, `ThinInstance`, `CAM 2` RTT, sombras e calibração PBR/ACES.

## Desfecho e Validacao Real
- **Calibração fotométrica (`comparar.mjs` vs Bevy, `1480×920`, `sem-hud`):** `escuro` `-4,83% (igual)` e `claro` `-4,08% (igual)` dentro de `±5%`.
- **Armadilhas resolvidas e documentadas na habilidade `paridade-benchmark-engines`:**
  1. `RenderTargetTexture.REFRESHOUTPUT_NEVER` não existe no Babylon 9.39 — `cam2Rtt` precisou ser removido de `cena.customRenderTargets` quando `!precisaRtt`, mantendo `320×200` a `1/2` quadros com `Layer` (`applyPostProcess = false`).
  2. `engine._drawCalls` é cumulativo sem `fetchNewFrame()` por quadro.
  3. `SSRRenderingPipeline` sem `environmentTexture` (HDRI) e `selfCollisionNumSkip` escurecia metais (`aco` `metallic=0.98`).
  4. `RectAreaLight` com `intensity × specular > 1` produzia canais especulares negativos em `computeAreaSpecularLighting`.
  5. `emissiveIntensity` alto estourava todas as 7 cores de LED para branco sob `ACESFitted`.
  6. `doNotInstantiate: true`, 420 bolas sem `ThinInstance`, GLB antigo do E2 (~217k tris), `ShadowGenerator` em luzes apagadas (`show_esq`/`show_dir`) e escritas DOM redundantes derrubavam 7 globos em `Alta` para ~27–30 FPS.
- **Validações após a última edição:** `node --test benchmark/registro.test.mjs` (`9/9`), `node --test benchmark/calibracao/comparar.test.mjs` (`3/3`), `node mentor.mjs task gates TASK-SPIKE-018` (`5/5` aprovados) e 5 medições reais validadas em `benchmark/resultados/babylon/web/` (Chrome 158 WebGPU e Firefox 154 WebGL2).
