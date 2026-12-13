# E2 · F3b · Candidato Babylon.js (TASK-SPIKE-007)

> Laboratório: `.mentor-saidas/spikes/e2-plataforma-web/codigo/` (página em `web/babylon/`, empacotamento
> em `babylon/`, peças comuns em `web/comum/`). Medidas em `.mentor-saidas/spikes/e2-plataforma-web/saida/medidas/`.

## Pergunta

O Babylon.js 9.39 desenha a cena de referência da F2 no navegador, pelo WebGPU e pelo recuo WebGL2, com
a física do Worker da F1 tocando em tempo real, dentro dos critérios eliminatórios do E2 (download,
recuo, 60 FPS no desktop, primeiro quadro) e, pela Revisão 3, no Galaxy M35?

## Resposta

**O Babylon.js passa no desktop e, com um perfil próprio, roda no M35.** Com a cena do contrato inteira
(6 luzes, sombra, IBL e pós), o celular fica em ~9 FPS. No perfil `?minimo` (geometria, materiais e luz
base) fica em 48–51 FPS com a cena inteira e em 56–59 FPS sem o estúdio, na resolução nativa. O
mantenedor escolheu o mínimo sem estúdio como padrão do celular, com meta de 60 FPS.

| Critério | Resultado (2ª bateria e seguintes, 6 luzes) | Situação |
|---|---|---|
| Download ≤ 15 MB brotli | **~1,6 MB** pelos dois caminhos (código ~0,6 MB com a física, assets 928 KiB), pela lista do que a página baixou de fato; 1,19 MB no mínimo sem estúdio do M35. O Bevy baixa 6,0/6,5 MB | passa |
| Funciona no recuo WebGL2 | sim, cena inteira, 3 câmeras, bolas por código e sombras; a luz ambiente do `.hdr` também funciona no WebGL2 (no Bevy ela caía) | passa |
| 60 FPS no desktop | Chrome no teto do monitor de 120 Hz pelos dois caminhos (116,6–119,8); Firefox 84–96 | passa |
| Primeiro quadro ≤ 5 s | Chrome 1,1–2,4 s; **Firefox 5,0–5,8 s** (a frio e com cache) | passa no Chrome; no limite no Firefox |
| Sem CDN da Babylon | nenhum pedido fora do servidor local em nenhuma medida (até 185 recursos por medida, conferidos pela URL completa) | passa |
| M35 (Revisão 3): 30 FPS no plano aberto, primeiro quadro ≤ 10 s | cena do contrato: ~9 FPS (sem estúdio e com 1/4 dos pixels, 8–9); **mínimo: 42–48 FPS no plano aberto; mínimo sem estúdio: 54–58**; primeiro quadro 1,2–5,9 s | passa só no perfil mínimo |

O que falta para os 60 FPS estáveis no celular são as quedas (1% low de 24–29 FPS), não a média, e o
calor do aparelho tira de 3 a 4 FPS. No desktop, o `?completo` liga o que o app tem e o Babylon também,
mas fica sem as sombras de contato, sem a neblina volumétrica e sem as luzes de show.

Física: digest `34fd7be2d5a90bd0`, r = 0,42 a 0,45, nenhuma espera e os números 20, 7, 23, 4, 14 e 2,
os mesmos da F1 e da F3a.

## Como o candidato foi montado

- **Um pacote para os dois caminhos.** O `babylon/construir.mjs` empacota `web/babylon/principal.js`
  com o esbuild (ESM minificado, com divisão de código) em `web/babylon/pacote/`. O Babylon escolhe
  `WebGPUEngine` ou `Engine` (WebGL2) ao abrir a página, por `web/comum/caminho.js`: sem
  `navigator.gpu`, sem adaptador ou com o `requestAdapter()` passando de 500 ms, vai para o WebGL2.
  É o achado da revisão da F3a (no M35 o `requestAdapter()` levou de 5,7 a 13,9 s).
- **Sem CDN.** O Babylon busca na CDN dele o decodificador do meshopt, a tabela das luzes de área
  (LTC) e, no WebGPU, o compilador GLSL. `Tools.CDNBaseUrl` aponta para `web/babylon/vendor/`, onde o
  `construir.mjs` põe o decodificador do meshoptimizer 1.2.0 (o mesmo que comprimiu os modelos) e a
  tabela LTC (65 536 bytes, sha256 `44d531d7…db70891`, baixada uma vez). O compilador GLSL não é
  copiado porque nenhum shader GLSL roda no WebGPU.
- **Modelos:** a versão `web-compacta` da F2 (meshopt + quantização), lida pelo loader glTF do Babylon.
- **Tema escuro:** `web/comum/cena.js` aplica as regras e exceções de `cena.json → tema` pelo nome do
  nó ou do pai, como a F3a. Reflectância do Bevy convertida por `metallicF0Factor = 4 r²` (F0 do Bevy
  = 0,16 r²; o do Babylon é 0,04).
- **Luzes:** as essenciais e de área do `cena.json` (spot e ponto em candela, área retangular em nits,
  `RectAreaLight` pendurada num nó com a rotação do contrato). As intensidades e o IBL já saem
  multiplicados pelo fator de exposição (0,001002), e a imagem fica com exposição 1: o Bevy expõe as
  luzes e não expõe o emissivo nem o fundo. Fundo e luz ambiente constante copiados do app, como na F3a.
- **IBL:** `HDRCubeTexture` pré-filtrada a 256 px, intensidade 160 × exposição, nos dois caminhos.
- **Pós:** `DefaultRenderingPipeline` com HDR, ACES, bloom (limiar 1,1 e intensidade 0,14 do
  `cena.json`) e MSAA 4×. Sombra do spot principal com PCF, mapa de 2048.
- **Bolas:** um plugin do `PBRMaterial` (`web/babylon/bola.js`) troca o albedo antes das luzes. No
  WebGPU injeta o `bola.wgsl` da F2 sem mudar uma linha; no WebGL2, um porte em GLSL. 101 materiais
  (números 0 a 100), a esfera de 24 segmentos e o atlas de glifos SDF de 12 KB.
- **Animação:** `web/comum/cena.js → poseDasPecas` aplica as regras de `cena.json → animacao` (roda,
  agitador, catraca, pino e pistão) a partir do quadro v1. Peça neutra de engine, para a F3c reusar.
- **Parâmetros:** os da página do Bevy: `?webgl2`, `?auto&rodadas=3`, `?camera=0..2`, `?oraculo`,
  `?sem_estudio` e `?escala=0.5`. Esta última usa o nível de escala do próprio Babylon
  (`setHardwareScalingLevel`), não o CSS.

## Medidas

### Tamanho (Babylon 9.39.0, esbuild 0.28.2)

| | Valor |
|---|---|
| `principal.js` (entrada) | 282 KiB bruto · 56,6 KiB brotli |
| pacote inteiro, com os shaders dos dois caminhos | 542 arquivos · 1 345 KiB brotli |
| baixado de fato no WebGL2 | 179 pedidos · código 727 KiB brotli · assets 928 KiB brotli · **1,62 MB** |
| assets em brotli (`cena.json`, bola, `.hdr`, dois `.glb` compactos, glifos) | 928 KiB |

Para comparar, o Bevy baixa 6,0 MB pelo WebGPU e 6,5 MB pelo WebGL2: o `.wasm` sozinho tem 4,2 a 4,7 MB
em brotli.

O Babylon carrega os shaders sob demanda: no WebGL2 foram **166 pedidos pequenos** (2,2 MB brutos) depois
do `principal.js`. Num servidor local isso não pesa; no celular, por HTTP/1.1 em Wi-Fi, pode pesar no
primeiro quadro. Se pesar, o ajuste é empacotar sem divisão de código (um arquivo maior, menos pedidos).

### Rodada informativa (WebGL2, navegador embutido do Claude, Chromium 156, RX 6600, monitor de 60 Hz)

Mesma base da rodada informativa da F3a, que deu 60 FPS no Bevy.

| Medida | Valor |
|---|---|
| FPS médio · 1% low · pior quadro: plano aberto | 59,9 · 53,7 · 30,3 ms |
| close na catraca | 59,9 · 52,5 · 34,6 ms |
| frontal | 59,9 · 52,8 · 26,9 ms |
| Primeiro quadro (com cache) | 1 023 ms: modelos carregados em 339 ms, depois os shaders |
| Física | r = 0,42; nenhuma espera; digest `34fd7be2d5a90bd0`; números 20, 7, 23, 4, 14 e 2 |
| Memória | 64 MB de heap JS usado (o Chromium não expõe `measureUserAgentSpecificMemory` sem isolamento) |

Uma rodada anterior, com o painel do navegador escondido, deu 10 FPS com a mediana do quadro cravada em
66,7 ms: era o navegador estrangulando a página em segundo plano, não o Babylon. Ela fica fora da conta.

### Oráculo das bolas

- **WebGL2 (porte GLSL):** confere com a `oraculo_folha.png` nos algarismos com zero à esquerda, no
  sublinhado, na cor pelo final do número e no disco escuro das bolas claras (00, 10, 20…). A diferença
  pixel a pixel (35% dos pixels acima de 32 níveis) vem do sombreado: a folha foi desenhada com luz e
  o oráculo é sem luz, como na F3a.
- **WebGPU (`bola.wgsl` da F2):** mesma conferência no Chrome do mantenedor, sem erro de compilação
  nem aviso no console.

## O que não foi possível reproduzir

| Item | WebGPU | WebGL2 |
|---|---|---|
| Neblina volumétrica e luzes de show | não (só o Bevy tem; ficam fora das medidas nos três candidatos) | não |
| SSAO, CAS, deband, vinheta e saturação do pós "efeitos" | não montados: o contrato de medida usa o pós essencial | igual |
| SMAA | trocado por MSAA 4× nos três candidatos | igual |
| Bloom | o do Babylon (limiar, peso, núcleo 64) não é o do Bevy (mip-chain com reforço de baixa frequência): a forma do brilho difere | igual |
| Luz ambiente constante | `HemisphericLight` com céu e chão da mesma cor, aproximação da `AmbientLight` do Bevy | igual |
| Travas dos tubos | paradas: `travas_abertas` não está no quadro v1 (lacuna já registrada na F2) | igual |

## Lacuna encontrada na F2 e corrigida

A versão `web-compacta` do `globo.glb` quebrava o contrato de animação. A quantização das posições
(o `meshopt()` da glTF-Transform) grava a transformação que desfaz a quantização no nó da malha. Num nó
sem filhos ela ia para o próprio nó, e a pose dele deixava de ser a do `.glb` universal, que é a que o
`cena.json → animacao` descreve. Isso atingia cinco das sete peças animadas: roda, agitador, pino, haste
e mola. Ao aplicar a pose do contrato, a página apagava a escala da dequantização, e a mola virava uma
espiral do tamanho do globo. Não dava para compensar na página: o contrato não guarda o pivô da roda nem
o do agitador.

O Bevy não sofreu isso porque lê o `.glb` universal. A F3c sofreria o mesmo.

**Correção (aprovada pelo mantenedor em 13/12/2026):** no `cena/preparar.mjs`, antes da quantização, a
malha de cada nó animado desce para um filho `<nome>_malha` sem transformação, e uma conferência derruba a
geração se a pose de algum nó animado mudar. O globo compacto passou de 585,1 para 585,6 KiB em brotli; o
estúdio saiu byte a byte igual; o validador da Khronos continua com 0 erros e 0 avisos. Nenhuma regra
do tema cita peça animada, então o nível a mais não muda papel nenhum.

## Ajuste em `web/comum/medidas.js`

A lista de recursos da medida guardava só o caminho de cada pedido, então um pedido à CDN apareceria
como `/meshopt_decoder.js` e passaria por local no critério "sem CDN". Agora um pedido a outro host sai
com a URL inteira. As medidas da F3a não mudam: lá todo pedido era local.

## Roteiro de medidas para o mantenedor

O servidor é o mesmo da F3a:

```bash
node .mentor-saidas/spikes/e2-plataforma-web/codigo/servir.mjs
```

| Onde | URL | Rodadas |
|---|---|---|
| Chrome, WebGPU | `http://localhost:8091/babylon/index.html?auto&rodadas=3` | 3 |
| Chrome, WebGL2 | `http://localhost:8091/babylon/index.html?webgl2&auto&rodadas=3` | 3 |
| Firefox (cai no WebGL2) | `http://localhost:8091/babylon/index.html?auto&rodadas=3` | 3 |
| Galaxy M35 | `http://192.168.1.101:8091/babylon/index.html?auto&rodadas=3` | 3 |
| M35, se a cena inteira ficar abaixo de 30 FPS | `http://192.168.1.101:8091/babylon/index.html?sem_estudio&escala=0.5&auto&rodadas=3` | 3 |
| M35 sem estúdio | `http://192.168.1.101:8091/babylon/index.html?sem_estudio&auto&rodadas=3` | 3 |
| Beleza, prints (informativo) | `http://localhost:8091/babylon/index.html?completo` contra `http://localhost:8091/bevy/index.html?show`, teclas 1, 2 e 3, painel escondido com H | |
| FPS do completo (informativo) | `http://localhost:8091/babylon/index.html?completo&auto&rodadas=1` e o mesmo no M35 | 1 |
| M35 mínimo | `http://192.168.1.101:8091/babylon/index.html?minimo&auto&rodadas=3` | 3 |
| M35 mínimo sem estúdio | `http://192.168.1.101:8091/babylon/index.html?minimo&sem_estudio&auto&rodadas=3` | 3 |

A primeira rodada de cada navegador deve ser a frio (aba anônima nova ou cache limpo), porque é ela que
mede o primeiro quadro do critério.

## Defeito: só 4 das 6 luzes chegavam aos materiais (corrigido)

O `PBRMaterial` do Babylon aceita 4 luzes por material no padrão (`maxSimultaneousLights = 4`). A cena tem 6
(ambiente, key, rim e as três de área), e as malhas listavam as 6, mas o shader só usava as 4 primeiras: a
`softbox_dir` e o `telao` não iluminavam nada. A página agora sobe o limite de todo material para o total
de luzes. A cena enxuta ficou mais clara do lado direito e mais cara de desenhar.

**As medidas da primeira bateria abaixo foram feitas com o defeito** (4 luzes por material) e não valem
para os critérios; ficam só como registro. A segunda bateria, com as 6 luzes, substitui a primeira.

## Medidas do mantenedor, 1ª bateria (13/12/2026, com só 4 luzes por material: não valem)

Monitor de 120 Hz no desktop. Física igual em todas as rodadas: digest `34fd7be2d5a90bd0`, nenhuma espera.

| Onde | Rodadas | Primeiro quadro | FPS médio (aberto · catraca · frontal) | 1% low | r |
|---|---|---|---|---|---|
| Chrome 158, WebGPU | 3 | 1,4 s na 1ª; 1,3 s nas seguintes | 116,7 a 119,9 · 117,8 a 119,9 · 119,6 a 119,9 | 31 a 116 | 0,41 a 0,42 |
| Chrome 158, WebGL2 (`?webgl2`) | 2 | 1,6 s e 1,1 s | 119,6 a 119,9 nas três | 86 a 116 | 0,42 |
| Firefox 154, WebGL2 (sem WebGPU no Linux) | 3 | **8,1 s** na 1ª; 4,4 e 5,7 s | 118,5 a 120,4 nas três | 37 a 66 | 0,46 |
| Galaxy M35, WebGL2 | 3 | 6,1 s na 1ª; 3,1 e 3,3 s | **9,3 a 9,6** · 13,8 a 14,1 · 9,6 a 9,8 | 3 a 7 | 0,68 a 0,69 |

- **Desktop:** o Babylon fica colado nos 120 Hz do monitor nos dois caminhos do Chrome e no Firefox; o
  Bevy fazia 82 a 86 no WebGPU e 103 no WebGL2. O teto agora é o monitor, não a página.
- **Primeiro quadro na 1ª rodada do Chrome:** o Chrome do mantenedor já tinha aberto o oráculo desta
  página antes, então parte do pacote pode ter vindo do cache; o número a frio de verdade é o do
  Firefox e o do M35.
- **Firefox:** passa do critério de 5 s na 1ª rodada (8,1 s). Pelas marcas, 3,3 s foram entre a
  engine pronta e a chegada de `cena.json`, `bola.json` e `bola.wgsl` (três arquivos pequenos), e 2,0 s
  nos modelos. Na 2ª rodada o mesmo trecho levou 2,5 s. Causa não isolada: o Chrome no mesmo servidor
  leva milissegundos.
- **M35:** cerca de 10 FPS no plano aberto e 14 no close, contra 0,5 do Bevy na mesma cena (20 vezes
  mais). Primeiro quadro dentro dos 10 s da Revisão 3; os 30 FPS no plano aberto não. O Chrome do
  Android não expôs `navigator.gpu` pela rede local (página em `http://`, fora de contexto seguro), então
  o celular ficou no WebGL2.
- **Download:** o servidor do laboratório não comprime; 6,0 MB transferidos sem compressão em 176 a
  178 pedidos, que dão os 1,62 MB em brotli da seção de tamanho.
- **Beleza (veredito do mantenedor):** sem diferença visível para o Bevy web. A diferença que ele vê é
  para o app nativo, que liga efeitos que nenhuma das páginas de medida liga (ver abaixo).

## O que o app nativo liga e as páginas de medida não

As páginas de medida dos três candidatos montam só o pós essencial do contrato (`cena.json → pos.essencial`):
HDR, ACES, bloom, MSAA 4×, sombra do spot principal, luzes de área e IBL. É a base comum para comparar
desempenho. O app nativo, no padrão (`src/sorteio/graficos_ui.rs → ConfigGrafica::default`), liga mais:

| Efeito do app (padrão) | Bevy web (F3a) | Babylon web (F3b) |
|---|---|---|
| Neblina volumétrica e feixes das luzes de show | só com `?show`, só no WebGPU | não montado |
| Sombras de contato (marcha de raio na tela) | não montado | não montado |
| SSAO | não montado | não montado |
| SMAA + CAS (nitidez) | MSAA 4× no lugar | MSAA 4× no lugar |
| Vinheta, saturação 1,08 e deband | não montados | não montados |
| SSR, profundidade de campo, motion blur e aberração cromática | desligados no app também | desligados no app também |

O app não usa traçado de raio por hardware (não há Solari nem outra extensão de RT no código; o WebGPU
também não expõe RT). O que lembra traçado de raio são as sombras de contato e o SSR, que marcham raios
na imagem da tela.

## Modo `?completo` (comparação de beleza)

Pedido do mantenedor em 13/12/2026, só no Babylon. Liga, além do pós essencial, o que o app nativo liga
no padrão e o Babylon tem. Os módulos só baixam com o parâmetro: o pacote do enxuto continua com 54,7 KiB
de entrada.

| Efeito do app | No `?completo` do Babylon |
|---|---|
| SSAO (qualidade média sem TAA) | `SSAO2RenderingPipeline`, meia resolução, 16 amostras, raio 0,25 m, em meio-float (em 8 bits ele cortava o HDR e lavava a imagem) |
| CAS, força 0,45 | nitidez do `DefaultRenderingPipeline`, borda 0,45 |
| Vinheta (0,34 no tema escuro) | vinheta do processamento de imagem, peso 1,2 (aproximada a olho: as fórmulas diferem) |
| Saturação 1,08 | curvas de cor, saturação global +8 (escala de −100 a +100) |
| Deband | dithering do processamento de imagem |
| SMAA | continua MSAA 4× (o Babylon não tem SMAA) |
| Sombras de contato | não há no Babylon |
| Neblina volumétrica e luzes de show | não há volume de neblina para spot: a luz volumétrica do Babylon 9.39 é só para luz direcional e só no Frame Graph. Pelo `cena.json → papeis_de_luz`, sem neblina as luzes de show ficam apagadas, como no app |

No WebGPU o SSAO pede a extensão de render target múltiplo da engine, que é um módulo à parte
(`Engines/WebGPU/Extensions/engine.multiRender.js`); sem ele a página quebrava.

As duas páginas têm agora um rótulo fixo no canto superior direito, visível com o painel escondido, para
as capturas: `Babylon.js 9.39.0 · WebGPU · completo` e `Bevy 0.20 · WebGPU · show`, por exemplo.

Correção depois da primeira olhada do mantenedor (13/12/2026: "fica com mais serrilhado"): com o SSAO, a cena
é desenhada no alvo do pré-passe dele, que nasce sem MSAA, e o MSAA 4× do pós padrão deixava de valer. O
`ssao.textureSamples = 4` devolve o MSAA ao pré-passe (conferido: `prePassRenderer.samples` = 4 no WebGL2 do
navegador embutido e no WebGPU do Chrome do mantenedor, sem erro no console).

## Medidas do mantenedor, 2ª bateria (13/12/2026, 6 luzes por material)

Arquivos de `saida/medidas/` das 07:31 às 08:08 UTC. FPS médio por câmera; o monitor do desktop é de 120 Hz.

| Onde | Caminho | Variante | Rodada | 1º quadro | Plano aberto | Close | Frontal | Total |
|---|---|---|---|---|---|---|---|---|
| Chrome | WebGPU | enxuto | 1 (frio) | 2,4 s | 114,4 | 117,6 | 118,7 | 116,6 |
| Chrome | WebGPU | enxuto | 2 | 1,4 s | 119,3 | 4,0 ⚠ | 119,8 | 14,0 ⚠ |
| Chrome | WebGPU | enxuto | 3 | 1,5 s | 119,6 | 119,4 | 119,9 | 119,6 |
| Chrome | WebGL2 | enxuto | 1 (frio) | 1,9 s | 3,2 ⚠ | 119,9 | 118,9 | 7,1 ⚠ |
| Chrome | WebGL2 | enxuto | 2 | 1,4 s | 119,8 | 119,8 | 120,0 | 119,8 |
| Chrome | WebGL2 | enxuto | 3 | 1,1 s | 119,8 | 119,9 | 119,8 | 119,8 |
| Firefox | WebGL2 | enxuto | 1 (frio) | 5,0 s | 87,2 | 82,0 | 87,8 | 85,8 |
| Firefox | WebGL2 | enxuto | 2 | 5,8 s | 85,0 | 80,2 | 87,1 | 84,2 |
| Firefox | WebGL2 | enxuto | 3 | 5,7 s | 92,3 | 103,0 | 94,2 | 96,0 |
| M35 | WebGL2 | sem estúdio, escala 0,5 | 1 (frio) | 5,9 s | 6,6 | 10,9 | 7,1 | 8,0 |
| M35 | WebGL2 | sem estúdio, escala 0,5 | 2 | 3,5 s | 6,9 | 12,5 | 7,7 | 8,8 |
| M35 | WebGL2 | sem estúdio, escala 0,5 | 3 | 3,8 s | 7,2 | 12,5 | 7,8 | 9,0 |

⚠ Uma câmera inteira a 3–4 FPS no meio de rodadas a 120 é a aba ou a janela fora de foco (o navegador
estrangula o `requestAnimationFrame`), não a cena: essas duas rodadas não entram na conclusão.

Leitura:

- **Desktop:** Chrome no teto do monitor nos dois caminhos; o Firefox fica entre 84 e 96 FPS. Primeiro
  quadro de 1,1 a 2,4 s no Chrome e de 5,0 a 5,8 s no Firefox.
- **Celular:** sem estúdio e com um quarto dos pixels (canvas de 539 × 909), o M35 fica em 8–9 FPS. Cortar
  pixels e o estúdio quase não mudou nada em relação aos ~10 FPS da cena inteira da 1ª bateria. Então o
  gargalo do celular não é a resolução: é o custo por objeto e por luz (6 luzes, 3 delas de área com LTC,
  sombra de 2048, IBL, verniz, pós em textura meio-float com bloom e MSAA). O `?minimo` abaixo foi feito
  para separar isso.

Observações do mantenedor nos prints: o `?show` do Bevy tem FPS baixo; o `?completo` do Babylon tem FPS bom,
mas ficava mais serrilhado que o enxuto (corrigido acima).

## Modo `?minimo` (diagnóstico do celular)

Pedido do mantenedor em 13/12/2026: "só material, o 3D e luz base pra enxergar". O que fica e o que sai:

| Fica | Sai |
|---|---|
| Geometria inteira (com `?sem_estudio`, só o globo e a mesa) | Spots `key` e `rim`, as 3 luzes de área e a sombra |
| Cor, rugosidade e metálico de cada material do tema | Reflexo do `.hdr` (IBL), verniz (clearcoat) |
| Luz ambiente hemisférica + uma direcional na direção do `key`, sem sombra | Emissivo dos LEDs, telão e softbox, e o bloom |
| ACES e exposição no próprio shader; MSAA do canvas | `DefaultRenderingPipeline` inteiro (nenhuma passada em textura) |

As faixas dos LEDs continuam ciano e laranja porque é a cor base delas no tema; elas não emitem luz.

Se o mínimo subir muito no M35, o custo está nas luzes e no pós e vale medir o meio-termo. Se ficar perto
dos 9 FPS, o custo é a quantidade de objetos (350 malhas, 212 ativas no plano aberto, cada bola com material
próprio) e o próximo passo é instanciar as bolas e juntar as malhas estáticas.

### Resultado do `?minimo` no M35 (13/12/2026, 08:44–08:51 UTC, WebGL2, resolução nativa 1078 × 1819)

| Variante | Rodada | 1º quadro | Plano aberto | Close | Frontal | Total | 1% low |
|---|---|---|---|---|---|---|---|
| mínimo sem estúdio | 1 (frio) | 2,9 s | 55,6 | 60,0 | 57,0 | 57,3 | 26,5 |
| mínimo sem estúdio | 2 | 1,2 s | 56,0 | 59,9 | 57,2 | 57,5 | 27,8 |
| mínimo sem estúdio | 3 | 1,2 s | 55,7 | 60,0 | 57,1 | 57,4 | 28,0 |
| mínimo | 1 (frio) | 2,8 s | 42,3 | 59,2 | 45,7 | 48,3 | 18,9 |
| mínimo | 2 | 1,4 s | 47,5 | 60,0 | 48,1 | 51,4 | 20,8 |
| mínimo | 3 | 1,3 s | 45,7 | 59,9 | 46,0 | 50,0 | 20,3 |

Física sem espera em todas (r de 0,69 a 0,78). O campo `luzes_por_material` da medida mostra 4 porque é o
padrão do Babylon e o mínimo tem só 2 luzes.

Leitura: com a cena inteira e **4× mais pixels** que a bateria anterior, o mínimo passa de ~9 para ~50 FPS
(sem estúdio, ~57, perto do teto de 60 da tela). A quantidade de objetos não é o gargalo do celular: o
custo estava nas luzes, na sombra, no IBL/verniz e no pós em textura. O próximo passo, se for o caso, é
religar um item de cada vez para achar quanto cada um custa e montar um perfil "celular" que caiba em
30 FPS.

### Decisão do mantenedor e ajustes do mínimo (13/12/2026)

O mantenedor escolheu o **mínimo sem estúdio como padrão do celular**, com meta de **60 FPS**, e pediu mais
brilho: a cena estava "escura demais, com a luz de vela/lamparina". Ele também viu o aro de ferro da boca do
globo preto. Ajustes:

- **Aro preto:** é o material `aluminio` (metálico 0,9, cor clara, sem verniz). Metal não tem cor difusa:
  o que se vê nele é o reflexo do ambiente, e o mínimo não tem IBL. Só sobrava o brilho especular da
  direcional, num ângulo estreito. O verniz não tem relação. No mínimo, todo metal vira dielétrico com a
  mesma cor base e a mesma rugosidade (`metallic = 0`), sem custo de GPU. Primeira tentativa: com a cor base do próprio
  metal (aço 0,84–0,91 linear) as peças ficaram brancas; trocada pelas cores fixas abaixo. A alternativa seria um IBL
  pré-filtrado pequeno, que devolve o reflexo, mas custa uma amostra de cubo por pixel e o
  pré-filtro do `.hdr` na carga.
- **Brilho:** a luz base (hemisférica + direcional) ganha um multiplicador `BRILHO_MINIMO = 3`, escolhido
  a olho no plano aberto contra o enxuto. Com 1 a cena fica escura, com 8 estoura a mesa e o globo. O
  parâmetro `?brilho=` muda o ganho. Quando ele é passado, o valor entra no rótulo e no nome da variante.
- Nenhum dos dois ajustes muda o custo do quadro: os 57 FPS medidos valem como referência até a próxima
  medida. Para chegar a 60 sem quedas, o que falta é o 1% low (26–28 FPS), não a média.

### Cores dos metais no mínimo (13/12/2026, definidas com o mantenedor)

| Grupo | Peças | Cor (sRGB) |
|---|---|---|
| Ferro fosco | o resto das peças de `aco` (agitador, motor, pistão, juntas) | 0,30 · 0,31 · 0,33 |
| Alumínio | o resto das peças de `aluminio` (orelha do pistão, pino trava, motor, mesa) | 0,68 · 0,70 · 0,73 |
| Aro da boca | `estrutura_aro_boca_globo`, `borda_flange_0/1` | a cor do material `estrutura` do globo (o suporte cinza, ~0,44) |
| Eixo e parafusos | `eixo_catraca`, `porca_de_mao_eixo_catraca` (não metálica e quase preta no .glb), `Bolt*`, `nut_*`, `parafuso*` | 0,56 · 0,58 · 0,61 |
| Outros metais (estúdio, mola) | cor própria, limitada a 0,4 linear no canal mais alto | — |

Materiais divididos entre grupos ganham uma cópia por grupo. Também a pedido ("não pode ser preto"), a luz
ambiente do mínimo foi multiplicada por mais 4 (`PREENCHIMENTO_MINIMO`). Ela faz o papel do IBL, que é quase
todo o preenchimento do enxuto, e sem esse ganho o lado das peças de costas para a direcional ficava preto
no close. A direcional não mudou. As faixas claras em volta das bocas são o neon (`globo_neon_*`, cor base
ciano), não metal.

### Mínimo sem estúdio depois dos ajustes (M35, 13/12/2026)

| Versão (horário UTC das medidas) | Rodadas | Total (FPS) | Plano aberto | Close | Frontal | 1% low |
|---|---|---|---|---|---|---|
| Brilho 1, metais originais (08:44–08:47) | 3 | 57,3–57,5 | 55,6–56,0 | 60 | 57,0–57,2 | 26,5–28,0 |
| Brilho 3, metais com a própria cor (09:27–09:30) | 3 | 53,0 · 57,3 · 57,3 | 49,4 · 55,9 · 55,7 | 59–60 | 52,1 · 56,6 · 56,9 | 21,5 · 27,8 · 28,1 |
| Cores fixas dos metais + preenchimento ×4 (09:53–10:00) | 6 | 51,3–52,2 | 48,2–48,6 | 60 | 47,0–49,5 | 20,3–22,4 |

Leitura:

- **O brilho não custa nada:** com brilho 3, as rodadas 2 e 3 deram os mesmos 57 FPS do brilho 1. A
  intensidade é um número que multiplica a mesma conta; o custo da luz depende de quantas luzes há e de
  quão complexo é o shader, não de quão forte ela é.
- A queda para ~52 veio junto com o último pacote (pacote de 09:33 UTC), que mudou duas coisas:
  - o preenchimento ×4: também é só um número, então não custa nada;
  - 14 materiais a mais, cópias por grupo de metal. O shader é o mesmo, mas são mais trocas de material
    por quadro na CPU. É pouco para explicar 1,7 ms por quadro sozinho.
- A outra suspeita é o calor do aparelho: medidas seguidas por mais de uma hora, e a mediana fica em
  16,8 ms nas três versões. A queda vem de mais quadros perdendo o vsync, que é o sinal típico de
  estrangulamento térmico ou de uma CPU no limite. A 1ª rodada das 09:27 já tinha caído para 53 com o
  pacote anterior.
- Sem um A/B no mesmo aquecimento não dá para separar as duas causas.

### Causa da queda para ~48 FPS: defeito do pacote das cores (corrigido)

O mantenedor repetiu a medida com o aparelho frio e o plano aberto continuou em 48 FPS. Então não era calor.
A investigação:

- **As cópias de material não custam nada.** Medido no desktop, o processador gasta 0,87–0,93 ms por quadro
  com as cópias e 0,96 ms sem elas. As cópias usam o mesmo programa de shader dos outros materiais: são 7
  programas na cena inteira, e não há nenhum `#define` diferente entre a cópia do aço e a `estrutura`.
- **O defeito:** a função `materialMinimo` desligava o verniz, o metálico e o emissivo só na primeira malha
  de cada material. A pintura do tema (`aplicarMaterial`) roda de novo para cada malha que divide o
  material e religava os três. Nos materiais divididos, o mínimo voltou a ter:
  - o verniz do `acrilico` (papel `acrilico_camara`, 7 malhas, transparente, cobre boa parte da tela no
    plano aberto): uma segunda camada especular sobre cada pixel da câmara, já pago duas vezes pela
    transparência;
  - o emissivo do neon (`globo_neon_primario`, 6 malhas). Sob a luz forte do mínimo ele foi ao branco, e
    é por isso que os LEDs do print das 07:27 estão brancos.

  Isso bate com o padrão das medidas: o plano aberto e o frontal caíram, e o close, onde a câmara quase não
  aparece, ficou em 60.
- **Correção:** o desligamento agora vale a cada chamada. Conferido no navegador: nenhum material usado
  tem verniz, metálico ou emissivo.
- **LEDs:** no mínimo, os papéis com emissivo e cor base (neon e LEDs) ficam sem iluminação (`unlit`), na
  cor base × 0,5 (`LED_MINIMO`). Voltam a ser azul e laranja, sem luz própria nem bloom, e ficam ainda mais
  baratos que um material iluminado.
- **Diagnóstico `?cores_metal=0`:** tira as cores fixas e o preenchimento extra, para comparar o FPS em
  sequência no mesmo aparelho, se ainda houver dúvida sobre as cópias.

As medidas das 09:53 às 10:00 e a das 07:27 (horário do aparelho) foram feitas com o defeito e não valem
para o mínimo.

### Mínimo sem estúdio depois da correção (M35, WebGL2, resolução nativa, 13/12/2026)

O pacote corrigido foi gerado às 10:31 UTC. Cada linha é uma rodada isolada: a URL foi reaberta já com
`rodada=3`, então todas aparecem como rodada 3 no arquivo.

| Horário UTC | Pacote | 1º quadro | Plano aberto | Close | Frontal | Total | 1% low |
|---|---|---|---|---|---|---|---|
| 10:24 | com o defeito | 2,4 s | 48,3 | 60,0 | 49,4 | 52,1 | 21,6 |
| 10:32 | corrigido | 3,5 s | 54,1 | 59,5 | 58,6 | 57,1 | 24,1 |
| 10:34 | corrigido | 1,7 s | 57,9 | 60,0 | 58,5 | 58,7 | 28,8 |
| 10:35 | corrigido | 1,5 s | 54,8 | 60,0 | 52,6 | 55,7 | 25,8 |
| 10:37 | corrigido | 1,6 s | 55,7 | 59,9 | 52,0 | 55,8 | 26,0 |
| 10:51 | corrigido, aparelho frio | 2,5 s | 58,3 | 60,0 | 58,8 | 58,9 | 29,2 |

Leitura: corrigido, o mínimo sem estúdio volta a 56–59 FPS. A diferença entre o aparelho aquecido por
rodadas seguidas (55,7–55,8) e frio (58,7–58,9) é de 3 a 4 FPS, o que confirma o que o mantenedor viu: a
temperatura do M35 tira uns 4 FPS. A física não esperou em nenhuma rodada (r de 0,69 a 0,77). Falta o
1% low (24–29 FPS) para os 60 estáveis.

