# TASK-SPIKE-003 · E2 · Teste da plataforma web: física no navegador e escolha entre Bevy web, Babylon.js e Three.js

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-12-12--e2-teste-da-plataforma-web.md
<!-- mentor:plano:inicio sha256="c78f8a4833f9b69eba22134d11c4dbf339ff1c01c0564252bb91095b88932694" -->

# Épico E2 · Teste da plataforma web (SPIKE): física no navegador e escolha da engine

- **Data:** 2026-12-12
- **Status:** aprovado no Portão 1 em 12/12/2026, com Three.js como terceiro candidato. Tarefas na seção Destino.
- **Roteiro:** `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (E2, fase 1, depois do E1)
- **Depende de:** E1, concluído em 10/12/2026 (TASK-REF-002 a TASK-TEST-002) e revisado na RG-002
- **Insumos:** `docs-mentor/rascunhos/ideias/2026-12-05--comparar-engines-e-levar-jogo-de-pc-para-web.md`; seção 3 de `docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`; seção 6 de `docs-mentor/rascunhos/planejamentos/2026-12-05--sorteio-online-justo-verificavel.md`

---

## 1. Problema de fundo

O E6 (produto web) e o E7 (estúdio em primeira pessoa) precisam de uma plataforma definitiva. Escolhida depois, ela obrigaria a construir duas vezes: sandbox e estúdio no Bevy, e de novo numa engine web. O E2 responde a duas perguntas antes de qualquer linha do produto web:

1. **A física cabe no navegador?** O sorteio roda o núcleo a 960 Hz efetivos com 60 bolas. O resultado tem de ser **o mesmo em todo aparelho** (ADR-008), então não dá para baixar a fidelidade num celular fraco. A pergunta é se o aparelho calcula mais rápido que o tempo real e, se não, qual estratégia de exibição serve.
2. **Qual engine desenha a cena?** Bevy web × Babylon.js × Three.js (o roteiro tinha PlayCanvas; trocado no Portão 1), com a mesma cena, as mesmas câmeras e a mesma física, comparando download, tempo até o primeiro quadro, FPS num celular intermediário e num notebook, e a beleza julgada pelo mantenedor.

**Nome canônico:** *technology spike* com *benchmark harness* comum. Os candidatos são *thin renderers* sobre um mesmo *simulation worker*: a física é calculada uma vez, fora da engine, e cada engine só desenha o estado. É assim que a comparação fica justa e barata: a física não é portada três vezes.

## 2. O que a investigação encontrou (12/12/2026)

| Fato | Evidência | Consequência para o E2 |
|---|---|---|
| Um sorteio completo dura **67–69 s simulados** e custa **23 s de CPU no nativo** (`--release`, x86_64): razão custo/tempo simulado **0,34** | medição fora do repositório com o núcleo atual, sementes 1, 2 e 7 (64–67 mil subpassos) | Bate com o benchmark do app (0,333–0,358). Serve de régua para o wasm |
| No wasm32 (Node 26, V8) o mesmo sorteio custa **cerca de 28 s**: razão ≈ **0,42**, ou ~1,2× o nativo | narrativa da TASK-TEST-002 | Num notebook, a física num Worker usa ~40% de um núcleo. Num celular 3× mais lento, passaria de 1,0: a física não acompanharia o tempo real |
| O determinismo entre alvos está provado **só no V8** (Node) | gate `determinismo` | Firefox (SpiderMonkey) e Safari (JavaScriptCore) não foram conferidos. O wasm tem semântica de ponto flutuante determinística, exceto os bits de NaN, e a `libm` é pura. O risco é baixo, mas não está provado |
| O crate `determinismo` já mostra o padrão de fronteira: `cdylib` com exportações C cruas, **sem `wasm-bindgen`** | `crates/determinismo/src/lib.rs` | O Worker de física pode seguir o mesmo padrão: um `.wasm` puro e um `Float64Array` sobre a memória dele. Isso não traz dependência nova e serve a qualquer engine |
| O estado que a tela precisa já é público no `Globe` | `angulo_roda`, `angulo_agitador`, `angulo_catraca`, `abertura_da_gaveta`, `deslocamento_pino_trava`, `estado`, `numeros_sorteados` e `scene` (posições e giros) | O quadro de estado tem cerca de 430 `f64` (~3,4 KB). A 60 quadros/s são ~200 KB/s entre o Worker e a página: trivial |
| O app desktop não compila para a web como está | `Cargo.toml` da raiz: `mujoco-rs`, `ureq` e `getrandom` sem backend web | O candidato Bevy é um binário mínimo novo, só com a cena do sorteio. Não é o `sala_bolas` |
| Assets da cena: **17 MB** em `assets/sorteio`. Só o `globo_stresa_th.glb` tem **10,3 MB** | `ls -la assets/sorteio` | Sem compressão (meshopt/Draco e KTX2), o download inicial fica pesado no celular. O Cloudflare Pages limita cada arquivo a 25 MiB |
| Ferramentas presentes: alvo `wasm32-unknown-unknown`, `wasm-bindgen` 0.2.100, Node 26 e `npx`. Ausentes: `wasm-opt`, `trunk` e `gltf-transform` | `rustup target list --installed`; `command -v` | `gltf-transform` e `binaryen` rodam por `npx` sem instalação global. O `wasm-bindgen-cli` tem de casar com a versão do lock do candidato Bevy |
| Os números das bolas são gerados em tempo de execução, em Rust (SDF numa textura de 512×384) | seção 2 do rascunho de 01/12 (`af52b75`) | Para as engines JS, o atlas dos números é exportado uma vez como PNG na cena de referência |

## 3. Direção proposta

- **Um Worker de física, comum a todos os candidatos.** O núcleo `nucleo_bolas` compilado para wasm32 num `cdylib` de laboratório, com exportações C: `criar`, `avancar`, ponteiro e tamanho do quadro, e autoteste com `referencia::CASOS`. Um `fisica.worker.js` calcula à frente da exibição e mede o próprio custo. O núcleo não muda (DIR-ADR-008-01).
- **Um contrato de quadro de estado** (layout fixo de `f64`, documentado), que os três candidatos consomem igual.
- **Uma cena de referência portátil:** os mesmos `.glb` comprimidos, o atlas dos números, o HDRI, três câmeras fixas (plano aberto, close na catraca e placar) e o mesmo roteiro de 70 s (a semente 1 completa).
- **Três candidatos finos,** cada um com o mesmo limite de tempo e a mesma lista de conferência; cada um só carrega a cena e desenha os quadros.
- **Decisão registrada:** uma ADR com a tabela de medidas, as capturas lado a lado e o veredito de beleza do mantenedor. A plataforma vencedora ganha o padrão de stack dela.

**Estratégia de exibição da física,** decidida pela medição da F1, com a razão `r` = custo ÷ tempo simulado no aparelho:

| `r` medido | Estratégia | Custo para quem assiste |
|---|---|---|
| `r ≤ 0,7` | Tempo real: o Worker calcula alguns segundos à frente | Nenhum |
| `0,7 < r ≤ 1,5` | Pré-rolagem: o Worker começa antes e a exibição espera `(r − 1)·T` mais uma folga | Espera de 0 a ~35 s antes da largada |
| `r > 1,5` | Trajetória pronta: um servidor (E9) ou arquivo envia os quadros, e o aparelho só confere depois, se quiser | O sandbox com variável livre não cabe nesse aparelho |

## 4. Alternativas profissionais consideradas

| Alternativa | Por que não (ou por que sim) |
|---|---|
| **Portar a física para cada engine** (Havok no Babylon, Ammo no PlayCanvas, Rapier no Bevy) | Quebra o determinismo entre aparelhos (ADR-008) e o sorteio verificável do E9. Fora de questão |
| **Física na thread principal**, dentro de cada engine | Mistura o custo da física com o da renderização e trava a interface nos picos da fase lenta. O Worker separa os dois, como a seção 3 do rascunho de 01/12 pedia (CPU × GPU) |
| **Física em vários Workers** (ilhas em paralelo) | Um sorteio é sequencial e a ordem de soma muda bits. Paralelizar exige uma prova de determinismo nova. Fica fora; o que é viável em paralelo são vários globos, um por Worker |
| **`wasm-bindgen` no Worker de física** | Funciona, mas traz dependência e cola JS gerada. As exportações C do crate `determinismo` bastam para números e um ponteiro. O E9 pode adotá-lo para a API pública |
| **Three.js** no lugar de PlayCanvas | É o ecossistema web 3D mais usado (MIT), com glTF e extensões KHR maduras, renderizador WebGPU e React Three Fiber para a interface do E6. É renderizador, não engine: cena, entrada e áudio ficam por conta do projeto. **Escolhido no Portão 1** |
| **PlayCanvas** (motor MIT), candidato original do roteiro | Saiu no Portão 1. Motor leve e rápido, com WebGPU. A força dele é o editor na nuvem (serviço proprietário, projeto no servidor deles); usado só o motor, perde essa vantagem e fica com um ecossistema menor que o do Three.js |
| **Godot 4 (exportação web)** | No navegador roda em WebGL2 e liga o núcleo Rust por GDExtension, com um wasm a mais. Não entra |
| **Unity Web / Unreal** | Proprietárias. O Unity Web carrega um runtime pesado e o Unreal não exporta mais para a web. Não entram |
| **Só Bevy web, sem comparar** | É o caminho mais curto para quem já escreve Rust. Mas o roteiro pôs o E2 justamente para não descobrir no E6 que o Bevy web é pesado demais (binário de dezenas de MB, uma thread só, WebGL2 sem transmissão). O Bevy fica como candidato e a medição decide |

## 5. Contratos comuns do épico

- **O núcleo e o app não mudam.** Todo o código do E2 vive em `.mentor-saidas/spikes/e2-plataforma-web/codigo/**`; os relatórios ficam em `docs-mentor/rascunhos/analises/relatorios/`. A conferência é `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock`, que fica vazio ao fim de cada fatia.
- **Quadro de estado v1** (`f64`, little-endian, layout fixo):
  - `[0]` tempo simulado
  - `[1]` código do `EstadoSorteio`
  - `[2..=6]` ângulo da roda, ângulo do agitador, ângulo da catraca, abertura da gaveta, deslocamento do pino
  - `[7]` quantidade de sorteadas
  - `[8..=13]` números sorteados (0 = vazio)
  - `[14..]` 60 × (`px, py, pz, qx, qy, qz, qw`), em metros e no sistema do núcleo
  
  A F1 congela o layout; as fatias seguintes só leem.
- **Roteiro de medida:** a semente 1, sem clima, do soltar das bolas até a 6ª captura, com as três câmeras, rodado 3 vezes em cada aparelho.
- **Medidas** (iguais para todo candidato):
  - download comprimido (brotli), separado em código e assets;
  - tempo até o primeiro quadro (rede local e 4G simulado no DevTools);
  - FPS médio, 1% low e pior quadro em cada câmera;
  - razão `r` da física;
  - memória do aparelho;
  - WebGPU e o recuo para WebGL2.
- **Aparelhos:** o notebook do mantenedor e um celular intermediário (seção 11, item 2), servidos pela rede local. O roteiro de 70 s roda 3 vezes seguidas para pegar o aquecimento do aparelho.
- **Limite de tempo por candidato** (seção 11, item 4): o mesmo para os três. O que não fica pronto no prazo entra na tabela como "não alcançado", e não ganha prazo a mais.

## 6. Fatias (planejamento em ondas)

| Fatia | Resultado observável | Depende de | Tamanho H/IA | Complexidade (dimensão dominante) |
|---|---|---|---|---|
| **F1 · Física no navegador** | `.wasm` do núcleo com o quadro v1; Worker que calcula à frente; página de medida sem engine; digest de referência igual no Chrome e no Firefox (e no Safari, se houver aparelho); razão `r` no notebook e no celular, por fase do sorteio; estratégia de exibição recomendada | — | M/M | Alta (incerteza) |
| **F2 · Cena de referência portátil** | `.glb` comprimidos (meshopt + KTX2) com o tamanho antes e depois; atlas PNG dos números; HDRI; três câmeras e luzes em JSON; paridade de material conferida no visualizador glTF de referência (Khronos) | — | M/M | Moderada (acoplamento) |
| **F3a · Candidato Bevy web** | binário Bevy 0.20 mínimo, WebGPU com recuo para WebGL2, lendo o Worker da F1; medidas do contrato | F1, F2 | M/G | Alta (incerteza) |
| **F3b · Candidato Babylon.js** | mesma cena e mesmas medidas | F1, F2 | M/M | Moderada (incerteza) |
| **F3c · Candidato Three.js** | mesma cena e mesmas medidas | F1, F2 | M/M | Moderada (incerteza) |
| **F4 · Comparação e decisão** | relatório com a tabela de medidas e as capturas lado a lado; veredito de beleza do mantenedor; ADR-010 da plataforma web; padrão de stack da vencedora; roteiro (E6/E7) atualizado | F3a, F3b, F3c | P/M | Moderada (validação discriminatória) |

**Paralelismo:** F1 e F2 são independentes, com pastas e arquivos disjuntos, e podem correr juntas. F3a, F3b e F3c, cada uma em `codigo/<candidato>/`, também podem correr em paralelo depois de F1 e F2. A F4 junta tudo.

**Parada antecipada:** se a F1 der `r > 1,5` no celular intermediário, o épico volta ao mantenedor antes das F3. O sandbox no celular deixaria de caber, e isso muda o E6 independentemente da engine.

### F1 · Detalhe (próxima onda)

**Laboratório.** O `.gitignore` e o `contexto.json` ganham a entrada nova, ao lado da que já existe:
- `.gitignore`: `/.mentor-saidas/spikes/e2-plataforma-web/saida/`;
- `contexto.json`, em `laboratorio.caminhos`: `.mentor-saidas/spikes/e2-plataforma-web/codigo/**`;
- `contexto.json`, em `laboratorio.saidas`: `.mentor-saidas/spikes/e2-plataforma-web/saida/**`.

**Arquivos** (todos novos e todos no laboratório):

- **`codigo/fisica_web/Cargo.toml`:** um `cdylib` fora do workspace (`[workspace]` vazio); dependência só de `nucleo_bolas = { path = "../../../../../crates/nucleo_bolas" }`; perfil `release` com `opt-level = 3` e `lto = true`; build com `--target-dir` no `target/` da raiz (ADR-007).
- **`codigo/fisica_web/src/lib.rs`:** exportações C no padrão de `crates/determinismo/src/lib.rs`:
  - `criar(semente: u64)` monta um `Globe` com `novo_sorteio(config, true)`;
  - `avancar(subpassos: u32) -> u32` devolve 1 quando o ciclo conclui;
  - `quadro_ptr() -> *const f64` e `quadro_len() -> u32` (o quadro v1 é escrito ao fim de `avancar`);
  - `referencia_quantos()` e `referencia_calcular(i) -> u64`, para o autoteste.
  
  Um único globo por instância. Sem `std::time` e sem alocação por chamada.
- **`codigo/web/fisica.worker.js`:**
  - carrega o `.wasm` e calcula em blocos de 240 subpassos (0,25 s simulado);
  - mede cada bloco com `performance.now()`;
  - guarda os quadros num anel e manda à página o quadro pedido mais as estatísticas (razão por bloco, pior bloco, fase atual).
- **`codigo/web/medir.html` e `codigo/web/medir.js`:** página sem engine, que mostra:
  - aparelho (`navigator.userAgent`, `hardwareConcurrency` e `deviceMemory` quando houver);
  - tamanho do `.wasm`;
  - `r` ao vivo e por fase (soltura, mistura, fase lenta, capturas);
  - os 6 números ao fim;
  - tempo do quadro da thread principal enquanto a física corre;
  
  e tem um botão "autoteste", que roda 2 casos de referência e compara com `CASOS`. A página exporta um JSON de medida para `saida/`.
- **`codigo/construir.mjs`:**
  - `cargo build --release --target wasm32-unknown-unknown`;
  - copia o `.wasm` para `codigo/web/`;
  - imprime os tamanhos bruto, gzip e brotli (`node:zlib`).
- **`codigo/servir.mjs`:** servidor estático com `node:http` em `0.0.0.0`, para o celular abrir pelo IP da rede local, com `Content-Type: application/wasm`. Sem dependência nova.
- **`docs-mentor/rascunhos/analises/relatorios/2026-12-XX--e2-f1-fisica-no-navegador.md`:** relatório com a tabela por aparelho e navegador e a estratégia recomendada. A saída da fatia é do tipo `relatorio`, nunca importável.

**Critérios de aceite da F1:**

1. O autoteste dá o digest igual ao de `referencia::CASOS` em pelo menos 2 casos, no Chrome e no Firefox do notebook e no navegador do celular. A captura da tela vai para o relatório.
2. A semente 1 sorteia na página os mesmos 6 números que `determinismo_nativo` e o `--sorteio` do app dão para ela.
3. O `r` medido (médio e pior bloco de 1 s), por fase, no notebook e no celular, em 3 rodadas seguidas.
4. A thread principal segue fluida enquanto a física corre: o tempo do quadro fica em 16,7 ms ou menos no notebook.
5. Os tamanhos do `.wasm` (bruto, gzip e brotli) estão anotados.
6. `git diff --stat main -- crates/ src/ assets/ Cargo.toml Cargo.lock` sai vazio.
7. O relatório recomenda uma das três estratégias da seção 3, com os números que a sustentam.

## 7. Avaliação

- **Planejamento:** M, complexidade Alta. A dimensão dominante é a **incerteza** (aparelhos, navegadores e engines não medidos). Perfil geral de alta capacidade, effort alto.
- **Execução:**

| Fatia | Complexidade | Dimensão dominante | Perfil | Effort |
|---|---|---|---|---|
| F1 | Alta | incerteza (custo no celular e determinismo fora do V8) | geral de alta capacidade | alto |
| F2 | Moderada | acoplamento (paridade de material entre engines) | geral | médio |
| F3a | Alta | incerteza (tamanho do wasm, WebGPU × WebGL2, ligação com o Worker por `web-sys`) | geral de alta capacidade | alto |
| F3b, F3c | Moderada | incerteza (API nova para o projeto) | geral | médio |
| F4 | Moderada | validação discriminatória (beleza é subjetiva; as medidas precisam ser iguais) | geral | médio |

- **Épico inteiro:** G/G em seis fatias, nenhuma XG. A divisão já está feita.

## 8. Decisões aplicáveis

| Diretriz | Como o E2 cumpre |
|---|---|
| DIR-ADR-008-01 (núcleo sem dependência de plataforma) | O núcleo não muda. A fronteira wasm vive fora dele, no laboratório, como no crate `determinismo` |
| DIR-ADR-008-02 (transcendentais só pela `libm`) | O `cdylib` só copia o estado, sem matemática própria. O autoteste confere o digest em cada navegador |
| DIR-ADR-003-01, 005-01 e 006-01 (contato e fronteiras no solver próprio) | Nenhum candidato usa a física da engine; todos só desenham o quadro |
| ADR-007 (build na pasta `target/` do projeto) | Os crates do laboratório compilam com `--target-dir` no `target/` da raiz |
| Decisão do Bevy 0.20.0 estável (21/10/2026) | O candidato Bevy usa a mesma versão do app |
| DIR-ADR-009-01 a 05 (documentação) | Nada muda no README nem nas fichas durante o spike. A F4 atualiza o roteiro e cria a ADR-010 |
| Decisão "sorteio oficial × sandbox" (09/12/2026) | O roteiro de medida usa a rpm padrão do `globo_stresa.json`, sem variável livre |

## 9. Reuso e habilidades

- **Reuso:**
  - `nucleo_bolas` inteiro: `Globe`, `referencia::CASOS` e `rodar`;
  - o padrão de exportação C e o script Node de `crates/determinismo` e `ferramentas/determinismo/comparar_alvos.mjs`;
  - os assets de `assets/sorteio/` (só lidos; as versões comprimidas ficam no laboratório);
  - `ferramentas/blender/` para reexportar, se a compressão pedir;
  - as medidas do painel `[F9]` como referência do desktop.
- **Novos:**
  - o `cdylib` `fisica_web` e as páginas, no laboratório, descartáveis;
  - o contrato do quadro v1, que fica documentado no relatório porque o E6 vai precisar dele;
  - a ADR-010 e o padrão de stack da plataforma vencedora, na F4.
- **Habilidades:**
  - **Planejamento:** `planejamento`.
  - **Execução:**
    - `spike-e-investigacao`: roteiro de SPIKE e reprodução mínima;
    - `pesquisa-tecnica-de-jogos`: comparação rastreável entre engines;
    - `physics-test-validator`: autoteste de determinismo por navegador;
    - `bevy-procedural-shaders`, na F3a: os números SDF das bolas;
    - `observabilidade-logs`: as medidas exportadas em JSON.
- **Lacuna declarada:** não há padrão de stack para Babylon.js, PlayCanvas, Three.js nem para o ferramental web (`gltf-transform`, `wasm-bindgen`). Criar padrão para os candidatos perdedores seria trabalho jogado fora. A proposta é criar o padrão só da vencedora, na F4. O código do spike segue a documentação oficial da versão estável atual, anotada no relatório.

## 10. Riscos

- **O celular não acompanha a física** (`r > 1`): é o risco que mais muda o produto. A F1 mede isso primeiro, com parada antecipada.
- **Determinismo fora do V8 não provado:** o autoteste da F1, em Firefox e Safari, cobre o caso.
- **Comparação injusta:** um candidato pode ganhar só por ter recebido mais tempo ou por ser a engine que o executor conhece melhor. As mitigações são a mesma cena, as mesmas câmeras, a mesma lista de medidas e o mesmo limite de tempo por candidato.
- **Paridade de material:** o acrílico (transmissão, clearcoat, IOR 1,49) é tratado de forma diferente em cada engine, e no WebGL2 a transmissão pode não existir. A F2 fixa a referência no visualizador da Khronos, e cada candidato registra o que não conseguiu reproduzir.
- **Tamanho do Bevy web:** o binário costuma ter dezenas de MB antes da compressão, e o `wasm-bindgen-cli` (0.2.100 instalado) tem de casar com o lock do candidato. A F3a mede e anota.
- **Celular esquenta:** são 3 rodadas seguidas do roteiro de 70 s e vale a pior.
- **Licenças:** Bevy (MIT/Apache-2.0), Babylon.js (Apache-2.0), PlayCanvas (MIT) e Three.js (MIT) servem. Assets de terceiros não entram; a cena é a do projeto.
- **Vazamento do laboratório:** os assets comprimidos e o `.wasm` ficam no laboratório. O `git diff` do contrato 5.1 confere ao fim de cada fatia.

**Varredura do §6 do núcleo:**
1. Segurança: nada encontrado. O servidor da F1 é local, estático e só de leitura.
2. Dado pessoal: nada encontrado. As medidas guardam o modelo do aparelho, sem identificador.
3. Desempenho: é o próprio objeto do E2.
4. Requisito: nada encontrado.
5. Gate: nada encontrado. Um aviso que já existia: o `doctor` acusa `.mentor-saidas/spikes/futebol-controle-focado/saida/**` com arquivo rastreado pelo git. Fica fora deste épico e já foi reportado ao mantenedor.

**Proporcionalidade:** o roteiro pediu um teste de plataforma com três engines e quatro medidas. A proposta são seis fatias e uma única física no Worker. O tamanho é o do pedido porque o Worker comum evita portar a física três vezes, e cada candidato fica fino. O que cresce além do roteiro é explícito:
- o autoteste de determinismo por navegador, porque o E1 só provou o V8;
- a estratégia de exibição por `r`, porque o celular pode não acompanhar;
- a ADR-010 e o padrão de stack, porque a escolha é arquitetural.

**Dependências novas:** nenhuma no produto. No laboratório:
- os pacotes npm da engine de cada candidato;
- `@gltf-transform/cli` e `binaryen` por `npx`;
- `wasm-bindgen` (já instalado) na F3a.

## 11. Decisões do Portão 1 (12/12/2026)

1. **Terceiro candidato: Three.js**, no lugar do PlayCanvas do roteiro.
2. **Aparelhos:** decididos depois da aprovação; ver a Revisão 1, no fim do documento.
3. **Critérios eliminatórios:** aprovados como propostos:
   - download inicial de até 15 MB brotli (código + assets);
   - primeiro quadro em até 5 s no notebook e até 10 s no celular em 4G simulado;
   - pelo menos 60 FPS no notebook e 30 FPS no celular no plano aberto;
   - funcionar no recuo para WebGL2, mesmo que com menos efeitos.
   
   Quem passa nos eliminatórios é comparado em beleza (mantenedor) e ergonomia de desenvolvimento.
4. **Limite de tempo por candidato:** aprovado como proposto. São 1 sessão de trabalho para a cena e as câmeras e meia sessão para as medidas, igual para os três.
5. **Local do laboratório:** `.mentor-saidas/spikes/e2-plataforma-web/`.

## Destino

Aprovado em 12/12/2026, com Three.js como terceiro candidato. O épico é a **TASK-SPIKE-003** (Strict), com uma fatia por linha da seção 6, todas na reserva:

| Fatia | Tarefa | Cerimônia | Esforço H/IA | Depende de |
|---|---|---|---|---|
| F1 · Física no navegador | TASK-SPIKE-004 | Standard | M/M | — |
| F2 · Cena de referência portátil | TASK-SPIKE-005 | Standard | M/M | — |
| F3a · Candidato Bevy web | TASK-SPIKE-006 | Standard | M/G | F1, F2 |
| F3b · Candidato Babylon.js | TASK-SPIKE-007 | Standard | M/M | F1, F2 |
| F3c · Candidato Three.js | TASK-SPIKE-008 | Standard | M/M | F1, F2 |
| F4 · Comparação e decisão | TASK-SPIKE-009 | Strict | P/M | F3a, F3b, F3c |

A F1 entra no ciclo com o plano da seção 6. As F2 a F4 são refinadas antes de cada uma entrar.

## Revisão 1 · 12/12/2026 (aparelhos e peso do celular)

O mantenedor informou o celular, um **Samsung Galaxy M35**, e decidiu: *rodar no celular é só um teste, não é prioridade*. A máquina de medida principal foi identificada como um **desktop**, não um notebook: Intel Core i5-10400F (6 núcleos, 12 threads), 14 GB de RAM, Radeon RX 6600, Linux. Não há aparelho Apple.

| Item | Plano aprovado | O que mudou | Motivo |
|---|---|---|---|
| Aparelho principal | "notebook do mantenedor" | O desktop acima, com Chrome e Firefox. Todo "notebook" das seções 1 a 11 passa a ser esse desktop | Foi a máquina disponível. Um notebook intermediário não é medido; o relatório da F4 anota esse limite |
| Celular | Medida com peso de decisão; parada antecipada se `r > 1,5` (seção 6) | O Galaxy M35, com Chrome, só como **teste informativo**: uma rodada de autoteste e de `r` na F1 e o FPS de cada candidato no plano aberto. **Sai a parada antecipada** | Decisão do mantenedor: o celular não é prioridade |
| Critérios eliminatórios (seção 11, item 3) | Primeiro quadro em até 10 s e pelo menos 30 FPS no celular | Esses dois deixam de eliminar e ficam só registrados. No desktop, continuam valendo o primeiro quadro em até 5 s, os 60 FPS, o download de até 15 MB brotli e o recuo para WebGL2 | Mesma decisão |
| Safari (critério 1 da F1) | "e no Safari, se houver aparelho" | Fora: não há aparelho Apple. O autoteste fica no Chrome e no Firefox do desktop e no Chrome do celular | Sem aparelho |
| Critério 3 da F1 | `r` no notebook e no celular, em 3 rodadas seguidas | 3 rodadas no desktop e 1 rodada informativa no celular | O celular é teste, não medida de decisão |

**Risco que continua de pé:** a maior parte do tráfego da web pública costuma vir de celulares. Se o M35 der `r > 1`, o sandbox no celular do E6 precisa de outra estratégia (seção 3). O E2 não para por isso, mas o relatório da F4 registra o número, para a decisão do E6 ser informada.

<!-- mentor:plano:fim -->

## Desfecho e Composição do Épico

O épico cumpriu o objetivo: a plataforma web do E6 e do E7 é o **Babylon.js** (ADR-010, aceita em 13/12/2026), e a física do núcleo cabe no navegador num Web Worker. As seis fatias foram concluídas:

- **TASK-SPIKE-004 · F1 (física no navegador):** Worker com o núcleo em wasm32 e quadro de estado v1. Razão custo/tempo `r` de 0,41 no desktop (pior segundo 0,77) e 0,71 no Galaxy M35 (picos de 1,2). O celular só pede folga inicial, não outra arquitetura.
- **TASK-SPIKE-005 · F2 (cena de referência portátil):** glb em duas versões (0,87 MB brotli na compacta), contrato de cena v1, bola por glifos SDF (diferença média de 0,06/255 contra o app) e oráculo. Lacuna registrada: `travas_abertas` fora do quadro v1.
- **TASK-SPIKE-006 · F3a (Bevy web):** passa nos eliminatórios do desktop (6,0/6,5 MB, primeiro quadro de 3,0 a 3,2 s, 82 a 103 FPS), mas desenha a 0,5 FPS no M35. Deixou as peças comuns (`reprodutor.js`, `medidas.js`).
- **TASK-SPIKE-007 · F3b (Babylon.js 9.39):** os mesmos contratos sem mudar nenhum, ~1,6 MB brotli e desktop estável. Corrigiu a pose dos nós animados na versão compacta da F2.
- **TASK-SPIKE-008 · F3c (Three.js r187):** fica abaixo do Babylon no desktop e é o melhor no M35 no perfil mínimo (59-60 FPS sem estúdio).
- **TASK-SPIKE-009 · F4 (comparação e decisão):** o Bevy no perfil mínimo continua sem passar no M35 (8,6-8,7 FPS no WebGL2, 6 FPS no WebGPU). Babylon e Three passam, e o veredito de beleza do mantenedor desempatou pelo Babylon. Saíram a ADR-010, o padrão de stack `babylonjs.md`, a TASK-RF-057 (E6, painel de efeitos) e o rascunho do épico nativo (E11, TASK-SPIKE-010).

**Armadilhas e aprendizados que ficam:**
- O celular mudou de peso no meio do épico: a Revisão 1 o rebaixou a teste informativo, e a Revisão 3 o devolveu à decisão depois que o Bevy web desenhou a 0,5 FPS no M35 enquanto passava no desktop. Quem planejar um teste de plataforma web deve pôr o celular como critério desde o início.
- Comparar engines só é justo com os mesmos contratos (quadro v1, `cena.json`, glb compacto, `bola.wgsl`) e o mesmo perfil. A medida do Bevy no celular com a cena do contrato (0,4 FPS) só ficou comparável depois de rodar o `?minimo` nos três.
- O determinismo do núcleo no wasm foi conferido no V8 e no SpiderMonkey (digest `34fd7be2d5a90bd0` da semente 1 igual em todos os navegadores medidos). O JavaScriptCore (Safari) ficou sem prova, por falta de aparelho Apple.

**O que não foi feito e por quê:** o Babylon Native e as engines nativas saíram do E2 e foram para o E11. Em 20/12/2026, o mantenedor descartou reaproveitar este épico para uma versão sem engine (um único HTML com wasm e malha por código) e mandou só encerrá-lo. A ideia fica de fora deste registro, sem tarefa criada.

**Gates:** o épico coordenador não tem código próprio. Os gates foram rodados e registrados em cada fatia.

Achados encaminhados: nenhum. Tarefas geradas pelo épico: TASK-RF-057 (pela F4).
