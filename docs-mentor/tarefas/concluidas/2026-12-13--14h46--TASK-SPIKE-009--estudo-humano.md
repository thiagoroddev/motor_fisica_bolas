# TASK-SPIKE-009 · F4 do E2: comparação dos três candidatos, veredito de beleza do mantenedor, ADR-010 da plataforma web e padrão de stack da vencedora

<!-- mentor:plano:inicio -->

## Plano da F4 (apresentado no Portão 1, 13/12/2026)

**Pergunta:** qual plataforma web o E6 e o E7 usam? Os três candidatos são comparados nos mesmos perfis, e
a decisão fica registrada na ADR-010.

**Onde estamos:**
- **Bevy web:** perdeu no celular (0,4–0,9 FPS), mas foi medido lá antes de existir o perfil mínimo.
- **Three:** passa o Babylon no celular no mínimo (59–60 contra 54–58 FPS sem estúdio).
- **Babylon:** passa o Three no desktop (teto de 120 Hz contra 76–116 FPS).

### Etapa 1 · `?minimo` no Bevy, só WebGL2

Pasta: `.mentor-saidas/spikes/e2-plataforma-web/codigo/`.

1. **`bevy/src/minimo.rs` (novo):** as regras de `web/comum/minimo.js` portadas para Rust:
   - os LEDs e o neon ficam sem iluminação, na cor base vezes 0,5;
   - os metais ganham a cor fixa do grupo (parafuso, aro, ferro fosco, alumínio) ou ficam com a cor
     própria limitada (grupo "outro");
   - o acrílico vai a pelo menos 0,18;
   - verniz, metálico e emissivo ficam em 0.
   
   **Os números não se repetem no Rust:** a página importa o `minimo.js` e os manda ao Bevy junto com as
   opções. Assim, um ajuste no `minimo.js` vale nas três engines.
2. **`bevy/src/lib.rs`:** as opções `minimo`, `brilho` e os números do mínimo. Com `?minimo`:
   - nenhuma luz do `cena.json`, só uma direcional na direção do key, sem sombra;
   - ambiente 14 × brilho × preenchimento;
   - sem IBL e sem a média do `.hdr`;
   - câmera sem passe HDR e sem bloom: o ACES vai no shader e o MSAA 4× continua.
   
   O tema passa pelas regras do `minimo.rs` depois de aplicado.
3. **`web/bevy/principal.js` e `index.html`:** o `?minimo` (com `?brilho` e `?cores_metal`), a variante e o
   rótulo. O `?minimo` força o WebGL2, porque só esse pacote é recompilado.
4. **Compilação:** `node bevy/construir.mjs webgl2`, itero no `--rapido` e compilo o release uma vez para as
   medidas. O pacote WebGPU da F3a fica como está.

**Conferência no desktop:**
- captura do Bevy `?minimo` ao lado do Babylon e do Three `?minimo`, na mesma câmera;
- `?oraculo&webgl2` contra a folha da bola.

**Medidas no M35, pelo mantenedor:**
- `bevy/index.html?minimo&sem_estudio&auto&rodadas=3`
- `bevy/index.html?minimo&auto&rodadas=3`

### Etapa 2 · Comparação

**Relatório da F4** (`docs-mentor/rascunhos/analises/relatorios/<data>--e2-f4-comparacao-e-decisao.md`):
- **Tabela única** dos três candidatos nos mesmos perfis:
  - desktop: o normal, no Chrome WebGPU, no Chrome WebGL2 e no Firefox;
  - M35: o mínimo, o mínimo sem estúdio e a cena do contrato.
  
  Cada linha tem download, primeiro quadro, FPS médio, 1% low e o r da física.
- **Limites declarados:**
  - o WebGPU no celular não foi medido;
  - o calor do celular;
  - o primeiro quadro do Firefox;
  - o Bevy carrega os glb sem compressão;
  - um único desktop e um único celular.
- **Ergonomia:** o que cada engine custou para montar, e as armadilhas de cada relatório.
- **Nativo:**
  - o Babylon tem o Babylon Native; o Three não tem nada nativo;
  - empacotar a página num app (WebView) serve aos dois;
  - o teste nativo (Godot, Unity, Unreal) é outro épico.
- **Capturas lado a lado,** com o rótulo da engine:
  - a beleza máxima: o `?completo` do Babylon e do Three e o `?show` do Bevy;
  - o mínimo do celular.

**Veredito de beleza do mantenedor:** registrado no relatório. A regra da Revisão 3 entra antes do gosto:
quem passa no celular ganha peso decisivo.

### Etapa 3 · Decisão (só depois do veredito)

1. **ADR-010** (`docs-mentor/decisoes/<data>--ADR-010--plataforma-web.md`):
   - **conteúdo:** a plataforma web do E6 e do E7, as alternativas e por que não, e as consequências:
     - mínimo por padrão no celular;
     - o caminho WebGL2 no Android;
     - os três perfis;
     - o Worker de física e os contratos da F2 mantidos;
     - o Bevy web descartado;
   - **aprovação:** pelo mantenedor antes de entrar.
2. **Padrão de stack da vencedora** (`docs-mentor/padroes-de-stack/<vencedora>.md`), pelo
   `processos/padroes-de-stack.md`, com as armadilhas medidas no E2:
   - **no Three:** o alvo intermediário, o 1/0,6 do ACES, a ambiente sobre π e o `glslFn`;
   - **no Babylon:** as 4 luzes por material, o esbuild, o SSAO e o material dividido.
3. **Roteiro:** `2026-12-05--roteiro-do-produto-sorteio-web.md` com a vencedora no E6 e no E7, e o
   fechamento no plano do E2.
4. **Tarefas geradas, só registradas:**
   - o painel de efeitos com FPS ao vivo, só na vencedora (reserva);
   - o rascunho do épico de teste nativo (Godot primeiro, depois Unity e, por último, Unreal).

### Medida opcional (decidir agora)

**WebGPU no M35 para o Three e o Babylon, sem compilar nada:**
- **Como:** no Chrome do Android, a opção `chrome://flags/#unsafely-treat-insecure-origin-as-secure` com
  `http://192.168.1.101:8092` libera o WebGPU pela rede local.
- **O que resolve:** tira o maior limite da comparação Three × Babylon.
- **Custo:** só tempo de medida: 3 rodadas do mínimo sem estúdio em cada um.
- **O Bevy fica de fora:** o pacote WebGPU dele não tem o mínimo.

### Ponderação

**"O Babylon tem nativo":** essa vantagem só pesa se o app do celular for reaproveitar o código web. Se o
nativo for para Godot ou Unity, ela vale pouco. Para um app que só precisa do mínimo, empacotar a página
serve aos dois candidatos e já dá o FPS medido no navegador.

### Riscos

- **Compilação do Bevy demorada** (LTO fat): itero no `--rapido`.
- **Nome do material do glb no Bevy:** os grupos do mínimo dependem dele. Se não houver, uso o nome do nó e
  anoto.
- **Brilho do mínimo do Bevy diferente** do Babylon e do Three: comparo nas capturas. Uma diferença pequena
  fica anotada, sem ajuste só para o Bevy.
- **Beleza é subjetiva:** capturas rotuladas, nas mesmas câmeras.

**Dependências novas:** nenhuma. O tamanho é M, e a etapa de código é pequena; o grosso são os documentos,
que dependem do veredito.

### Decisões do Portão 1 (13/12/2026)

- **Mantenedor:** "webgpu só pro bevy". Confirmado: o `?minimo` do Bevy vale nos dois pacotes, e o Bevy é
  medido no M35 também pelo WebGPU, com a flag que trata a origem da rede local como segura. O Three e o
  Babylon ficam com o WebGL2 já medido.
- **Efeito na etapa 1:**
  - o `?minimo` não força mais o WebGL2;
  - a compilação release é dos dois pacotes;
  - no M35 entram mais 3 rodadas do `?minimo&sem_estudio` pelo WebGPU.
- **Justiça:** a comparação fica desigual a favor do Bevy. Isso só reforça o resultado se ele perder.

### Achados durante a execução (13/12/2026)

- **Bevy `?minimo` conferido no desktop (WebGL2):** no plano aberto e no close da catraca, ele fica
  praticamente igual ao mínimo do Babylon e do Three.
  - Os nomes das peças do glb chegam no Bevy como `<malha>.<material>` na primitiva. O nome do nó, que é o
    que o Three e o Babylon usam, está no pai. Por isso o `minimo.rs` testa o pai primeiro.
- **Colunas de LED com cor diferente entre as engines:**
  - **O que se vê:** `coluna_led_0`, `_1`, `_6` e `_7` saem laranja no Babylon e no Three e azuis no Bevy.
  - **A causa está nos dados:** essas colunas usam o material `led_quente_tv` do glb, o mesmo dos arcos
    laranja, mas a regra do tema (`coluna_led_` → `led_primario`) as pinta de azul.
  - **Como cada engine resolve:** o mínimo faz uma cópia sem iluminação por material, com a cor da
    primeira peça que encontra. A ordem de carga muda de engine para engine.
  - **Efeito:** nenhum no FPS. A correção é do contrato: exceções no tema do `cena.json`, ou um material
    por papel no glb. Fica para o relatório da F4, sem ajuste aqui.
- **Painel de efeitos (`?painel`, 13/12/2026), conferido no Chrome desktop pelo WebGPU:** cada chave
  troca sem recarregar e sem erro no console, nas duas engines.
  - **Tamanho de cada lado:**
    - **Babylon:** ~200 linhas. A maioria dos efeitos é uma propriedade do pipeline padrão; o SSAO, o
      SSR, o TAA e o desfoque de movimento são objetos à parte.
    - **Three:** ~220 linhas. Cada efeito é um nó remontado na cadeia.
    - **Comparação:** o esforço ficou parecido, ao contrário da minha estimativa anterior, que punha o
      Three como mais trabalhoso.
  - **Armadilhas do Babylon:**
    - **Limite de luzes no WebGPU:** ele aceita no máximo 8 luzes por material, um bloco de uniformes
      por luz até o limite de 12 do aparelho, mesmo pedindo os limites máximos. Com as luzes de show
      são 11, então as pontuais de banho e a do neon ficam de fora no WebGPU.
    - **Tela preta com SSAO, SSR e TAA juntos:** os alvos do pré-passe passam dos 32 bytes por amostra
      do padrão. O conserto é pedir os limites máximos do adaptador (`setMaximumLimits`), só com o
      painel.
  - **Armadilhas do Three:**
    - **Aberração cromática:** quebra com o centro nulo, que é o padrão documentado. Passamos
      `vec2(0.5, 0.5)`.
    - **SSR:** pede a normal de vista crua num alvo de meia precisão, não a normal empacotada em cor.
  - **O que cada engine não tem pronto:**
    - **Babylon:** sombras de contato, neblina volumétrica e SMAA (o antisserrilhado do app nativo).
    - **Three:** sombras de contato.
  - **SSR do Babylon com o metal espelhado demais** (veredito do mantenedor, 13/12/2026):
    - **Causa, na configuração:** a imagem chega ao SSR em HDR linear, mas os padrões dele supõem
      entrada e saída em gama. Além disso, ficaram sem o borrão pela rugosidade e sem Fresnel.
    - **Correção:** `inputTextureColorIsInGammaSpace` e `generateOutputInGammaSpace` desligados,
      `blurDispersionStrength` em 0,03, `useFresnel` e `attenuateFacingCamera` ligados. Com isso a
      reflexão fica sutil.
    - **O brilho que sobra no cubo central:** vem do reflexo do ambiente (IBL) com a rugosidade do
      contrato, e aparece também com o SSR desligado.
  - **Defeito do Babylon 9.39 no WebGPU:** com `attenuateBackfaceReflection` ligado, o shader WGSL do SSR
    não compila ("unresolved value 'hitPixel'") e a tela fica preta. A opção ficou desligada.
  - **Cache:** o servidor do laboratório deixa o navegador guardar o pacote. Depois de recompilar, a
    página precisa de recarga forçada (Ctrl+Shift+R).

### Mudança de plano aprovada (13/12/2026, antes do veredito)

**Primeiro veredito do mantenedor:**
- o mais bonito é o Babylon, porque está sem a neblina que ofusca e embaça;
- mas o Babylon tem mais serrilhado. Ele perguntou se aquilo era mesmo o máximo do Babylon.

**Diagnóstico:**
- **Babylon:** não era o máximo. O `?completo` dele tinha o MSAA 4× com a nitidez por cima, que realça o
  serrilhado, e ficava sem o TAA, o FXAA e o SSR, que o Babylon tem.
- **Three:** foi julgado com a neblina volumétrica e o bloom, que o mantenedor não gosta.
- **Conclusão:** a comparação de beleza ficou confundida dos dois lados.

**Decisão:** o painel de efeitos com FPS ao vivo, que estava previsto só para a vencedora depois da F4,
entra agora no Babylon e no Three, pelo parâmetro `?painel`. As chaves espelham o app nativo. A parte da
vencedora vira o painel do produto.

**Observação do mantenedor:** "a dificuldade do Three já dá pontos pro Babylon". Isso entra na ergonomia
do relatório e pesa na decisão.

<!-- mentor:plano:fim -->

## A resposta

**A plataforma web do produto (E6) e do estúdio (E7) é o Babylon.js** (ADR-010, aceita em 13/12/2026).
- **Bevy web:** não passa no celular nem no perfil mínimo. Fez 8,6–8,7 FPS pelo WebGL2 e 6 FPS pelo
  WebGPU, com travadas de 2 s.
- **Babylon e Three:** os dois passam no mínimo, com 54–58 e 59–60 FPS no M35.
- **Desempate:** o veredito de beleza do mantenedor, refeito com o painel de efeitos. A imagem mais limpa
  do Babylon ganhou, depois que o TAA resolveu o serrilhado e a configuração do SSR foi corrigida. Também
  pesaram o desktop estável no teto e o Babylon Native.

Relatório: `docs-mentor/rascunhos/analises/relatorios/2026-12-13--e2-f4-comparacao-e-decisao.md`.

## O que foi descartado

**Descartados:**
- **Bevy web:** sai como plataforma web.
- **Three.js:** perdeu no desempate.
- **Páginas e pacotes do laboratório:** continuam em `.mentor-saidas/`, como registro e como base para o
  E6.

**O que sobrevive:**
- os contratos neutros de engine: `cena.json`, o quadro da física e a bola por shader;
- o perfil mínimo (`web/comum/minimo.js`);
- o painel de efeitos (`web/comum/painel.js`), base da TASK-RF-057;
- as armadilhas, registradas no padrão `docs-mentor/padroes-de-stack/babylonjs.md`.

## A tarefa que isto destrava

- **TASK-RF-057, na reserva:** o painel de efeitos com FPS ao vivo no produto web.
- **E6:** o produto web no Babylon.js, a planejar.
- **Épico nativo, em rascunho:** `docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`.

## Desfecho e Validacao Real

**O que foi medido no M35 (13/12/2026):**
- **Bevy `?minimo&sem_estudio`, 3 rodadas por caminho:**
  - **WebGL2:** 8,6 / 8,7 / 8,6 FPS no plano aberto; primeiro quadro em 11,0 s a frio, depois 3,7 e 3,3 s.
  - **WebGPU:** 6,1 / 6,1 / 5,9 FPS, com 1% low em 0,7 e o pior quadro perto de 2,2 s; primeiro quadro em
    2,7–4,4 s.
  - **Física:** r de 0,67 a 0,72, sem espera, com o digest certo e nenhum pedido externo.
- **O que ficou sem medida:** o `?minimo` do Bevy com a cena inteira.

**O que foi conferido no Chrome do desktop:** o painel de efeitos troca cada chave no Babylon e no Three
sem recarregar e sem erro no console.

**Validação do mantenedor:**
- mediu o celular, julgou a beleza com o painel e escolheu o Babylon;
- apontou o metal espelhado demais pelo SSR, que era configuração e foi corrigido;
- aprovou a ADR-010 e o padrão de stack.

**Armadilhas:** estão em "Achados durante a execução" e no padrão do Babylon:
- o limite de 8 luzes por material no WebGPU;
- os 32 bytes por amostra do pré-passe com SSAO, SSR e TAA juntos;
- o SSR em gama;
- o WGSL do SSR que quebra com `attenuateBackfaceReflection`;
- no Three, a aberração cromática com o centro nulo e a normal crua no SSR;
- o pacote guardado no cache do navegador.

```json mentor:memoria
{
  "resultado": "E2 decidido: Babylon.js e a plataforma web do E6 e do E7 (ADR-010, aceita em 13/12/2026). O Bevy web nao passa no M35 nem no perfil minimo (8,6 FPS no WebGL2, 6 no WebGPU). O Babylon (54-58 FPS) e o Three (59-60) passam no minimo; o desempate foi o veredito de beleza com o painel de efeitos (?painel).",
  "aprendizados": [
    "Babylon 9.39 no WebGPU: no maximo 8 luzes por material (um bloco de uniformes por luz, limite de 12 por estagio); acima disso ignora as ultimas da lista.",
    "Babylon: SSAO2, SSR e TAA juntos passam dos 32 bytes por amostra do pre-passe; precisa de setMaximumLimits no WebGPUEngine.",
    "Babylon SSR: os padroes supoem imagem em gama e sem borrao pela rugosidade, e o metal vira espelho. Usar entrada e saida lineares, blurDispersionStrength acima de 0 e useFresnel. Com attenuateBackfaceReflection, o WGSL nao compila.",
    "Three r187: chromaticAberration quebra com o centro nulo (passar vec2(0.5, 0.5)); o SSRNode pede a normal de vista crua numa saida MRT de meia precisao.",
    "O painel de efeitos custou cerca de 200 linhas no Babylon e 220 no Three: esforco parecido nas duas."
  ],
  "limites_conhecidos": [
    "Um aparelho de cada lado (o M35 e o desktop do mantenedor).",
    "Sem WebGPU no celular para o Babylon e o Three.",
    "O ?minimo do Bevy com a cena inteira nao foi medido.",
    "O painel so foi conferido no Chrome do desktop.",
    "Pelo WebGPU, o Babylon perde as luzes pontuais de banho e o neon quando as luzes de show estao ligadas."
  ]
}
```
