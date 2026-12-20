# TASK-BG-022 · Babylon (E11): ligar o SSR em execução deixa a cena preta no WebGPU

## Plano aprovado (Portão 1, 20/12/26)

### Problema
No benchmark E11, o Babylon.js 9.39 em WebGPU fica com a cena 3D preta quando o SSR é ligado com o jogo já
rodando. A UI e o FPS continuam. Isso acontece ao abrir no padrão (Média, com SSAO) e apertar 3 (Alta), ou ao ligar
só "Reflexos SSR" no painel. Abrir já com `?preset=alta` funciona. O console mostra
`GPUValidationError: Color target has no corresponding fragment stage output but writeMask ... is not zero. While validating targets[3]`
no passe `sceneprePassRT`, pipeline `RenderPipeline_rgba16float_depth24plus-stencil8_samples1_textureState0`.
O defeito já existia na `main`; a TASK-BG-021 só o revelou durante a validação.

### Causa (isolada ao vivo no Chrome com WebGPU real, antes de qualquer mudança)
- O globo é montado com `ctx.globoContainer.instantiateModelsToScene(..., false, { doNotInstantiate: tv_mesa_tela })`
  (`benchmark/engines/babylon/src/principal.js`). As `InstancedMesh` desenham pelas malhas-fonte, e as 121 fontes
  ficam no `AssetContainer`, **fora de `scene.meshes`**.
- O SSR acrescenta a refletividade ao PrePass. Em Média o layout vai de `[4,6,5]` para `[4,6,5,3]`; em Alta, com TAA,
  vai para `[4,6,5,3,11]`. O `PrePassRenderer._update` chama `material.markAsDirty(PrePassDirtyFlag)`, mas
  `Material._markAllSubMeshesAsDirty` (`@babylonjs/core/Materials/material.pure.js:1590`) percorre só `scene.meshes`.
- As submalhas das fontes continuam com o efeito PBR `SCENE_MRT_COUNT 3` (3 saídas) num MRT de 4 ou 5 alvos. No
  WebGPU o pipeline é inválido, o passe `sceneprePassRT` inteiro cai e a cena fica preta. No WebGL2 não há erro,
  mas os alvos extras ficam indefinidos.
- Como foi medido: um gancho em `engine._cacheRenderPipeline.getRenderPipeline` contou o efeito `pbr` com 3 saídas
  sendo pedido com 5 `colorFormats`. Um gancho em `Mesh.render` mostrou que eram as malhas do globo (`estrutura`,
  `aluminio`...), todas fontes de instância fora da cena.
- Por que `scene.markAllMaterialsAsDirty(127)` não resolvia: ele chega ao mesmo `_markAllSubMeshesAsDirty`.
- Por que abrir em `?preset=alta` funciona: as fontes compilam pela primeira vez já com o layout final.
- Prova da correção antes de codar: `resetDrawCache()` nas fontes logo após a troca recuperou a cena, e a sequência
  Média→Mínima→Alta→Média→Alta seguiu sem erro.

### Problema canônico
Sem nome canônico. É invalidação de cache (defines de material) que não alcança objetos fora do registro da cena.

### Alternativas consideradas
| Prática | Pegaria o caso? | Custo |
|---|---|---|
| `resetDrawCache()` nas fontes do container ao fim de `montarPos` (escolhida) | Sim: força os defines a serem refeitos no próximo quadro, depois do `prePassRenderer.update()` | ~5 linhas; roda só ao trocar preset ou efeito |
| `scene.markAllMaterialsAsDirty(...)` | Não: percorre só `scene.meshes` | — |
| Pôr as fontes em `scene.meshes` (desabilitadas) | Talvez, mas muda o que é desenhado e o descarte das instâncias | Risco de regressão visual e de FPS |
| `doNotInstantiate: true` (clones em vez de instâncias) | Sim | Perde o instancing de 1..7 globos e derruba o FPS do benchmark |
| Corrigir o Babylon (patch no pacote) | Sim | Fora do escopo; o pacote vem do E2 |

### Mudanças
- `[MODIFY]` `benchmark/engines/babylon/src/efeitos.js`: nova função `recompilarFontesDoGlobo(ctx)`, chamada no fim de
  `montarPos`, que faz `m.resetDrawCache()` em cada `ctx.globoContainer.meshes`. O comentário aponta o Bug #11.
  É seguro entre quadros porque `scene.render` chama `prePassRenderer.update()` antes dos render targets e das
  malhas, e só então os materiais refazem os defines.
- `[MODIFY]` `docs-mentor/skills/babylon-9-webgpu-benchmark/SKILL.md` (fonte), com as cópias regeneradas por
  `node mentor.mjs gerar` em `.claude/skills/` e `.agents/skills/`:
  - Bug #11 no catálogo da §5 (sintoma, causa e correção);
  - linha na §6 "Otimização justa";
  - item no checklist: trocar de preset com o jogo rodando, porque abrir direto não pega o defeito;
  - descrição do frontmatter atualizada.

### Critérios de aceite
1. Em WebGPU real, trocar Mínima/Média/Alta em execução, nos dois sentidos, nunca deixa a cena preta, e o console
   fica sem `GPUValidationError`.
2. Em WebGPU, ligar e desligar SSR, TAA e Motion Blur em execução, e entrar e sair dos feixes volumétricos, mantém a
   cena visível sem erros.
3. Em `?webgl2`, as mesmas trocas (sem TAA, que é só WebGPU) sem erros, e as fontes do globo sempre com
   `SCENE_MRT_COUNT` igual ao layout do PrePass.
4. Abrir direto em `?preset=alta` continua funcionando.
5. O Bug #11 está no catálogo da skill `babylon-9-webgpu-benchmark`.

### Proporcionalidade
Pediram para acabar com a tela preta ao trocar de preset. Proponho ~5 linhas num arquivo mais o registro do bug na
skill, que é o tamanho do problema. Nenhuma dependência nova.

### Discordância
Nada a objetar. Ressalva: a correção depende de API pública (`resetDrawCache`), mas o motivo é comportamento
interno do Babylon 9.39 (`_markAllSubMeshesAsDirty` só em `scene.meshes`). Se a versão mudar, vale reconferir se
o bug continua e se a chamada ainda é necessária.

### Fora do escopo
- O que a TASK-BG-021 trata (tema, exposição, rugosidade).
- Godot, Unity, Unreal e Bevy.

## Desfecho e Validação Real

**Comportamento observado (20/12/26, Chrome com WebGPU real, pacote em `benchmark/servidor/web/babylon/`
recém-empacotado, `?sem-audio`).** Para medir, um gancho em `getRenderPipeline` contava todo pipeline pedido com
mais `colorFormats` do que o `SCENE_MRT_COUNT` do efeito (o defeito exato). No WebGL2, que não tem esse cache, a
medida foi a contagem de submalhas das fontes com `SCENE_MRT_COUNT` diferente do layout do PrePass.

| Caminho | Sequência | Resultado |
|---|---|---|
| WebGPU | Média → Alta → Mínima → Alta → Média → Mínima → Média → Alta (teclas 1/2/3) | cena visível em todas; 0 pipelines descasados; 0 erros |
| WebGPU | Em Alta: SSR off/on; Motion Blur on; SSR off/on com MB; MB off; AA msaa → fxaa → taa; TAA+MB on/off | 0 descasados; layouts `[4,6,5,11]` ↔ `[4,6,5,3,11]` ↔ `[4,6,5,3]` |
| WebGPU | Reprodução original: Média + ligar só "Reflexos SSR" | cena visível, layout `[4,6,5,3]`, 0 erros |
| WebGPU | Feixes volumétricos on (FrameGraph) → off (volta a SSR) | 0 erros, sem `No camera defined` |
| WebGPU | Abrir direto `?preset=alta` | ok, 0 erros |
| WebGL2 | Média → Alta → Mínima → Alta → Média → Mínima → Média | 0 fontes descasadas (114 submalhas conferidas) |
| WebGL2 | Média: SSR on; MB on; SSR off/on com MB; MB off; AA msaa/fxaa; feixes on/off; SSR off | 0 descasadas; 0 erros no console |

Sem a correção, no mesmo navegador, Média → Alta deixou a cena preta duas vezes, com 121 malhas-fonte em
`SCENE_MRT_COUNT 3` e o erro `targets[3]` no console.

**Armadilhas.**
- Malha fora de `scene.meshes` não recebe o "marcar materiais como sujos" do Babylon, nem o do PrePass nem o de
  `markAllMaterialsAsDirty`. Toda malha-fonte de `AssetContainer` usada por instâncias tem esse risco sempre que o
  PrePass muda de alvos.
- `subMesh.materialDefines` lê o draw wrapper do render pass **atual** (`engine.currentRenderPassId`). Entre quadros
  esse id não é confiável, e por isso a correção usa `resetDrawCache()` (todos os passes) e não `materialDefines.markAllAsDirty()`.
- Com os feixes volumétricos ligados (FrameGraph), as fontes ganham draw wrappers de outro render pass e os
  antigos continuam com o MRT anterior sem serem usados. A conferência acusa "descasados" nesse estado, mas é
  artefato da medida: o FrameGraph não desenha por esses wrappers, e ao desligar tudo volta a 0.
- Abrir direto em cada preset não pega o defeito: ele só aparece quando o PrePass **cresce** com o jogo rodando.
- Ambiente: o worktree precisa de `benchmark/node_modules` (atalho para o da pasta principal) para o `servir.mjs`
  subir, e o `preparar.mjs` precisa de `e2Codigo` apontando para a pasta principal (cópia temporária, fora do repositório).

**Gates.**
- `tipos`, `lint`, `testes`, `build`, `determinismo`: **NÃO EXECUTADO**, com motivo gravado por `task gate`. São
  todos comandos cargo e de determinismo do núcleo, e a mudança é só JS do Babylon e documentação de skill: rodar
  não exercitaria nada do que mudou.
- Testes de contrato do benchmark: `node --test benchmark/registro.test.mjs` → 12/12 verdes (rodado à mão, fora
  dos gates declarados).
- Validação manual: **aprovada** (`task validar`). A IA executou o roteiro acima, e o mantenedor confirmou na
  porta 8118 (pacote deste ramo, WebGPU, com música) que a troca para Alta com o jogo rodando no tema escuro não
  deixa mais a cena preta. Na 8117, servida da pasta principal com o pacote da `main`, o defeito continuava, como
  esperado.
- Revisão de task (`task revisar --registrar`): 0 achados.
- Fora do escopo, visto na validação: no tema claro o chão do Babylon (e da Godot) fica quase branco, porque a
  regra "claro muda só a luz, com as cores do escuro" da TASK-BG-020 foi aplicada só no Bevy. Proposto como
  trabalho à parte; não mexido aqui.

**Reportar sempre (§6).** Nada encontrado: sem segurança, dado pessoal, desempenho, requisito contradito ou gate
vazio. A correção roda só ao trocar preset ou efeito, nunca por quadro.
