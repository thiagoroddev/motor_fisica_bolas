# E2 · F3c · Candidato Three.js (TASK-SPIKE-008)

> Laboratório: `.mentor-saidas/spikes/e2-plataforma-web/codigo/`. A página fica em `web/three/`, o
> empacotamento em `three/` e as peças comuns em `web/comum/`. As medidas ficam em
> `.mentor-saidas/spikes/e2-plataforma-web/saida/medidas/`.

## Pergunta

O Three.js r187 (npm 0.187.0) desenha a cena de referência da F2 no navegador com a física do Worker da
F1 tocando em tempo real? E fica dentro dos critérios do E2?
- **Desktop:** download, recuo para WebGL2, 60 FPS e primeiro quadro.
- **Galaxy M35 (Revisão 3):** 30 FPS no plano aberto e primeiro quadro em até 10 s. Inclui o perfil
  mínimo sem estúdio, que o mantenedor fixou na F3b como padrão do celular, com meta de 60 FPS.

## Resposta

**O Three.js passa no desktop, abaixo do Babylon, e é o melhor candidato no M35 no perfil mínimo.** Com
o mínimo desenhando direto no canvas, ele fica no teto de 60 Hz sem o estúdio (59,3–59,8 FPS no plano
aberto) e em 54–60 FPS com a cena inteira. O Babylon fazia 54–58 e 42–48. Com a cena do contrato, o
celular cai a 1,4 FPS, contra ~9 do Babylon e 0,5 do Bevy.

| Critério | Resultado (13/12/2026) | Situação |
|---|---|---|
| Download ≤ 15 MB brotli | 10 recursos, 5,0 MiB sem compressão; em brotli: código principal 128,8 KiB, todo o código 493 KiB, assets 928 KiB, total ~1,4 MB (Babylon ~1,6 MB, Bevy 6,0/6,5 MB). Mínimo sem estúdio no M35: 8 recursos, 3,9 MiB sem compressão | passa |
| Funciona no recuo WebGL2 | sim: cena inteira, 3 câmeras, bolas por código, sombra, luzes de área e IBL, e também o completo | passa |
| 60 FPS no desktop (média do plano aberto) | Chrome WebGPU 116,4 → 94,5 → 75,6 nas 3 rodadas seguidas; Chrome WebGL2 87,8 → 70,0 → 69,5; Firefox 61,2 / 54,4 / 50,7. O Babylon ficava no teto de 120 Hz no Chrome e em 84–96 no Firefox | passa, mas abaixo do Babylon e caindo a cada rodada |
| Primeiro quadro ≤ 5 s | Chrome WebGPU 1,3–2,6 s; Chrome WebGL2 1,7–3,1 s; **Firefox 10,7 s (a frio), 5,9 e 8,4 s** | passa no Chrome; **falha no Firefox** (Babylon 5,0–5,8 s) |
| Sem CDN | nenhum recurso fora do servidor local em nenhuma medida | passa |
| M35: 30 FPS no plano aberto, primeiro quadro ≤ 10 s | depois da correção: **mínimo sem estúdio 59,3–59,8 FPS** (1% low 25–39; catraca e frontal 60), primeiro quadro 1,1–1,7 s; **mínimo com a cena inteira 54,4–59,7 FPS**, primeiro quadro 1,4–1,9 s. Cena do contrato: **1,4 FPS** (uma rodada, primeiro quadro 6,3 s). Antes da correção, o mínimo ficava em ~36 FPS | **passa no mínimo, acima do Babylon**; não passa com a cena do contrato |

**Física:** em todas as medidas o digest é `34fd7be2d5a90bd0`, sem espera. Mas o r sobe a cada rodada no
notebook (Chrome WebGPU: 0,47 → 0,53 → 0,69; Firefox até 0,79), enquanto no Babylon ficava em
0,41–0,45. É indício de que a página do Three ocupa mais o processador e esquenta o notebook. A queda
de FPS de uma rodada para a outra vai junto.

**1% low no desktop:** 16–41 FPS no plano aberto, contra 72–83 do Babylon no Chrome.

### Gargalo do mínimo no M35 (achado e correção)

O mínimo e o mínimo sem estúdio deram os mesmos ~36 FPS. Um custo que não depende da cena aponta para
um custo fixo por pixel. O código do Three confirma
(`Renderer.needsFrameBufferTarget`):
- com tonemapping ou espaço de cor de saída no renderizador, o `WebGPURenderer` desenha a cena num alvo
  intermediário de meia precisão (`outputBufferType` HalfFloat) com MSAA, na resolução nativa;
- depois, copia esse alvo para a tela num passe a mais.

O mínimo do Babylon não faz isso: o ACES vai no shader e o MSAA é o do canvas. Então o mínimo do Three
não seguia a regra do perfil.

**Correção (`tonemappingNosMateriais`):** no mínimo, o renderizador fica sem tonemapping e com saída
linear, e desenha direto no canvas. Cada material termina no
`renderOutput(output, ACESFilmic, sRGB)` pelo `outputNode`. Os materiais clássicos do `.glb` são
convertidos uma vez por `renderer.library.fromMaterial`.
- **Conferido no desktop:** `needsFrameBufferTarget = false` nos dois caminhos, e a imagem fica igual à
  do mínimo do Babylon.
- **Efeito colateral bom:** o véu cinza da câmara de acrílico sumiu. Ele vinha da mistura das
  transparências no alvo linear, antes da conversão para sRGB; agora elas se misturam em sRGB, como no
  Babylon.

**Depois da correção, no M35:**
- mínimo sem estúdio: de ~35 para 59,3–59,8 FPS;
- mínimo com a cena inteira: de ~36 para 54,4–59,7 FPS.

O custo era mesmo o alvo intermediário.

**Calor no celular.** Numa 2ª bateria do mínimo sem estúdio, às 13h11, o FPS se manteve em 59,3–59,6, mas
a física passou do limite: r de 0,97 a 1,02, com 3, 144 e 181 esperas. É o aparelho quente depois de
~30 min de medidas seguidas: o Worker da física não acompanha, mesmo com o desenho no teto. Na bateria
anterior, mais fria, r ficou em 0,72–0,83, sem espera.

### Veredito do mantenedor sobre os perfis (13/12/2026)

- **O normal não é enxuto.** Ele tem efeitos que deixam a imagem com aspecto de neblina ou atmosfera,
  quase como o completo. No desktop, esse véu ofusca a visão, e a cena fica mais nítida e bonita sem
  ele. A suspeita é o bloom do pós essencial: o do Three espalha por vários níveis de mip com raio 0,5,
  e as luzes de área passam do limiar 1,1. O normal não tem nitidez nem profundidade de campo.
- **O padrão deve ser sem os efeitos que embaçam a visão.**
- **No celular, o padrão é sempre o mínimo.** O normal sempre fica com FPS ruim, e o completo, pior.
- **Ajuste fino depois:** o mantenedor vai regular os efeitos quando houver controle fino, como no app
  nativo, para ligar e desligar cada efeito um a um. Por isso nada muda nos perfis desta fatia.

## Como o candidato foi montado

- **Um renderizador para os dois caminhos.** A página usa o `WebGPURenderer`, o caminho oficial do Three
  para WebGPU. O backend WebGL2 vem dentro dele: `forceWebGL` liga quando o `web/comum/caminho.js`
  escolhe o recuo, e o próprio Three cai no WebGL2 se o WebGPU falhar ao iniciar. São um pacote só e um
  sistema de material só (por nós, TSL), como no Babylon.
- **Empacotamento.** O `three/construir.mjs` usa o esbuild (ESM minificado, com divisão de código) e
  grava em `web/three/pacote/`. Os módulos do `?completo` (GTAO, nitidez, desfoque) ficam em partes
  separadas, que só baixam com ele.
- **Sem CDN.** O decodificador do meshoptimizer 1.2.0 (a mesma versão que comprimiu os modelos) e a
  tabela das luzes de área (`RectAreaLightTexturesLib`, `RectAreaLightNode.setLTC`) vão dentro do
  pacote. O Babylon precisou de uma pasta `vendor/` e de `Tools.CDNBaseUrl`; aqui não há nada a
  redirecionar.
- **Modelos.** A versão web compacta (`EXT_meshopt_compression` + `KHR_mesh_quantization`) é lida pelo
  `GLTFLoader` com `setMeshoptDecoder`. Os modelos não usam KTX2.
- **Unidades de luz.** As do Three são as do contrato: candela no spot e no ponto, nits na luz de área,
  lux na direcional, e meio-ângulo no cone, como o Bevy. A penumbra é `1 − interno/externo`. A luz de
  área emite no -Z local, o mesmo eixo da `rotacao_xyzw` do `cena.json` (conferido: a rotação leva -Z à
  `direcao` das três luzes de área). As intensidades saem pré-expostas, como no Babylon.
- **Duas correções de escala, medidas contra o Babylon e o código das engines:**
  - **ACES.** O ACES do Three multiplica a cor por 1/0,6 antes da curva; o ACES fitted do Bevy e o do
    Babylon, não. Por isso a exposição fica em 0,6, o que desfaz esse ganho. Sem isso, o mínimo saía
    claro demais.
  - **Luz ambiente.** O Three divide a luz ambiente (hemisférica) por π, pelo Lambert. A hemisférica
    PBR do Babylon não divide (`computeHemisphericDiffuseLighting` devolve a cor sem o 1/π), e a
    direcional divide nas duas. Por isso a hemisférica do Three leva ×π, e o mínimo usa os mesmos números
    do Babylon.

## Bolas por código

- **WebGPU:** o `bola.wgsl` da F2, sem mudança, entra como código incluído (`wgsl()`) de uma função
  `wgslFn` fina. A função recebe a textura e o amostrador como parâmetros, como o contrato pede, e
  converte a cor para linear. O resultado vai no `colorNode` do `MeshStandardNodeMaterial`, antes das
  luzes. A posição é a `positionLocal`.
- **WebGL2:** o porte GLSL da F3b, agora em `web/comum/bola_glsl.js` e igual para os dois candidatos JS,
  entra pelo `glslFn`.
  - **Armadilha:** o `glslFn` do Three não passa textura como parâmetro GLSL. Com um parâmetro
    `sampler2D`, ele gera `<nome>_sampler`, que não existe no GLSL.
  - **Solução:** o porte lê a textura pelo nome global `glifosSampler`. O nó da textura ganha esse nome
    (`setName`) e entra como um parâmetro `vec4` que a função não usa, só para o Three declarar o
    uniforme. Assim não foi preciso portar a bola para TSL.
- **Oráculo:** confere com a `oraculo_folha.png` nos dois caminhos: números, cores, disco e os discos
  laterais na borda.

## Perfis

Ficam três perfis, pela decisão do mantenedor no Portão 1 da F3c (13/12/2026):

| Perfil | Regra | No Three |
|---|---|---|
| Mínimo (`?minimo`, padrão do celular com `&sem_estudio`) | sempre o definido no Babylon | as regras vêm de `web/comum/minimo.js`, agora o mesmo arquivo nas duas engines: brilho 3, preenchimento 4, LEDs unlit × 0,5, cores fixas dos metais por grupo. O renderizador desenha direto no canvas, sem alvo intermediário: o ACES e o sRGB vão no `outputNode` de cada material e o MSAA vem do canvas |
| Normal (sem parâmetro) | o meio-termo, igual nas engines | a cena do contrato: luzes essenciais e de área, IBL do `.hdr`, sombra do key, bloom do pós essencial, ACES e MSAA 4× no passe da cena |
| Completo (`?completo`) | o máximo que a engine tem, mesmo que difira das outras | normal + luzes de show (2 spots com sombra, 3 pontuais), GTAO aplicado só à luz indireta, neblina volumétrica com os feixes dos spots de show, saturação 1,08, vinheta, nitidez e deband |

Sobre o completo:
- **GTAO:** vem de um pré-passe de normais e profundidade, aplicado pelo `builtinAOContext`. É a forma
  recomendada pelo Three e equivale ao SSAO do Bevy, que só escurece a luz ambiente.
- **Neblina:** é uma caixa do tamanho da do `cena.json → neblina`, com `VolumeNodeMaterial` (16 passos,
  ruído contra faixas).
  - A caixa é iluminada só pelos spots de show, por uma camada própria, e desenhada num passe a meia
    resolução, com desfoque gaussiano.
  - As luzes pontuais de show ficam fora, porque encheriam a caixa de névoa por igual.
  - O ganho (`GANHO_NEBLINA = 15`) foi calibrado a olho no plano aberto, porque o modelo do Three não é o
    `FogVolume` do Bevy: com 1 os feixes não aparecem, com 40 a sala fica branca.
- **Fica de fora, por tempo:** as sombras de contato (`SSSNode`), o SSR e o antisserrilhado temporal
  (TRAA). O SMAA também, porque o MSAA 4× já está no passe.

## O que a extração para `web/comum` mudou no Babylon

Nada no comportamento.
- `web/babylon/bola.js` importa o GLSL de `web/comum/bola_glsl.js`.
- `web/babylon/principal.js` importa as constantes e a regra de grupo de `web/comum/minimo.js`.
- Conferido depois de reempacotar:
  - oráculo nos dois caminhos;
  - no mínimo sem estúdio, o aro com a cor do `estrutura` (0,155 linear), o acrílico, a direcional (5,99
    lux) e a hemisférica (0,168) iguais aos do Three.

## Diferenças visuais conhecidas

- **Normal:** o Three deixa as paredes do estúdio mais azuladas que o Babylon. Girar o mapa do `.hdr`
  quase não muda isso: a diferença vem das luzes de área, que no LTC do Three iluminam mais as paredes
  que no do Babylon.
- **Mínimo:** antes da correção do alvo intermediário, a câmara de acrílico (opacidade 0,06) aparecia
  como um véu cinza-claro. Com o mínimo desenhando direto no canvas, ela fica como no Babylon.

## Medidas

Roteiro usado (servidor do laboratório na porta 8092; medidas em `saida/medidas/`, de 12h13 a 13h14 de 13/12/2026):

- **Desktop, janela à vista o tempo todo:**
  - Chrome WebGPU: `http://localhost:8092/three/index.html?auto&rodadas=3`
  - Chrome WebGL2: `http://localhost:8092/three/index.html?webgl2&auto&rodadas=3`
  - Firefox: `http://localhost:8092/three/index.html?auto&rodadas=3`
- **M35, no Wi-Fi da rede local (`http://192.168.1.101:8092/...`):**
  - `three/index.html?auto&rodadas=3` (a cena do contrato)
  - `three/index.html?minimo&sem_estudio&auto&rodadas=3` (o padrão do celular)
  - `three/index.html?minimo&auto&rodadas=3` (o mínimo com a cena inteira)
  - se a cena do contrato não passar de 30 FPS: `three/index.html?sem_estudio&escala=0.5&auto` (diagnóstico)
- **Beleza:** capturas de `?completo` nas três câmeras, contra `babylon/index.html?completo` e o
  `?show` do Bevy.

Uma rodada no Chrome desta sessão (13/12/2026, `2026-12-13T12-05-27-292Z--three-webgpu-chrome-linux.json`)
não vale. A janela ficou encoberta, e o Chrome desacelerou a página: 14,8 FPS e uma pausa de 480 s no
meio do roteiro. Ela fica de fora da tabela.
