# TASK-SPIKE-005 · F2 do E2: cena de referência portátil com glb comprimidos, atlas dos números, HDRI e três câmeras fixas

Plano de referência: `docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md` (épico TASK-SPIKE-003). O plano da F2 abaixo foi aprovado no Portão 1 em 12/12/2026, junto com a Revisão 2 do épico. A Revisão 2 vale sobre o texto anterior: WebGPU primeiro, bolas por código e contratos neutros de engine.

<!-- mentor:plano:inicio -->

## Plano da F2 (aprovado no Portão 1, 12/12/2026)

### Direções do mantenedor
1. O recurso principal é o **WebGPU**; o WebGL2 só entra se o aparelho não tiver WebGPU.
2. As bolas são **texturizadas por código** a partir de cor e número, nunca com textura única por bola. Há modos futuros com até 100 bolas.
3. Unity, Unreal e Godot serão testados, **principalmente como jogo nativo no desktop e no Android**. O que puder ser reaproveitado entre engines tem de ser.

### O que a investigação encontrou
| Descoberta | Como foi verificada | O que muda |
|---|---|---|
| Os 10 MB do globo são quase só geometria: 216 mil triângulos em 72 malhas e nenhuma textura. O estúdio (1,3 MB) tem uma textura PNG de 243 KB | leitura do JSON interno dos `.glb` | A compressão de geometria (meshopt) é o que reduz o download; KTX2 quase não ganha |
| Com gzip, o globo já cai de 10 MB para 2,2 MB no download | `gzip -9` | A comparação de tamanho leva isso em conta |
| O Bevy 0.20 não lê meshopt, quantização nem KTX2 | tabela de suporte do `bevy_gltf-0.20.0` | Duas versões dos modelos: **universal** (Bevy, Unity, Unreal, Godot) e **web compacta** (Three.js, Babylon.js) |
| O acrílico é transparência comum (`BLEND`) com clearcoat, sem transmissão nem IOR | lista de materiais do `.glb` | O risco de paridade se reduz à ordem de desenho dos transparentes |
| Os números das bolas são 60 texturas de 512×256, uma por bola, mapeadas na `Sphere::uv(40, 24)` do Bevy (polos em ±Z) | `textura_bola` em `src/sorteio/mod.rs` | Substituídas por glifos SDF + shader no espaço do objeto |
| As luzes do palco são do Bevy: 4 holofotes, 3 luzes retangulares e 3 pontuais. O glTF não tem luz retangular | `montar_luzes_estudio` em `src/sorteio/graficos_ui.rs` | `cena.json` próprio, com luzes essenciais e efeitos separados |

### Bolas por código
Glifos SDF + shader (a técnica padrão para números e letras nítidos em qualquer tamanho):
- **uma textura pequena de glifos**, com os dígitos 0–9 e o traço, gerada das funções `dist_digito` do app;
- **um material e uma malha para todas as bolas**. Cada bola passa `(número, cor)`, e o shader acha a face do "dado" pela normal local e desenha o disco e os dígitos. Nada depende da costura da textura na esfera, e as 100 bolas podem sair numa só chamada de desenho;
- a paleta por final de número sai do `globo_stresa.json`, e as medidas do disco e dos dígitos vão para um contrato de dados;
- de 1 a 3 dígitos, cobrindo 01–60, 00–99 e 1–100.

### Portabilidade
| Peça | Forma portável |
|---|---|
| Física | O núcleo em Rust com ABI C (o mesmo da F1) compila para wasm, desktop e Android; o quadro de estado v1 é neutro de engine |
| Modelos | glTF 2.0 em duas versões: universal (canônica) e web compacta |
| Bolas | Contrato de bola v1 (JSON), glifos (PNG) e shader de referência em WGSL; os outros portam a partir dele, conferidos pelo oráculo |
| Cena | `cena.json` v1 em unidades SI e nos eixos do glTF, com as regras de conversão para Unity, Unreal e Godot; luzes essenciais (holofote, pontual e ambiente) separadas dos efeitos só do Bevy (luz retangular e névoa volumétrica) |

### O que a F2 entrega
Tudo em `.mentor-saidas/spikes/e2-plataforma-web/codigo/`:
1. `cena/package.json` + lock e `cena/preparar.mjs`: as duas versões do globo e do estúdio com o `@gltf-transform/cli` (versão exata), o validador da Khronos e os tamanhos bruto, gzip e brotli. Sem KTX2.
2. `cena/bola/`, ferramenta Rust:
   - recorta do `src/sorteio/mod.rs` as funções dos dígitos, sem copiar o código; se elas mudarem de lugar, a compilação falha com aviso;
   - gera `glifos_sdf.png` e `bola.json` (contrato v1);
   - gera o oráculo em CPU, que desenha as bolas pelo método novo e compara pixel a pixel com a `textura_bola` do app nas 60 bolas atuais, mais as imagens de referência de 1 a 100;
   - inclui o `bola.wgsl` (referência), validado pelo `naga`.
3. `web/cena/cena.json` v1: as 3 câmeras, as luzes (essenciais e efeitos), a luz ambiente, o pós-processamento, o mapa de animação (que peça cada campo do quadro move), `renderizacao: { primario: "webgpu", recuo: "webgl2" }` e as regras de conversão de eixos e unidades.
4. O relatório da F2 com os tamanhos, a tabela de suporte de extensões por engine e o resultado do oráculo.

### Critérios de aceite
1. As duas versões passam no validador da Khronos sem erros, com os tamanhos anotados.
2. O oráculo reproduz as 60 bolas do app: diferença média por pixel < 2/255, e as maiores só na borda dos dígitos.
3. `bola.wgsl` passa no `naga`; o contrato de bola cobre de 1 a 3 dígitos e a paleta.
4. O `cena.json` traz o que foi listado, com a linha de origem de cada valor.
5. Núcleo, app e assets sem mudança.
6. Validação manual: as duas versões do globo no visualizador da Khronos e a folha do oráculo com 100 bolas.

### Proporcionalidade
Pediram bolas por código e portabilidade. O plano propõe contrato, glifos, shader de referência e oráculo. O oráculo é o que permite conferir cada porte futuro (três engines web agora, Unity, Unreal e Godot depois) sem comparação visual feita à mão.

Fica de fora: trocar a textura das bolas do app desktop pelo shader novo. É mudança de produto e vira tarefa própria depois do E2.

### Ramo
`task/TASK-SPIKE-005`, a partir de `task/TASK-SPIKE-004`. A F1 ainda não entrou na `main`, e a F2 reusa o `servir.mjs` e as pastas de laboratório que a F1 cadastrou.

<!-- mentor:plano:fim -->

## A resposta
**Sim: a cena cabe em contratos neutros de engine, e as bolas saem por código sem perder o desenho do app.**

- **Modelos:** saem em duas versões, as duas válidas no validador da Khronos (0 erros e 0 avisos).
  - A **universal** é o `.glb` original; regravá-lo comprimia pior.
  - A **web compacta** usa meshopt + quantização: globo e estúdio caem de 1,61 MB para 0,87 MB em brotli.
  - O download total de assets fica em 0,90 MB (compacta) ou 1,64 MB (universal), contra o limite de 15 MB.
- **Bolas por código:**
  - glifos SDF de 12 KB e um shader de referência em WGSL, validado pelo `naga`;
  - com a distância exata, o algoritmo reproduz a `textura_bola` do app bit a bit;
  - com os glifos amostrados, a diferença média fica em 0,06/255, e as diferenças acima de 8 só aparecem na borda dos números;
  - cobre de 1 a 3 dígitos, e a folha do oráculo mostra de 00 a 100;
  - a memória de vídeo cai de cerca de 30 MB (60 texturas) para 49 KB.
- **Cena:** o `cena.json` v1 traz as 3 câmeras, as 10 luzes efetivas (essenciais, de área e de show), a luz ambiente, a exposição, o pós-processamento, os 15 papéis de material do tema escuro e o mapa de animação. Tudo nos eixos do glTF, com conversões para Unity, Unreal e Godot e a linha de origem de cada valor.
- **Lacuna:** `travas_abertas` não está no quadro de estado v1.

Relatório: `docs-mentor/rascunhos/analises/relatorios/2026-12-12--e2-f2-cena-de-referencia.md`.

## O que foi descartado
O spike é descartável: as ferramentas (`preparar.mjs`, `montar_cena.mjs` e `cena/bola`) e os arquivos gerados em `web/cena/` não entram no produto. O código das ferramentas fica versionado com `git add -f`, porque as F3 regeneram a cena com `npm run cena`. Os arquivos gerados ficam fora do git.

**Sobrevivem como conhecimento:**
- o **contrato de bola v1** (glifos SDF + shader no espaço do objeto), candidato a substituir as texturas de bola do app desktop numa tarefa de produto;
- o **contrato de cena v1**, base dos testes nativos em Unity, Unreal e Godot;
- a tabela de extensões que cada engine lê.

**Desvios do plano:**
- No lugar do `@gltf-transform/cli`, entraram as bibliotecas do mesmo projeto (`core`, `functions` e `extensions`), mais `meshoptimizer` e `gltf-validator`, em versão exata. O script precisa da API para conferir os nós animados e medir os tamanhos.
- A universal ficou sendo o arquivo original sem mudança, porque regravado ele comprimia pior.
- Entrou o `montar_cena.mjs`, que gera o `cena.json`, porque os valores efetivos e os derivados se calculam.
- O `bola.wgsl` é gerado a partir de `bola_corpo.wgsl` com as constantes do contrato.
- O tema escuro entrou no `cena.json`: o app recolore os materiais do `.glb` em tempo de execução, o que o plano não previa.

## A tarefa que isto destrava
`TASK-SPIKE-006`, `TASK-SPIKE-007` e `TASK-SPIKE-008` (F3a, F3b e F3c), que também dependem da F1, já concluída. Cada candidato:
- carrega a versão de modelo que a engine lê;
- aplica o `cena.json`;
- porta o `bola.wgsl` e confere o porte contra a `oraculo_folha.png`;
- mede os caminhos WebGPU e WebGL2.

## Desfecho e Validacao Real
**Validação manual:** o mantenedor abriu o globo no glTF Sample Viewer da Khronos e avaliou: *"a aparência é muito melhor que no Bevy"*. Os detalhes do modelo, antes confusos, ficaram visíveis, e o acrílico ficou mais nítido e visível. A clareza revelou pontos de material e de malha que pedem ajuste numa tarefa própria.

**Critérios de aceite:**
1. Universal e web compacta, do globo e do estúdio, com 0 erros e 0 avisos no validador. Tamanhos na seção 3 do relatório.
2. Oráculo: com a distância exata, diferença máxima 0 (bit a bit). Com glifos de 64 px, média de 0,056/255, p99 de 1, máxima de 54 e 0 valores acima de 8 fora da borda.
3. `bola.wgsl` válido no `naga`. O contrato cobre de 1 a 3 dígitos e a paleta por final.
4. O `cena.json` v1 traz as câmeras, as luzes (essenciais, de área e de show), a luz ambiente, a exposição, o pós-processamento, o tema, o mapa de animação, `webgpu` com recuo para `webgl2` e as conversões, cada valor com a linha de origem.
5. `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock` vazio.
6. Validação manual feita pelo mantenedor no visualizador da Khronos (acima).

**Armadilhas:**
- o brotli piora quando o `.glb` é regravado;
- as luzes e os materiais efetivos vêm do painel gráfico, não do spawn;
- a contagem de triângulos depois do `dedup` engana;
- no `png` 0.18, o nível máximo de compressão é `Compression::High`.

Detalhes na seção 7 do relatório.

**Gates:** os gates do produto não foram rodados: o diff em `crates/`, `src/`, `assets/`, `Cargo.toml` e `Cargo.lock` está vazio (critério 5). A ferramenta da bola compila à parte, em `target/lab-e2`.

```json mentor:memoria
{
  "resultado": "Cena de referencia portavel: glb universal (original) e web compacta (meshopt + quantizacao, 0,87 MB brotli), validos na Khronos; bola por glifos SDF + bola.wgsl (naga ok) reproduzindo a textura_bola do app (nivel 1 bit a bit, nivel 2 media 0,06/255); cena.json v1 com cameras, 10 luzes efetivas, tema escuro, exposicao, pos e mapa de animacao.",
  "aprendizados": [
    "Bevy 0.20 nao le EXT_meshopt_compression, KHR_mesh_quantization nem KHR_texture_basisu.",
    "Regravar um glb do Blender com glTF-Transform deixa o brotli maior (atributos intercalados): a versao sem compressao deve ser o original.",
    "As intensidades e cores de luz do spawn nao sao as efetivas: o painel grafico do app recolore luzes e materiais do glb no primeiro quadro.",
    "Depois do dedup, contar triangulos por malha subconta; conte pelos nos.",
    "Recortar as funcoes do app por marcadores no build.rs da ferramenta mantem uma fonte unica sem tocar o produto."
  ],
  "limites_conhecidos": [
    "travas_abertas fora do quadro de estado v1: as F3 deixam as travas paradas.",
    "Shader WGSL so validado pelo naga, sem rodar em GPU; o porte de cada F3 confere contra o oraculo.",
    "Tabela de extensoes das engines nativas e documental; conversao de luz de area para nits a conferir."
  ]
}
```
