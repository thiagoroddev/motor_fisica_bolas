# Relatório SPIKE · E2 F2 · Cena de referência portátil

- **Data:** 2026-12-12
- **Tarefa:** `TASK-SPIKE-005` (F2 do épico `TASK-SPIKE-003`, plano `docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md`, Revisão 2)
- **Código do experimento:** `.mentor-saidas/spikes/e2-plataforma-web/codigo/cena/`. O núcleo, o app e os assets não mudaram.
- **Saída gerada** (fora do git; refeita com `npm run cena` em `codigo/cena/`, em cerca de 1 min): `codigo/web/cena/`, mais as medidas em `saida/cena/`

---

## 1. Pergunta

Como entregar a mesma cena do sorteio a três engines web e, depois, a Unity, Unreal e Godot nativos, de modo que:
- cada engine leia o que consegue;
- o visual de referência não dependa de recurso exclusivo de uma engine;
- as bolas sejam desenhadas por código, para qualquer número e cor?

## 2. Resposta curta

1. **Modelos:** saem em duas versões, as duas válidas no validador da Khronos (0 erros e 0 avisos).
   - A **universal** é o próprio `.glb` do app, sem extensões de compressão: o Bevy 0.20 não lê meshopt, quantização nem KTX2.
   - A **web compacta** usa meshopt + quantização e cai de 1,61 MB para **0,87 MB** em brotli (globo + estúdio).
2. **Bolas:** são desenhadas por código, a partir de **glifos SDF** (uma textura de 12 KB com os dígitos) e de um **shader de referência em WGSL**, validado pelo `naga`.
   - O método reproduz a textura de cada bola do app com diferença média de **0,06/255**.
   - As diferenças maiores ficam só na borda dos números.
   - O método cobre de 1 a 3 dígitos (00–99 e 1–100).
3. **Cena:** o `cena.json` v1 traz:
   - as 3 câmeras;
   - as 10 luzes **efetivas** do app, separadas em essenciais, de área e de show;
   - a luz ambiente, a exposição e o pós-processamento;
   - as regras de material do tema escuro;
   - o mapa de animação peça a peça.
   
   Tudo em unidades do sistema internacional, nos eixos do glTF, com as regras de conversão para Unity, Unreal e Godot.
4. **Lacuna encontrada no quadro v1:** as **travas** dependem de `travas_abertas`, que o quadro de estado v1 não traz. As F3 deixam as travas paradas e registram isso.

## 3. Modelos

| Modelo | Versão | Bruto | gzip | brotli | Triângulos | Validador (erros/avisos) |
|---|---|---|---|---|---|---|
| globo | original = universal | 10 031,9 KiB | 2 351,6 KiB | 1 262,4 KiB | 216 238 | 0/0 |
| globo | web compacta | 2 309,4 KiB | 698,8 KiB | **551,5 KiB** | 216 238 | 0/0 |
| estúdio | original = universal | 1 322,1 KiB | 504,0 KiB | 349,5 KiB | 42 044 | 0/0 |
| estúdio | web compacta | 524,0 KiB | 332,1 KiB | **315,0 KiB** | 42 044 | 0/0 |
| luz ambiente (`.hdr` 512×256) | — | 512,1 KiB | — | 20,7 KiB | — | — |
| glifos (`glifos_sdf.png` 256×192) | — | 11,7 KiB | — | — | — | — |

**Download de assets em brotli** (o `.wasm` da física, de 116 KiB, é da F1):
- **web compacta:** cerca de **0,90 MB**;
- **universal:** cerca de **1,64 MB**.

Os dois ficam muito abaixo do limite eliminatório de 15 MB.

**Por que a universal é o arquivo original sem mudança:** regravado pela glTF-Transform (`dedup` e `prune`), o `.glb` fica menor em bytes brutos mas **maior** em brotli, 1 526 contra 1 262 KiB no globo. A ferramenta grava os atributos intercalados por vértice, e isso comprime pior que os blocos separados que o Blender exporta.

**O que cada engine lê** (pela documentação de cada uma; o Bevy foi conferido no código-fonte):

| Extensão | Bevy 0.20 | Three.js | Babylon.js | Godot 4 | Unity (glTFast) | Unreal (Interchange) |
|---|---|---|---|---|---|---|
| `EXT_meshopt_compression` | não (conferido) | sim | sim | a conferir | sim (com pacote) | a conferir |
| `KHR_mesh_quantization` | não (conferido) | sim | sim | a conferir | sim | a conferir |
| `KHR_materials_clearcoat` | sim | sim | sim | a conferir | sim | a conferir |
| `KHR_materials_emissive_strength` | sim | sim | sim | a conferir | sim | a conferir |

Para as nativas, a versão universal é a escolha segura.

## 4. Bolas por código

**Método:** glifos SDF, isto é, campo de distância (Green, Valve, 2007), mais um shader no espaço do objeto (o padrão `bevy-procedural-shaders`).
- Cada bola recebe só `(número, cor)`.
- O shader acha a face do "dado" pela normal local e desenha o disco, os dígitos e o traço.
- Não há textura por bola nem dependência da costura da textura na esfera.
- Todas as bolas usam um material e uma malha, então dá para instanciar.

**Arquivos em `web/cena/bola/`:**
- `glifos_sdf.png`: 10 dígitos numa grade de 4×3 com células de 64 px, em cinza linear 8 bits, gerados a partir de `dist_digito` do app;
- `bola.json` (contrato de bola v1), com:
  - as faces, o disco e a tinta;
  - os leiautes de 1 a 3 dígitos, com a regra "7 vira 07; 100 tem 3 dígitos";
  - a paleta por final de número;
  - o raio da bola, lido do núcleo;
  - o material, com o equivalente em glTF da `reflectance` 0,22 do Bevy (`ior` ≈ 1,193);
- `bola.wgsl`: shader de referência gerado com as constantes do contrato e validado pelo `naga`. Usa `textureSampleLevel` e calcula o `fwidth` em fluxo uniforme. A suavização é a do app, alargada para o tamanho do pixel quando a bola aparece pequena na tela;
- `oraculo_folha.png`: as bolas 00 e de 1 a 100 vistas de frente, para comparar visualmente cada porte do shader.

**Fonte única:** a ferramenta `cena/bola` **recorta** as funções dos dígitos de `src/sorteio/mod.rs` no momento da compilação, sem copiar código. Se os marcadores do recorte sumirem, a compilação falha com aviso.

**Conferência contra o app** (as 60 bolas, 512×256 pixels e 3 canais, 23,6 milhões de valores):

| Nível | O que compara | Diferença média (de 255) | p99 | Máxima | Valores acima de 8 | Acima de 8 fora da borda |
|---|---|---|---|---|---|---|
| 1 | algoritmo generalizado, com a distância exata | **0** | 0 | 0 | 0 | 0 |
| 2 | glifos de 64 px, como o shader faz | **0,056** | 1 | 54 | 12 600 | **0** |
| 2 | glifos de 128 px | 0,034 | 1 | 54 | 3 201 | 0 |

- **Nível 1:** prova que o contrato descreve exatamente o desenho do app.
- **Nível 2:** mede o que a amostragem dos glifos introduz.
  - Os valores acima de 8 ficam todos na faixa de suavização da tinta, com 1 unidade de folga.
  - O máximo de 54 não cai com a resolução. É provável que venha de cantos agudos, onde a interpolação bilinear de um campo de distância arredonda a quina.
  - Os **64 px** bastam, e a textura fica com 12 KB.

**Memória de vídeo:** 49 KB de glifos, contra cerca de 30 MB das 60 texturas de 512×256 do app (50 MB com 100 bolas).

## 5. Contrato de cena v1 (`web/cena/cena.json`)

O arquivo é gerado por `cena/montar_cena.mjs`. Cada valor vem com a linha de origem no código. Os valores derivados (posição das câmeras pela órbita, direção das luzes, origem dos feixes, conversões, pino e pistão) são **calculados**, não digitados.

- **Renderização:** `primario: webgpu`, `recuo: webgl2`, com a regra de detecção.
- **Câmeras** (FOV vertical de 45°):

  | Câmera | Posição | Alvo |
  |---|---|---|
  | `plano_aberto` | (−0,734; 1,195; 2,060) | (0; 0,98; 0,05) |
  | `close_catraca` | (0,716; 0,843; 0,205) | (0; 0,80; 0,14) |
  | `frontal` | (0; 1,134; 2,148) | (0; 1,05; 0,05) |

- **Luzes efetivas:** o painel gráfico do app **sobrescreve** as intensidades e as cores do spawn conforme o tema. O JSON traz o valor efetivo do tema escuro padrão.
  - **Essenciais:** 2 holofotes, a principal (key) e o contraluz (rim).
  - **De área:** 3 retangulares. Onde a engine não tiver luz de área, viram spot com o mesmo fluxo.
  - **De show:** 2 feixes e 3 pontuais, que o app apaga quando a neblina está desligada.
  - **Neblina volumetrica:** existe só no Bevy.
- **Unidades:**
  - o Bevy usa lúmens; spot e pontual em candela = lúmens / 4π;
  - área em nits = lúmens / (π · área), a conferir na F3;
  - exposição EV100 9,7, ou seja, fator 0,001002;
  - **o emissivo não sofre a exposição no Bevy**.
- **Tema escuro:**
  - 15 papéis de material, classificados pelo nome do nó, com a cor, a rugosidade, o metálico, o clearcoat e o emissivo efetivos;
  - o app recolore os materiais do `.glb` em tempo de execução. Por isso o `.glb` sozinho **não** reproduz o visual do app, e cada engine aplica estas regras.
- **Mapa de animação:**
  - a roda e o agitador giram em Z;
  - a catraca gira em X;
  - o pino e o pistão seguem fórmulas com as constantes lidas do `.glb`;
  - as bolas vêm do quadro;
  - os códigos de estado são os da F1.
- **Conversões:**
  - **Godot:** sem conversão;
  - **Unity:** a mesma do importador, aplicada ao quadro da física (o glTFast inverte X);
  - **Unreal:** a mesma do Interchange.

## 6. Achados para as F3 e para depois

- **Lacuna do quadro v1:** `travas_abertas`, que move as travas em 38 mm, não está no quadro. A `abertura_gaveta` está no quadro, mas não move nenhuma peça no app.
- **Bevy no navegador:** precisa da versão universal (1,64 MB em brotli). É provável que precise também de dois `.wasm` (WebGPU e WebGL2), o que a F3a confirma.
- **Mapeamento da luz ambiente:** o app converte o equirretangular com `u = atan2(x, z)`. O mapa pode precisar de giro em cada engine, e as F3 conferem pela câmera frontal.
- **Validação no visualizador da Khronos:** o mantenedor achou a aparência do globo *"muito melhor que no Bevy"*. Os detalhes do modelo ficaram visíveis e o acrílico ficou mais nítido. Ainda é hipótese de onde vem a diferença:
  - o visualizador usa a própria luz ambiente neutra, sem neblina, sem bloom e sem a recoloração do tema escuro;
  - no app, o acrílico da câmara recebe `clearcoat` 0,18 e `reflectance` 0,16 por cima do `.glb`.
  
  É evidência para o veredito de beleza da F4. Os ajustes de material e de malha que a clareza revelou viram a `TASK-RF-056`, que espera a escolha de engine (F4).
- **Fora do E2:** a textura de bolas do app desktop pode trocar pelo shader novo. Seriam cerca de 30 MB de memória de vídeo a menos, mas é tarefa de produto.

## 7. Armadilhas encontradas

- **Contar triângulos por malha engana depois do `dedup`:** nós repetidos passam a compartilhar a mesma malha. A contagem certa percorre os nós.
- **Gravar o `.glb` de novo aumenta o arquivo comprimido** (seção 3).
- **Intensidades de spawn não são as efetivas:** `aplicar_config_grafica` reescreve luzes e materiais no primeiro quadro.
- **`png` 0.18:** o nível de compressão máximo é `Compression::High`; não existe mais `Best`.

## 8. Limites

- A tabela de extensões das engines nativas é documental. Só o Bevy foi conferido no código.
- O oráculo confere o **algoritmo**. O shader WGSL só foi validado pelo `naga`, sem rodar numa GPU. Cada F3 confere o porte rodando, contra a folha do oráculo.
- A paridade de material na Khronos vale para os materiais do `.glb`. O tema escuro é aplicado por cada engine.
