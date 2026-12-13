# TASK-SPIKE-008 · F3c do E2: candidato Three.js desenhando a cena de referência com a física do Worker, com as medidas do contrato

<!-- mentor:plano:inicio -->

## Plano da F3c (apresentado no Portão 1, 13/12/2026)

**Pergunta:** o Three.js 0.187 desenha a cena de referência da F2 com a física da F1, dentro dos critérios
do E2?
- **No desktop:** até 15 MB em brotli, primeiro quadro em até 5 s, 60 FPS e recuo para WebGL2.
- **No M35 (Revisão 3):** 30 FPS no plano aberto e primeiro quadro em até 10 s.
- **No celular:** como ele se sai no perfil mínimo sem estúdio, que o mantenedor escolheu na F3b como
  padrão do celular, com meta de 60 FPS.

**Peças, em `.mentor-saidas/spikes/e2-plataforma-web/codigo/`:**
1. **`three/package.json`:** `three` 0.187.0 (MIT) e `esbuild` 0.28.2, em versão exata, só no
   laboratório.
2. **`three/construir.mjs`:** empacota a página com o esbuild, como o do Babylon. Leva junto o
   decodificador do meshoptimizer 1.2.0, a mesma versão que comprimiu os modelos, e mede o tamanho bruto,
   em gzip e em brotli.
3. **`web/three/index.html` e `principal.js`:** a página, no molde da do Babylon e com os mesmos
   parâmetros (`?webgl2`, `?auto&rodadas=3`, `?camera`, `?oraculo`, `?sem_estudio`, `?escala`,
   `?minimo` com `?brilho` e `?cores_metal`, e `?completo`), mais o rótulo da engine.
   - O desenho usa o `WebGPURenderer` do Three, o caminho oficial dele para WebGPU. O recuo para WebGL2
     vem dentro dele (`forceWebGL`), decidido pelo `web/comum/caminho.js`.
   - A cena é montada pelo `cena.json`. As luzes do Three já usam as unidades do contrato (candela no spot
     e no ponto, nits na luz de área), e o referencial é o do glTF.
   - A luz ambiente vem do `.hdr` (`HDRLoader` e PMREM). O pós tem ACES, bloom e MSAA 4×.
4. **`web/three/bola.js`:** o material da bola por nós.
   - No WebGPU, o `bola.wgsl` da F2 sem mudança, pelo `wgslFn`.
   - No WebGL2, o porte GLSL da F3b, pelo `glslFn`.
   - As duas versões são conferidas pelo oráculo.
5. **`web/comum/bola_glsl.js` e `web/comum/minimo.js`:** o porte GLSL da bola e o perfil mínimo (brilho,
   preenchimento, LEDs, cores dos metais e grupos de peças) saem do Babylon para a pasta comum, sem mudar o
   comportamento dele. Assim os dois candidatos JS medem exatamente a mesma coisa. O Babylon é
   reempacotado e conferido no oráculo e no mínimo.

**Sem CDN:** o Three não busca nada fora por padrão. A tabela da luz de área vem embutida
(`RectAreaLightTexturesLib`) e o decodificador do meshopt vai no pacote. A lista de recursos de cada
medida confere.

**`?completo` (beleza):** liga o que o app liga no padrão e o Three tem.
- **Entra:** SSAO (GTAO), SMAA, nitidez no lugar do CAS, vinheta, saturação e deband.
- **Entra se couber no limite de tempo:** as sombras de contato (`SSSNode`) e a neblina volumétrica com as
  luzes de show (`VolumeNodeMaterial`), que o Babylon não tem.
- O que não couber fica anotado como "não alcançado".

**Justiça:** o mesmo roteiro, o mesmo Worker, as mesmas medidas e os mesmos perfis das F3a e F3b.

**Medidas:**
- **Desktop:** 3 rodadas no Chrome (WebGPU e `?webgl2`) e no Firefox.
- **M35:** 3 rodadas da cena do contrato, 3 do `?minimo&sem_estudio` e o `?minimo` com a cena inteira.
- **Beleza:** capturas do `?completo` contra o `?completo` do Babylon e o `?show` do Bevy.

**Riscos principais:**
- **Recuo WebGL2:** o do `WebGPURenderer` é mais novo que o `WebGLRenderer` clássico e pode ser mais lento
  no celular. Se o mínimo ficar bem abaixo do Babylon no M35, isso vai para o relatório, e a variante
  `WebGLRenderer` vai para a F4 como pergunta, sem ser feita aqui.
- **Bola no WebGL2:** o `glslFn` pode não aceitar textura como parâmetro. Nesse caso a bola é portada para
  TSL e conferida pelo oráculo.
- **Medida do Bevy no celular:** o Bevy da F3a só foi medido no celular com a cena do contrato. A F4
  precisa levar isso em conta.

**Limite de tempo (épico):** o mesmo dos outros candidatos. O que não ficar pronto entra como "não
alcançado".

**Ramo:** `task/TASK-SPIKE-008`, a partir da `main`.

### Decisões do Portão 1 (13/12/2026)

Aprovado pelo mantenedor, com três regras para os perfis:
- **Mínimo:** é sempre o do celular definido no Babylon, igual em todas as engines (`web/comum/minimo.js`).
- **Normal:** a URL sem parâmetro é o meio-termo padronizado, a cena do contrato, igual em todas as engines.
- **Completo:** a versão mais bonita de cada engine usa o máximo de recursos que ela tem, mesmo que difira
  das outras. No Three, o `?completo` passa de "o padrão do app" para "o máximo do Three".

### Achados registrados durante a execução (13/12/2026)

- **Mínimo no M35 a ~36 FPS:** o alvo intermediário do `WebGPURenderer` (HalfFloat com MSAA na
  resolução nativa, mais um passe de cópia) era um custo fixo por pixel. Corrigido com o tonemapping no
  `outputNode` de cada material; falta medir de novo no celular.
- **Veredito do mantenedor:**
  - o normal tem véu de neblina quase igual ao completo; o padrão deve ficar sem os efeitos que embaçam;
  - no celular, o padrão é sempre o mínimo;
  - o ajuste fino fica para quando houver controle de efeito a efeito, como no nativo.

<!-- mentor:plano:fim -->

## A resposta

**O Three.js r187 passa no desktop, abaixo do Babylon. No M35 e no perfil mínimo, é o melhor dos três
candidatos.** O relatório completo está em
`docs-mentor/rascunhos/analises/relatorios/2026-12-13--e2-f3c-threejs-web.md`.

**Comum aos dois lados:**
- download de ~1,4 MB em brotli, sem nenhum pedido fora do servidor local;
- o recuo WebGL2 funciona com a cena inteira e com o completo;
- as bolas por código conferem com o oráculo nos dois caminhos;
- a física tem o digest `34fd7be2d5a90bd0` em todas as medidas.

**Desktop (média no plano aberto, 3 rodadas seguidas):**
- Chrome WebGPU: 116 → 94 → 76 FPS.
- Chrome WebGL2: 88 → 70 → 70 FPS.
- Firefox: 51–61 FPS, com primeiro quadro de 5,9 a 10,7 s: falha o limite de 5 s.
- O Babylon ficava em ~120 FPS no Chrome e em 84–96 no Firefox.
- O r da física sobe a cada rodada (0,47 → 0,79): a página pesa mais no processador e esquenta o
  notebook.

**M35, depois da correção do alvo intermediário:**
- Mínimo sem estúdio (padrão do celular): 59,3–59,8 FPS no plano aberto, primeiro quadro 1,1–1,7 s.
  O Babylon fazia 54–58.
- Mínimo com a cena inteira: 54,4–59,7 FPS. O Babylon fazia 42–48.
- Cena do contrato: 1,4 FPS. O Babylon fazia ~9.

## O que foi descartado

O código do candidato é de laboratório e fica fora do produto.

**O que sobrevive:**
- o relatório;
- os módulos comuns `web/comum/minimo.js` e `web/comum/bola_glsl.js`. O Babylon também os usa, e a
  F4 pode levá-los ao padrão de stack da vencedora;
- os achados:
  - o alvo intermediário do `WebGPURenderer`;
  - o 1/0,6 do ACES do Three;
  - a luz ambiente dividida por π;
  - o `glslFn` sem textura.

**O que ficou de fora do `?completo`, por tempo:** as sombras de contato, o SSR e o TRAA.

**A variante `WebGLRenderer` clássica:** previa-se levá-la à F4 se o mínimo ficasse abaixo do Babylon
no M35. Depois da correção, ela deixou de ser necessária.

## A tarefa que isto destrava

TASK-SPIKE-009 (F4 do E2: comparação e decisão da plataforma web), que dependia das F3a, F3b e F3c.

Primeiro passo da F4, decidido pelo mantenedor no fechamento: o `?minimo` no Bevy web, compilado só para
o WebGL2, para os três serem medidos no M35 em condição igual. A página do Bevy foi medida no celular
antes de existir o perfil mínimo.

**Depois da F4:**
- o painel de efeitos completo, igual ao do nativo e com FPS ao vivo, só na engine vencedora;
- o teste nativo (Godot, Unity e, por último, Unreal) num épico próprio.

## Desfecho e Validacao Real

**Comportamento observado.** O mantenedor mediu:
- no desktop: Chrome WebGPU, Chrome WebGL2 e Firefox, 3 rodadas cada;
- no M35: o mínimo e o mínimo sem estúdio, antes e depois da correção, e uma rodada da cena do
  contrato.

Ele também julgou os perfis:
- o normal tem um véu de neblina quase igual ao do completo; o padrão deve ficar sem os efeitos que
  embaçam;
- no celular, o padrão é sempre o mínimo;
- o ajuste fino dos efeitos fica para quando houver controle de efeito a efeito.

Por fim, pediu o acrílico visível no mínimo e o aprovou com opacidade 0,18 nas duas engines.

**Armadilhas:**

- **Alvo intermediário do `WebGPURenderer`.** Com tonemapping ou espaço de cor de saída no renderizador,
  ele desenha num alvo HalfFloat com MSAA, na resolução nativa, e copia para a tela num passe a mais.
  - No M35 isso segurava o mínimo em ~36 FPS, com ou sem o estúdio.
  - A correção é o `renderOutput` no `outputNode` de cada material, com o renderizador sem tonemapping e
    com saída linear. Com ela, o mínimo foi a 60 FPS.
- **Escalas próprias do Three:**
  - o ACES do Three multiplica a cor por 1/0,6, o que pede exposição 0,6 para igualar ao Bevy e ao
    Babylon;
  - o Three divide a luz ambiente (hemisférica) por π, e a do Babylon não, o que pede ×π.
- **`glslFn` sem textura.** Com um parâmetro `sampler2D`, o `glslFn` gera `<nome>_sampler`, que não existe
  no GLSL. A saída foi nomear o nó da textura (`setName('glifosSampler')`) e passá-lo como um `vec4` sem
  uso.
- **GTAO no r187.** Ele pede a normal como nó de textura (`.sample`). O jeito certo é um pré-passe com
  `normalView`, aplicado com o `builtinAOContext`.
- **Acrílico no mínimo:**
  - **mistura em sRGB:** desenhando direto no canvas, as transparências se misturam em sRGB, e o acrílico
    a 0,18 fica como vidro escuro no Three;
  - **brilho do Babylon:** o Babylon fica mais claro porque soma o especular sobre o alfa;
  - **acrílico sumido:** com 0,06, ele sumia na tela do celular.
- **Neblina volumétrica.** O modelo do Three não é o do `FogVolume` do Bevy:
  - **calibração:** o ganho é calibrado a olho;
  - **luzes:** só os spots de show iluminam a neblina, porque as pontuais enchem a caixa por igual.
- **Medidas:**
  - uma janela encoberta estrangula o `requestAnimationFrame`, e uma rodada desta sessão ficou
    inválida;
  - com o celular quente, depois de ~30 min de medidas, a física passa de r = 1 (até 181 esperas), mesmo
    com o desenho a 60 FPS.

**Gates:** os do projeto, registrados por `task gates`. O laboratório não tem gate próprio, e a validação
manual foi a do mantenedor.

```json mentor:memoria
{
  "resultado": "Three.js r187 (WebGPURenderer com recuo WebGL2) desenha a cena de referencia do E2 com a fisica do Worker: ~1,4 MB brotli, sem CDN, oraculo conferido nos dois caminhos. Desktop abaixo do Babylon (Chrome WebGPU 116->76 FPS em 3 rodadas, WebGL2 88->70, Firefox 51-61 com primeiro quadro 5,9-10,7 s). No M35 e o melhor candidato no perfil minimo: 59-60 FPS sem estudio e 54-60 com a cena inteira (Babylon 54-58 e 42-48); cena do contrato a 1,4 FPS.",
  "aprendizados": [
    "WebGPURenderer com toneMapping ou outputColorSpace desenha num alvo HalfFloat com MSAA e copia para a tela: no celular e um custo fixo por pixel; no perfil leve, renderOutput no outputNode de cada material e renderizador sem tonemapping e com saida linear.",
    "O ACES do Three multiplica a cor por 1/0,6: exposicao 0,6 iguala ao ACES fitted do Bevy e do Babylon.",
    "O Three divide a luz ambiente (hemisferica) por pi; a hemisferica PBR do Babylon nao: x pi para a mesma luz.",
    "glslFn do Three nao passa textura como parametro: nomear o no da textura (setName) e referenciar o nome global no GLSL.",
    "GTAO do r187 pede pre-passe com normalView e builtinAOContext (oclusao so na luz indireta).",
    "Transparencia desenhada direto no canvas se mistura em sRGB: camadas finas ficam mais escuras que na mistura linear.",
    "Luz de area do Three emite no -Z local, o mesmo eixo da rotacao do cena.json."
  ],
  "limites_conhecidos": [
    "Desktop abaixo do Babylon e caindo a cada rodada; o r da fisica sobe junto (0,47 -> 0,79), indicio de mais carga de CPU e calor; nao isolado.",
    "Primeiro quadro do Firefox acima de 5 s (5,9-10,7 s).",
    "Cena do contrato no M35 a 1,4 FPS: o normal nao serve no celular.",
    "Normal com veu de neblina (provavel bloom); o mantenedor ajusta depois com controle efeito a efeito.",
    "?completo sem sombras de contato, SSR e TRAA; ganho da neblina calibrado a olho.",
    "Com o M35 quente a fisica passa de r = 1 (esperas), mesmo com o desenho no teto."
  ]
}
```
