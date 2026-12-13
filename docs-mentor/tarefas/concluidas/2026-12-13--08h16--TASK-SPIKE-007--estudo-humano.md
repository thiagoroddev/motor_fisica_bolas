# TASK-SPIKE-007 · F3b do E2: candidato Babylon.js desenhando a cena de referência com a física do Worker, com as medidas do contrato

<!-- mentor:plano:inicio -->

## Plano da F3b (apresentado no Portão 1, 13/12/2026)

**Pergunta:** o Babylon.js 9.39 desenha a cena de referência da F2 com a física da F1, dentro dos critérios do E2?
- **No desktop:** até 15 MB em brotli, primeiro quadro em até 5 s, 60 FPS e recuo para WebGL2.
- **No M35 (Revisão 3):** 30 FPS no plano aberto e primeiro quadro em até 10 s.

**Peças, em `.mentor-saidas/spikes/e2-plataforma-web/codigo/`:**
1. **`babylon/package.json`:** `@babylonjs/core` e `@babylonjs/loaders` 9.39.0 e `esbuild` 0.28.2, em versão exata, só no laboratório.
2. **`babylon/construir.mjs`:** empacota a página com o esbuild, minificada e só com os módulos usados. Copia para `web/babylon/vendor/` o decodificador do meshopt e a tabela das luzes de área, e mede o tamanho bruto, em gzip e em brotli, como o do Bevy. É um pacote só para os dois caminhos, porque o Babylon escolhe WebGPU ou WebGL2 em tempo de execução.
3. **`web/babylon/index.html` e `principal.js`:** a página, no mesmo molde da do Bevy, com os mesmos parâmetros: `?auto&rodadas=3`, `?webgl2`, `?camera`, `?oraculo`, `?sem_estudio` e `?escala`. A cena é montada pelo `cena.json`:
   - os `.glb` da versão web compacta (meshopt + quantização);
   - o tema escuro;
   - as luzes essenciais e as de área (`RectAreaLight`);
   - a luz ambiente do `.hdr` (`HDRCubeTexture` com pré-filtragem, também no WebGL2);
   - a exposição, o ACES, o bloom e o MSAA 4×;
   - a cena destra (`useRightHandedSystem`), no referencial do glTF e do quadro v1.
4. **`web/babylon/bola.js`:** um plugin do material PBR do Babylon. No WebGPU, usa o `bola.wgsl` da F2 sem mudança; no WebGL2, um porte em GLSL do mesmo algoritmo. As duas versões são conferidas pelo oráculo.
5. **`web/comum/cena.js`:** a leitura do `cena.json`, neutra de engine:
   - o papel de cada nó pelo tema, com as regras e exceções;
   - a pose das peças animadas a partir do quadro v1.
   
   É o que a F3a fez em Rust, agora em JS, para a F3c usar igual.
6. **`web/comum/caminho.js`:** escolhe o WebGPU ou o WebGL2 com um limite de 500 ms no `requestAdapter()`. É o achado da revisão da F3a, que no M35 levou até 13,9 s.

**Sem CDN:** por padrão, o Babylon busca na CDN dele três peças:
- o decodificador do meshopt, que passa a ser servido pelo laboratório;
- a tabela das luzes de área (`areaLightsLTC.bin`), baixada uma vez de `assets.babylonjs.com` para o laboratório;
- o compilador de GLSL do WebGPU, que não é usado, porque a bola entrega WGSL nesse caminho.

A lista de recursos de cada medida confere que nenhum pedido saiu do servidor.

**Justiça:** o mesmo roteiro, o mesmo Worker e as mesmas medidas da F3a. As luzes de show não entram, porque o `cena.json` as marca como só do Bevy.

**Medidas:**
- **Desktop:** 3 rodadas no Chrome (WebGPU e `?webgl2`) e no Firefox.
- **M35:** 3 rodadas da cena inteira. Se ficar abaixo de 30 FPS, também `?sem_estudio&escala=0.5`.

**Limite de tempo (épico):** 1 sessão para a cena e as câmeras e meia sessão para as medidas. O que não ficar pronto entra como "não alcançado".

**Ramo:** `task/TASK-SPIKE-007`, a partir da `main`.

<!-- mentor:plano:fim -->

## A resposta

O Babylon.js 9.39 desenha a cena de referência da F2 com a física da F1 nos dois caminhos e passa nos
critérios do desktop. No M35 só cabe com um perfil próprio. O relatório completo está em
`docs-mentor/rascunhos/analises/relatorios/2026-12-13--e2-f3b-babylon-web.md`.

- **Download:** ~1,6 MB em brotli pelos dois caminhos (o Bevy baixa 6,0/6,5 MB). O Babylon carrega os
  shaders sob demanda, em ~166 pedidos pequenos.
- **Recuo WebGL2:** a cena inteira, com a luz ambiente do `.hdr`, que no Bevy caía.
- **FPS no desktop:** Chrome no teto do monitor de 120 Hz pelo WebGPU e pelo WebGL2; Firefox de 84 a
  96 FPS.
- **Primeiro quadro:** 1,1 a 2,4 s no Chrome e 5,0 a 5,8 s no Firefox (no limite do critério).
- **Sem CDN:** nenhum pedido saiu do servidor local. O decodificador do meshopt e a tabela LTC vêm do
  laboratório, e o compilador GLSL do WebGPU não é usado porque a bola entrega WGSL.
- **Bolas:** o `bola.wgsl` da F2 roda sem mudança no WebGPU, e o porte GLSL roda no WebGL2. Os dois
  conferem com a folha do oráculo.
- **M35:** com a cena do contrato (6 luzes, sombra, IBL, verniz e pós), ~9 FPS. Cortar pixels e o estúdio
  quase não mudou nada. No perfil `?minimo` (geometria, materiais e luz base) dá 48 a 51 FPS com a cena
  inteira e 56 a 59 sem o estúdio, na resolução nativa. O mantenedor escolheu o mínimo sem estúdio como
  padrão do celular, com meta de 60 FPS. Faltam as quedas (1% low de 24 a 29 FPS), e o calor do aparelho
  tira de 3 a 4 FPS.
- **Beleza:** o `?completo` liga o SSAO, a nitidez, a vinheta, a saturação e o deband. O Babylon não tem
  sombras de contato nem neblina volumétrica para spot, então as luzes de show ficam apagadas.

## O que foi descartado

O spike é descartável e nada do Babylon entra no app. Ficam:

- **as peças comuns** `web/comum/cena.js` e `caminho.js`, que a F3c usa;
- **a correção da F2** em `cena/preparar.mjs`, que preserva a pose dos nós animados na versão web
  compacta e vale para qualquer engine;
- **o ajuste de `web/comum/medidas.js`**, que grava a URL inteira de um pedido a outro host;
- **os perfis do celular**, como referência para a F3c medir igual. São o `?minimo`, com as cores dos
  metais definidas com o mantenedor, e o `?sem_estudio`.

Os pacotes gerados (`web/babylon/pacote/`, `web/babylon/vendor/`) e as medidas em `saida/` ficam fora do
git.

## A tarefa que isto destrava

TASK-SPIKE-008 (F3c, candidato Three.js), com os mesmos perfis do celular. Em seguida, TASK-SPIKE-009 (F4,
comparação e veredito).

## Desfecho e Validacao Real

**Comportamento observado:** o mantenedor mediu no Chrome (WebGPU e WebGL2) e no Firefox do desktop, e no
Galaxy M35. Comparou a beleza do `?completo` com o `?show` do Bevy, com o rótulo da engine em cada
captura. Para o celular, pediu e aprovou o perfil mínimo e as cores dos metais.

**Armadilhas:**

- **4 luzes por material:** o `PBRMaterial` aceita 4 luzes por padrão e a cena tem 6. A 1ª bateria de
  medidas saiu mais barata e mais escura e foi refeita.
- **Pose dos nós animados:** o `meshopt()` do glTF-Transform assa a dequantização nos nós com malha e
  sem filhos, e isso trocava a pose dos nós animados. A F2 foi corrigida e a versão compacta, regerada.
- **Pacote do esbuild:** ele respeita o `sideEffects` do Babylon e tira os módulos que só se registram
  ao ser importados. Foi preciso:
  - desligar a tela de carregamento;
  - definir o material padrão como PBR;
  - importar à parte a extensão de render target múltiplo do WebGPU, que o SSAO usa.
- **SSAO:** em 8 bits ele lavava a imagem HDR, e foi preciso usar meio-float. Ele também desenha a
  cena num pré-passe sem MSAA, o que pede `textureSamples = 4`.
- **Metais no mínimo:** sem o IBL, um metal fica preto; com a própria cor base como difusa, fica branco.
  Foi preciso uma cor fixa por grupo.
- **Pintura do tema:** ela roda de novo em cada malha que divide o material. Desligar efeitos só na
  primeira malha religou o verniz do acrílico e derrubou o celular de 57 para 48 FPS.
- **FPS no desktop:** uma aba ou janela fora de foco estrangula o `requestAnimationFrame`, e isso
  apareceu como câmeras a 3 ou 4 FPS no meio de rodadas a 120.
- **Android por HTTP:** o Chrome do Android por HTTP na rede local não expõe `navigator.gpu`, então o
  M35 roda sempre no WebGL2.

**Gates:** os do projeto, registrados por `task gates`. O laboratório não tem gate próprio, e a validação
manual foi a do mantenedor.

```json mentor:memoria
{
  "resultado": "Babylon.js 9.39 desenha a cena de referencia do E2 com a fisica do Worker nos dois caminhos: ~1,6 MB brotli, Chrome no teto de 120 Hz, Firefox 84-96 FPS, primeiro quadro 1,1-2,4 s no Chrome e 5,0-5,8 s no Firefox, sem CDN. No M35 a cena do contrato fica em ~9 FPS; o perfil ?minimo (geometria, materiais e luz base) da 48-51 FPS e, sem estudio, 56-59, escolhido pelo mantenedor como padrao do celular com meta de 60 FPS.",
  "aprendizados": [
    "PBRMaterial do Babylon aceita 4 luzes por padrao: subir maxSimultaneousLights para o total de luzes da cena.",
    "Com esbuild, modulos do Babylon que so se registram por efeito colateral somem: desligar a tela de carregamento, definir o material padrao e importar a extensao WebGPU de render target multiplo para o SSAO.",
    "SSAO2 precisa de meio-float sobre HDR e de textureSamples = 4, senao lava a imagem e perde o MSAA.",
    "meshopt() do glTF-Transform assa a dequantizacao em nos com malha e sem filhos: descer a malha dos nos animados para um filho antes de comprimir.",
    "No celular o custo e de luzes, sombra, IBL, verniz e pos, nao de pixels nem de objetos: cortar resolucao e estudio quase nao muda, tirar as luzes leva de 9 para 57 FPS.",
    "Sem IBL o metal fica preto e com a propria cor base fica branco: no perfil minimo os metais precisam de cor fixa por grupo.",
    "Material dividido entre malhas recebe o tema de novo a cada malha: qualquer simplificacao precisa ser reaplicada em cada chamada.",
    "Chrome do Android por HTTP na rede local nao expoe navigator.gpu: o M35 roda no WebGL2."
  ],
  "limites_conhecidos": [
    "Babylon 9.39 nao tem neblina volumetrica para spot nem sombras de contato: o ?completo fica sem luzes de show e sem contato.",
    "Primeiro quadro do Firefox no limite de 5 s (5,0-5,8 s); causa nao isolada (busca do cena.json, bola.json e bola.wgsl).",
    "No M35, 1% low de 24-29 FPS no minimo sem estudio; o calor tira 3-4 FPS. Otimizar as quedas fica para depois da F4.",
    "WebGPU no M35 nao foi medido: so ha navigator.gpu em contexto seguro (HTTPS ou localhost)."
  ]
}
```
