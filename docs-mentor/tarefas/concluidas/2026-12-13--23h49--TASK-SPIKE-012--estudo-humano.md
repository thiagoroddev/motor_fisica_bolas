# TASK-SPIKE-012 · E11 F2a · Godot 4.8 em GDScript no desktop e no Android: cena, painel com presets, Espaço/R, física por GDExtension e microteste

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md
<!-- mentor:plano:inicio sha256="2ac6e0f2e86db819eb4d8ae978c632f186f83fe73ae2fd225bff46d4238c216d" -->

# Épico E11 · Teste de engines nativas (SPIKE): Godot, Unity e Unreal no desktop, no Android e na web

13/12/2026 · planejamento prévio · **aprovado no Portão 1 em 13/12/2026** (terceira versão). Nasceu do rascunho gerado
pela F4 do E2 (TASK-SPIKE-009) e das decisões do mantenedor no mesmo dia.

## 1. Problema de fundo

O E2 decidiu a web: Babylon.js (ADR-010). O app nativo, no desktop e no Android, ainda não tem
plataforma.
- **Bevy:** o mantenedor o considera fora, porque o Bevy web não passou no celular.
- **Pedido do mantenedor:** comparar engines com outras linguagens, e comparar o desempenho de tudo, não
  só dos gráficos.

**Problema canônico:** *benchmarking* comparativo de engines (avaliação de plataforma), com dois cuidados:
- **Carga igual:** a mesma cena, a mesma física e os mesmos presets gráficos em todas as engines.
- **Linguagem separada da engine:** a física do produto é uma só (ADR-008), então a comparação de
  linguagens não pode reescrevê-la.

## 2. Decisões do mantenedor (13/12/2026)

1. **Física:** o núcleo Rust por FFI em cada engine, mais um microteste do passo de contato portado para
   as linguagens das engines.
2. **Candidatos:** Godot, Unity e Unreal. O Bevy nativo e o Babylon empacotado num app ficaram fora.
3. **Painel de efeitos desde o início, nas três engines**, como o `?painel` do E2:
   - FPS ao vivo e uma chave por efeito;
   - o que a engine não tem aparece desligado, com o motivo.
4. **Presets no painel:**
   - **Mínima:** só iluminação e material básico, sem estúdio.
   - **Média:** tudo, menos sombras e reflexos na tela.
   - **Alta:** tudo.
   
   Escolher um preset liga as chaves dele, e o mantenedor pode mexer depois. Nesse caso o painel mostra
   **Personalizado**.
5. **Medida manual, sem rodadas automáticas:**
   - **Espaço** começa a rodada;
   - **R** reinicia;
   - o registro de cada rodada grava as configurações que estavam ativas.
6. **Um link para cada coisa** (seção 5.4).
7. **Pesquisa antes:** o que cada engine tem foi levantado nas documentações oficiais (seção 3) e é
   conferido de novo na abertura de cada fatia de engine.
8. **Três plataformas por engine:** desktop, Android e web, com um projeto só por engine. O Unreal não
   exporta para a web (seção 3.1), então fica com duas.
9. **Mobile first e tela ajustável:** a interface nasce no tamanho do celular e se ajusta à tela, como um
   site responsivo, para o mesmo projeto servir às três plataformas (seção 5.6).

10. **Godot só em GDScript** (Portão 1): é o que exporta para a web. A Godot .NET não entra, e o C# do
    microteste vem da Unity (Mono e IL2CPP) e do console .NET.
11. **Unreal sem web** (Portão 1): fica com desktop e Android.

A web das engines tinha ficado fora no Portão 1 do E2. Ela volta aqui como dado de comparação, a pedido
do mantenedor. A ADR-010 só é revista se o resultado der motivo.

## 3. O que cada engine tem (pesquisa nas documentações oficiais, 13/12/2026)

**Versões em vista:**
- **Godot 4.8 stable:** já instalada.
- **Unity 6000.7 LTS (Unity 6.7):** é a LTS mais nova listada na documentação, e a primeira com SSR
  embutido no URP. A 6000.0 não tem SSR.
- **Unreal 5.9:** é a versão da documentação atual.

**Renderizador em cada plataforma:**
- **Godot:** Forward+ no desktop e Mobile no Android. O Forward+ roda no Android, mas a documentação o
  chama de "mal otimizado" para celular.
- **Unity:** URP nos dois, Forward+ no desktop. O HDRP não roda no Android.
- **Unreal:** o renderizador de desktop (SM5/SM6) no desktop e o Mobile Forward no Android. O Mobile
  Deferred não tem MSAA, e o renderizador de desktop no Android é experimental.

| Chave do painel | Godot desktop (Forward+) | Godot Android (Mobile) | Unity URP (desktop e Android) | Unreal desktop | Unreal Android (Mobile Forward) |
|---|---|---|---|---|---|
| Luzes de área | AreaLight3D (custa em todos os objetos no Forward+) | AreaLight3D | **só pré-calculada** (a confirmar na F3) | Rect Light móvel | **só estática** |
| Luzes de show | sim | até 8 por malha | Forward+ (o Forward puro dá 1+8 por objeto, 32 por câmera no celular) | sim | sim (sem limite declarado além de 1 direcional) |
| Sombras | PCSS | PCSS em ponto/spot; direcional sem PCSS | sombras suaves | VSM | CSM; ponto e spot com pré-requisitos |
| Sombras de contato | sim | **não** | não achado (a confirmar) | sim | sim |
| Neon e IBL | sim | sim | sim | sim | sim |
| Neblina volumétrica | sim | **não** (só a de altura) | **não embutida** | sim | com pré-requisitos |
| Oclusão (SSAO) | sim (e SSIL) | **não** | Renderer Feature | sim | sim |
| Reflexos na tela (SSR) | sim | **não** | Renderer Feature (6.7) | sim (e Lumen) | com pré-requisitos |
| Iluminação global | SDFGI, VoxelGI, SSIL | **não** | sondas (APV) | Lumen | **não** |
| Antisserrilhado | MSAA, FXAA, SMAA, TAA, FSR2 | MSAA, FXAA, SMAA | MSAA, FXAA, SMAA, TAA (TAA sem MSAA) | TSR, TAA, FXAA, MSAA no forward | MSAA, FXAA, TAA (sem TSR) |
| Bloom | glow | glow | sim | sim | sim |
| Profundidade de campo | sim | sim | Gaussiana ou Bokeh | sim | móvel (Gaussiana) |
| Desfoque de movimento | **não embutido** (efeito de compositor) | **não embutido** | sim | sim | **não** |
| Vinheta e aberração cromática | **não embutidos** (efeito de compositor) | **não embutidos** | sim | sim | aberração sim; vinheta não declarada |
| Saturação | Adjustments | Adjustments | Color Adjustments | Color Grading | Color Grading |
| Deband | sim | sim | dithering (a confirmar) | a confirmar | a confirmar |
| Resolução e escalonador | escala, FSR2 | escala | escala, STP (a confirmar) | Screen Percentage, TSR | Screen Percentage |

- **Vazios a fechar na abertura de cada fatia:**
  - na Unity: luzes de área em tempo real, sombra de contato e STP;
  - no Unreal desktop: a tabela oficial de desktop não foi lida;
  - no Unreal Android: a vinheta.
- **Regra para o que falta:** o que a engine não tem embutido fica desligado no painel, com o motivo.
  Escrever o efeito à mão, como a vinheta e o desfoque de movimento na Godot, por efeito de compositor, só
  acontece se o mantenedor pedir, porque mede o código da fatia e não a engine.
- **Chaves próprias de cada engine:** a iluminação global (SDFGI e SSIL na Godot, Lumen no Unreal) e o
  escalonador (FSR2, STP, TSR) entram como chaves a mais, no grupo da engine. A Alta liga essas chaves.

### 3.1 Exportação: um projeto, três plataformas?

| | Desktop | Android | Web | O que muda na web |
|---|---|---|---|---|
| **Godot 4.8** | sim | sim | sim | só o renderizador **Compatibility** (WebGL2), o mais pobre dos três: sem SSR, neblina volumétrica, TAA, FXAA nem SMAA. **C# não exporta para a web**: por isso o projeto da Godot é todo em GDScript. O núcleo Rust entra por GDExtension compilado para `wasm32-unknown-emscripten`, com Rust nightly e o Emscripten da versão do modelo de exportação |
| **Unity 6.7** | sim | sim | sim | o C# vira IL2CPP. O núcleo Rust entra como biblioteca estática (`.a`) de `wasm32-unknown-emscripten`, com o Emscripten da Unity (4.0.19-unity) e o Rust travado numa versão compatível (há relato de problema do 1.87 em diante). O WebGPU da Unity fica a confirmar na F3 |
| **Unreal 5.9** | sim | sim | **não** | o HTML5 saiu do motor na 4.24, e o UE5 nunca teve exportação web oficial. O caminho da Epic para o navegador é o Pixel Streaming, que é vídeo de um servidor e não serve aqui |

**O código é um só por engine?** Em grande parte, sim: a cena, o painel, a medida e a ponte com a física
são escritos uma vez. O que muda por plataforma:
- o renderizador e, com ele, as chaves disponíveis no painel;
- a biblioteca Rust, compilada uma vez por alvo (Linux, Android, web);
- a thread da física na web, que precisa de `SharedArrayBuffer`, com os cabeçalhos COOP/COEP no
  servidor; sem eles, a física roda na thread principal;
- a entrada: teclado no desktop e toque no celular, resolvida com ações (seção 5.6).

Fontes:
- [Godot · Exporting for the Web](https://docs.godotengine.org/en/stable/tutorials/export/exporting_for_web.html)
- [godot-rust · Export to Web](https://godot-rust.github.io/book/toolchain/export-web.html)
- [Unity · Native plug-ins with Emscripten](https://docs.unity.com/en-us/engine/6000.7/manual/platform-specific/webgl/develop/native-plugins-with-emscripten)
- [Unreal · HTML5 support (fórum)](https://forums.unrealengine.com/t/html5-support/1172997)
- [Godot · discussão do C# na web](https://github.com/godotengine/godot-proposals/discussions/13076)

Fontes da tabela de efeitos:
- [Godot · Overview of renderers](https://docs.godotengine.org/en/stable/tutorials/rendering/renderers.html)
- [Godot · 3D antialiasing](https://docs.godotengine.org/en/stable/tutorials/3d/3d_antialiasing.html)
- [Godot · Lights and shadows](https://docs.godotengine.org/en/stable/tutorials/3d/lights_and_shadows.html)
- [Unity · Post-processing no URP 6.0](https://docs.unity.com/en-us/engine/6000.0/manual/post-processing-and-full-screen-effects/urp/integration-with-post-processing)
- [Unity · Antisserrilhado no URP](https://docs.unity.com/en-us/engine/6000.0/manual/render-pipelines/universal-render-pipeline/anti-aliasing)
- [Unity · Limites de luz no URP](https://docs.unity.com/en-us/engine/6000.0/manual/lighting-overview/lighting/light-limits-in-urp)
- [Unity · SSR no URP 6.7](https://docs.unity.com/en-us/engine/6000.7/manual/lighting-overview/lighting/reflection-probes/ssr)
- [Unreal · Mobile Rendering Features Reference](https://dev.epicgames.com/documentation/en-us/unreal-engine/rendering-features-reference)
- [Unreal · Scalability](https://dev.epicgames.com/documentation/en-us/unreal-engine/scalability-reference-for-unreal-engine)

## 4. O que a descoberta encontrou na máquina

| Item | Estado | Consequência |
|---|---|---|
| CPU, GPU, RAM | i5-10400F, Radeon RX 6600, **14 GB** | o Unreal 5 recomenda 32 GB; com 14 GB, a compilação de shaders e do C++ fica lenta |
| Disco | 141 GB livres depois da limpeza de 13/12 | o Unreal no Linux ocupa de 60 a 100 GB; cabe, mas no limite |
| Godot | **4.8 stable** em `~/.local/bin/godot` | é a versão padrão (GDScript), e serve como está |
| .NET | SDK 10.0 | serve ao microteste de C# fora da engine |
| Unity | **só o Hub** | o mantenedor instala o Unity 6.7 LTS com o módulo Android, pela conta dele |
| Unreal | não instalado | download pela conta Epic do mantenedor |
| Android | **sem SDK, NDK, JDK nem adb** | o mantenedor instala; o plano não depende de adb (seção 5.4) |
| C/C++ | `g++` sim; `clang` e `cmake` não | o teste de C++ fora da engine usa o `g++` |

**Reuso que já existe:**
- **`fisica_web` (E2 F1):** já expõe o núcleo por ABI C, sem `wasm-bindgen`, com o **quadro de estado
  v1**.
- **`crates/determinismo`:** os 10 sorteios de referência com o digest.
- **Contratos do E2:**
  - `cena.json` v1 e os glb na versão universal, sem compressão;
  - `bola.json` mais o `bola.wgsl`, com o oráculo;
  - o formato das medidas (`web/comum/medidas.js`);
  - `servir.mjs`, que já recebe medidas por POST na rede local.
- **O painel do E2 (`web/comum/painel.js`):** as chaves, as opções de antisserrilhado e de escala, a
  janela de FPS e o estado no endereço. É o desenho que as três engines copiam.
- **O passo de contato entre bolas** (`crates/nucleo_bolas/src/ball_contact.rs`, Hertz com
  Hunt–Crossley).

## 5. Contratos comuns do épico

### 5.1 Física (`nucleo_nativo`, ABI C)

- **Funções:** `nn_iniciar(semente, rpm)`, `nn_reiniciar()`, `nn_quadro_em(t_s) -> *const f64`,
  `nn_quadro_len()`, `nn_estado()`, `nn_metricas()` e `nn_digest_referencia(i)`.
- **O reprodutor:** roda numa thread dentro da biblioteca. É o papel do Web Worker no E2, e assim o custo
  da física é igual nas três engines.
- **Formato:** o quadro de estado v1 do E2, sem mudança.
- **Alvos:** compila para `x86_64-unknown-linux-gnu` e `aarch64-linux-android`.

### 5.2 Painel e presets (igual nas três engines)

- **Chaves:**
  - as do `painel.js` do E2, mais o grupo próprio da engine (iluminação global e escalonador);
  - **Estúdio** vira chave, para a Mínima poder tirá-lo.
- **Presets, os mesmos nas três engines:**

  | Preset | Liga | Desliga |
  |---|---|---|
  | **Mínima** | luzes de área, neon, IBL, material PBR das bolas e do globo, o antisserrilhado mais barato da engine (FXAA) | estúdio, luzes de show, sombras, todo o pós (SSAO, SSR, neblina, bloom, DOF, movimento, vinheta, aberração, saturação, nitidez, deband), iluminação global |
  | **Média** | tudo o que a engine tem | sombras, sombras de contato, SSR |
  | **Alta** | tudo o que a engine tem, inclusive a iluminação global e o melhor antisserrilhado (TAA/TSR/FSR2) | nada |

- **Personalizado:** mudar qualquer chave depois do preset mostra **Personalizado**. O preset de origem
  fica guardado no registro.
- **Atalhos:**
  - **P** mostra e esconde o painel;
  - **1**, **2** e **3** escolhem a Mínima, a Média e a Alta.
- **No celular:** os mesmos botões ficam na tela.
- **FPS ao vivo:** FPS, ms e pior quadro na janela de 1 s, como no E2.

### 5.3 Medida manual

- **Espaço** começa a rodada:
  - o sorteio parte do início (semente 1, rpm padrão);
  - a câmera segue o roteiro de 70 s do E2, uma troca a cada 10 s, para a carga ser a mesma de rodada a
    rodada;
  - a medida grava até o fim do roteiro.
- **R** reinicia: volta ao estado inicial e descarta a rodada em curso, se houver.
- **Celular:** botões na tela, **Medir** e **Reiniciar**, já que o M35 não tem teclado.
- **O registro de cada rodada, no mesmo JSON do `medidas.js` do E2:**
  - engine, versão e plataforma;
  - renderizador;
  - preset de origem e o mapa inteiro das chaves ativas (se ficou Personalizado, aparece);
  - FPS médio, 1% low, pior quadro e primeiro quadro;
  - física (r, esperas, custo da chamada FFI);
  - memória.
- **Envio:** por POST ao `servir.mjs`. Sem rede, grava em arquivo local.
- **Rodadas:** sem contagem fixa. O mantenedor roda quantas quiser, e o relatório agrupa as rodadas por
  engine, plataforma e configuração.
- **Por engine, uma vez:** tamanho do executável e do APK, e tempo de compilação e de exportação, medidos
  por mim, não por rodada.

### 5.4 Um link para cada coisa

**Interpretação a confirmar no Portão 1:** cada engine, em cada plataforma e em cada preset, abre com um
clique, como as páginas do E2 abriam pelos links do relatório.
- **Página `nativo.html` no `servir.mjs`:** a mesma que o celular abre pela rede local, com:
  - **Android:** um link de download do APK de cada engine. Instalar APK fora da loja pede permissão no
    aparelho;
  - **desktop:** o comando de cada engine em cada preset, pronto para copiar, por exemplo
    `./e11-godot.x86_64 --preset=alta`;
  - **web:** a página de cada engine exportada (Godot e Unity), servida pelo mesmo `servir.mjs`;
  - os links para os relatórios e as medidas.
- **Atalhos `.desktop`:** um por engine e por preset, numa pasta do laboratório, para abrir com um clique
  no gerenciador de arquivos.
- **Estado também por argumento:** `--efeitos=chave:valor,...`, igual ao `#efeitos=` do E2. Um atalho ou
  um comando repete a mesma imagem.

### 5.6 Mobile first e tela ajustável

**Jogos têm o equivalente ao site responsivo.** As três engines têm âncoras e escala da interface por tela:

| | Escala da interface | Layout | Área segura (entalhe) | Câmera 3D por proporção | Entrada por ação |
|---|---|---|---|---|---|
| **Godot** | Stretch mode `canvas_items` com aspecto `expand` | âncoras e contêineres de `Control` | `DisplayServer.get_display_safe_area()` | `Camera3D.keep_aspect` | `InputMap` |
| **Unity** | `Canvas Scaler` em *Scale With Screen Size* | âncoras e *Layout Groups* | `Screen.safeArea` | campo de visão calculado pela proporção | Input System (*actions*) |
| **Unreal** | regra de *DPI Scaling* (lado menor) | âncoras do UMG | `SafeZone` | *Aspect Ratio Axis Constraint* | Enhanced Input |

**A estratégia do E11:**
- **Interface desenhada no celular primeiro:**
  - o painel, os botões Medir e Reiniciar e o FPS são feitos no tamanho do M35, em retrato e paisagem,
    com alvos de toque de pelo menos 48 dp;
  - no desktop e na web, a mesma interface cresce pela escala; não há uma segunda versão.
- **O painel se recolhe:**
  - no celular, ele abre como uma gaveta que cobre parte da tela;
  - no desktop, fica fixo num canto, como no E2.
- **A câmera segura o enquadramento:** o globo cabe inteiro tanto em retrato quanto em paisagem. A
  câmera fixa a largura em retrato e a altura em paisagem.
- **Ações em vez de teclas:**
  - medir, reiniciar, painel, preset 1, 2 e 3 e próxima câmera são ações;
  - cada ação é ligada a uma tecla e a um botão na tela;
  - o código chama a ação e não sabe de onde ela veio.
- **O preset inicial vem da plataforma:** Mínima no celular, Média na web e Alta no desktop. O
  mantenedor troca no painel ou por argumento.
- **A conferência:** cada fatia confere a interface em três tamanhos: o M35 em retrato e em paisagem, e o
  desktop numa janela redimensionada.

### 5.5 Microteste e pasta

- **Microteste:** a entrada fixa vem de um JSON (60 bolas, posições, velocidades e perfis) e a saída é a
  soma de verificação mais ns por par. É conferido contra o Rust com tolerância declarada.
- **Pasta:** `.mentor-saidas/spikes/e11-engines-nativas/`, com `codigo/<engine>/`,
  `codigo/nucleo_nativo/`, `codigo/microteste/`, `codigo/nativo.html` e `saida/medidas/`.

## 6. Alternativas profissionais consideradas

| Alternativa | Por que não (ou por que sim) |
|---|---|
| **Portar a física inteira para C#, GDScript e C++** | Compara as linguagens no caso real, mas são três reescritas do solver, com o determinismo quebrado (ADR-008). **Recusada pelo mantenedor** em favor do microteste |
| **Usar a física de cada engine (Jolt, PhysX, Chaos)** | Os motores genéricos não reproduzem o contato viscoelástico nem o globo (DIR-ADR-003-01 e 005-01) |
| **Usar só os níveis de qualidade de cada engine** (Scalability do Unreal, Quality Levels da Unity) | Cada engine tem o próprio corte, e a comparação ficaria desigual. Os presets nossos ligam as mesmas chaves nas três engines. Os níveis da engine servem por baixo, para o que não tem chave |
| **Escrever à mão o efeito que a engine não tem** | Igualaria o painel, mas mediria o meu código e não a engine. Só a pedido |
| **Rodadas automáticas, como no E2** | **Recusada pelo mantenedor:** ele roda com Espaço e R e julga cada configuração |

## 7. Fatias (planejamento em ondas)

| Fatia | Entrega observável | Depende de | Tamanho H/IA | Complexidade |
|---|---|---|---|---|
| **F1 · Base nativa** | `nucleo_nativo` (Linux, e Android se o NDK estiver instalado) com os digests da referência; microteste em Rust, C++ e C# de console; o contrato do painel (chaves, presets, registro) em JSON; o `nativo.html`; relatório | — | M/M | Moderada (incerteza do NDK) |
| **F2 · Godot 4.8** | a cena, a bola em shader da Godot, a física por GDExtension, o painel com presets, Espaço/R, o registro, a interface responsiva; desktop (Forward+), M35 (Mobile) e web (Compatibility); tudo em GDScript, inclusive o microteste | F1 | G/XG | Alta (incerteza) |
| **F3 · Unity 6.7** | idem em URP, a bola em HLSL, a física por P/Invoke; desktop, M35 e web; o microteste em C# no Mono e no IL2CPP | F1 | G/XG | Alta (incerteza) |
| **F4 · Unreal 5** | idem, o material da bola em HLSL próprio, o microteste em C++; desktop primeiro, Android se couber em 14 GB; sem web | F1 | G/XG | Muito alta (incerteza do ambiente) |
| **F5 · Comparação e decisão** | relatório com a tabela por engine, plataforma e preset, as capturas lado a lado, o veredito do mantenedor, a ADR-011 e o padrão de stack da vencedora | F2, F3, F4 | P/M | Moderada (validação discriminatória) |

- **Ordem:** Godot, Unity, Unreal.
- **Divisão das fatias XG:** a F2, a F3 e a F4 são XG para a IA. Cada uma se divide quando chegar a vez
  dela:
  - (a) o projeto, mobile first, no desktop e no Android;
  - (b) a exportação web (na F4, a parte (b) é o Android do Unreal).

  A divisão segue a ordem das plataformas, porque o código é o mesmo e a parte (b) só adiciona o alvo.
- **Medidas:** cada fatia de engine termina com o mantenedor rodando no desktop e no M35. Eu monto o
  relatório com o que ele gravou.

### F1 · Detalhe (próxima onda)

**O que muda:**
- `codigo/nucleo_nativo/` (novo): um `Cargo.toml` com dependência do `nucleo_bolas` por caminho e
  `crate-type = ["cdylib", "staticlib"]`. Em `src/lib.rs`:
  - a ABI da seção 5.1;
  - o reprodutor numa `std::thread` (fora do núcleo, DIR-ADR-008-01);
  - um ring buffer de quadros.
- `codigo/nucleo_nativo/include/nucleo_nativo.h` (novo): o cabeçalho C das três engines.
- `codigo/nucleo_nativo/examples/conferir.rs` (novo): roda os 10 sorteios de referência pela ABI.
- `codigo/microteste/` (novo):
  - `entrada.json`;
  - `rust/`, `cpp/` (`g++ -O2`, sem `-ffast-math`) e `csharp/` (console .NET 10);
  - `comparar.mjs`, que compara as somas e os tempos.
- `codigo/painel.json` (novo): as chaves, os grupos, os presets e o formato do registro. É a fonte que as
  três engines leem, para os presets não divergirem.
- `codigo/nativo.html` (novo) e a rota no `servir.mjs` do E11 (copiado do E2), com os cabeçalhos
  COOP/COEP para a física em thread na web: a página de links da seção 5.4, já com os espaços de cada
  engine e as páginas web delas.
- `codigo/construir.mjs` (novo): compila o `nucleo_nativo` para Linux e, com o NDK instalado, para
  Android.
- Relatório da F1 em `docs-mentor/rascunhos/analises/relatorios/`.

**Critérios de aceite:**
1. Os 10 digests da referência saem iguais pelo `nucleo_nativo` no Linux.
2. O reprodutor entrega o quadro em qualquer `t` sem travar quem chama, com `nn_metricas()` coerente com
   o r do E2. `nn_reiniciar()` volta ao início com a mesma semente.
3. O microteste dá a mesma soma, dentro da tolerância declarada, em Rust, C++ e C#, com o tempo de cada
   um.
4. O `painel.json` tem os três presets da seção 5.2 e o formato do registro da seção 5.3.
5. O `nativo.html` abre no desktop e no M35 pela rede local.
6. A biblioteca compila para `aarch64-linux-android`. Sem o NDK, este critério vira passo do mantenedor,
   com o roteiro de instalação.

**Alvo do cargo:** `target/lab-nativo` (ADR-007).

## 8. Avaliação

| | Tamanho H/IA | Complexidade | Dimensão dominante | Perfil | Effort |
|---|---|---|---|---|---|
| Planejamento do épico | M/M | Moderada | incerteza (instalações, recursos de cada engine) | geral | médio |
| F1 | M/M | Moderada | incerteza (NDK) | geral | médio |
| F2 e F3 | G/XG (divididas em a e b) | Alta | incerteza (engine nova, porte do shader, painel em outra UI, Emscripten na web) | geral de alta capacidade | alto |
| F4 | G/XG | Muito alta | incerteza (RAM, disco, Android do Unreal) | avançado | alto |
| F5 | P/M | Moderada | validação discriminatória | geral | médio |

## 9. Decisões aplicáveis

| Diretriz | Como se cumpre |
|---|---|
| ADR-007 (`target/` na pasta do projeto) | O alvo do cargo do laboratório é `target/lab-nativo` |
| DIR-ADR-008-01 e 02 (núcleo sem plataforma, `libm`) | O núcleo não muda. A thread e a ABI ficam no `nucleo_nativo`. Os digests provam o mesmo resultado em cada engine |
| DIR-ADR-003-01 e 005-01 (solver próprio) | As bolas não usam a física das engines |
| ADR-009 (documentação) | O plano fica em `rascunhos/planejamentos`, os relatórios em `rascunhos/analises/relatorios`, e a decisão final na ADR-011 |
| ADR-010 (web = Babylon) | Não muda. O E11 decide só o nativo |
| Memória `sorteio-oficial-x-sandbox` | Espaço sempre parte da semente 1 e do rpm padrão. O painel mexe só nos gráficos |

## 10. Reuso, habilidades e o que se cria

- **Reuso:** o `fisica_web`, o `crates/determinismo`, os contratos de cena e bola, o roteiro de câmera, o
  `medidas.js`, o `servir.mjs` e o desenho do `painel.js`.
- **Habilidades:**
  - `spike-e-investigacao`;
  - `pesquisa-tecnica-de-jogos` (documentação oficial de cada engine, na abertura de cada fatia);
  - `physics-test-validator`;
  - `bevy-procedural-shaders` (o WGSL da bola como referência do porte);
  - `ui-design` (o painel na UI de cada engine);
  - `observabilidade-logs`.
- **Lacuna:** não há padrão de stack para Godot, Unity nem Unreal. Só a vencedora ganha um, na F5.
- **Proporcionalidade:** pediram para comparar engines e linguagens em tudo, com painel e presets.
  Proponho:
  - uma biblioteca FFI;
  - um microteste com quatro portes;
  - um `painel.json` comum;
  - uma página de links;
  - três apps com o mesmo painel.

  É do tamanho do pedido: o `painel.json` existe para os presets serem os mesmos nas três engines, e o
  resto reaproveita o E2.

## 11. Riscos

- **Unreal com 14 GB de RAM e o disco no limite:** desktop primeiro, e registrar o limite.
- **Instalações pela conta do mantenedor:** Unity 6.7 com Android, Unreal, Android SDK, NDK e JDK. Cada
  download é pedido antes.
- **A Média não é igual nas três engines:** "tudo" é o que cada engine tem. A Média da Godot no celular,
  por exemplo, não tem SSAO nem neblina. O registro grava as chaves ativas de verdade, e a tabela da F5
  compara a configuração, não só o nome do preset.
- **A Média liga neblina, profundidade de campo e desfoque de movimento:** são os efeitos que embaçam e
  que o mantenedor tirou do "normal" da web. Fica como ele definiu; o painel deixa desligar.
- **A web das engines depende do Emscripten:** a versão dele precisa casar com a da engine e com a do
  Rust. Esse é o ponto mais frágil das partes web. Se não casar, a física cai para a thread principal e
  isso fica registrado.
- **A Godot na web roda no renderizador mais pobre:** a comparação web com o Babylon (WebGPU) já começa
  desigual, e o relatório diz isso.
- **O porte do shader da bola para três linguagens:** o oráculo do E2 confere cada um.
- **Medir o celular sem adb:** o APK é baixado no M35 pelo `nativo.html`, e as medidas voltam por POST.
- **Licenças:**
  - Unity Personal e Unreal (royalty acima de US$ 1 mi) servem para um protótipo; isso fica registrado
    sem conclusão jurídica;
  - Godot é MIT.

## Destino

**Rascunho em planejamento**, no ramo `plan/2026-12-13-engines-nativas`. Depois do Portão 1:
- o épico e as fatias são cadastrados na reserva;
- o roteiro do produto ganha a linha do E11 (a ferramenta para streamers, se confirmada, passa a E12);
- a F1 entra no ciclo.

## 12. Replanejamento de 13/12/2026 (aprovado pelo mantenedor)

Durante a F2a, o mantenedor notou que a cena do E11 não tinha recursos que o app Bevy de desktop tem.
Não foi esquecimento de contexto: o E2 definiu cada candidato como um desenhista fino (carrega a cena e
desenha os quadros) e o E11 copiou "a mesma cena do E2" sem listar o que o app tem a mais nem perguntar.
Falha de planejamento, corrigida aqui.

**Decisões:**
1. **Carga do produto entra na comparação**, copiando o desenho do Bevy (`src/sorteio/`) e mudando só o
   que cada engine obriga (tipo de nó de interface, câmera desenhando numa textura, player de áudio):
   - globos de 1 a 6 (`multi_globo.rs`: 1,02 m entre globos, enquadramento por quantidade, sementes
     S, S + 1009, …);
   - TVs da mesa e monitor CAM 2 com câmera ao vivo (`placar_tv.rs`: 480×300 e 320×200);
   - placar de TV com as 6 bolas 2D, os cards por globo e as animações deles;
   - som: trilha e 3 efeitos, os mesmos `.ogg` de `assets/sorteio/audio/` (`audio_sorteio.rs`).

   Os números do desenho (cores, tamanhos, tempos, pivôs) saem uma vez do Bevy para um arquivo neutro,
   como o `cena.json`. Cada item é uma chave do painel e vai para o registro. A ABI do núcleo passa a
   aceitar vários globos (um identificador por globo), porque hoje guarda uma sessão por processo.
2. **Fica fora do E11** o que é regra de produto: clima e local, coleta da semente, registro e
   reprodução, painel de atalhos. Vai para o épico novo "App nativo completo", depois da ADR-011.
3. **Babylon entra como engine do E11**, numa fatia própria, depois da Godot inteira: web como no E2 e
   **Babylon Native** no Android. O empacotado numa WebView foi descartado por redundância (é a web);
   se o Native ficar ruim, a prática mostra.
4. **Resultados num formato único e versionado** (feito na F2a, primeira engine a usar):
   - `benchmark/esquema/registro.schema.json`, o contrato de toda rodada;
   - `benchmark/resultados/<engine>/<plataforma>/<data-hora>--<preset>[-personalizado][-gN].json`,
     validado e salvo na pasta certa pelo servidor de medidas; `indice.json` gerado;
   - `benchmark/resultados/legado-e2/` com as rodadas do E2 como estão;
   - campos: identificação, aparelho (com estado térmico no Android), configuração e carga, tempos de
     carregamento e tamanho do pacote, quadros (médio, mediana, 1% e 0,1% baixos, pior, mínimo em 5 s,
     engasgos, por câmera, série completa), física (passos, subpassos, ms por passo, passos por quadro,
     custo, r, digest de cada globo), ponte, CPU e GPU por quadro, draw calls, triângulos e memória.
     O que a engine não dá fica `null` com o motivo. Nenhum dado pessoal;
   - a ADR-009 ganha a linha da pasta `benchmark/`.
5. **Plataformas:** Godot e Unity em desktop, Android e web; Unreal no desktop e no Android (confirmado
   pelo mantenedor; o Unreal não exporta para a web); Babylon na web e no Android (Native).

**Ordem nova das fatias:**

| Ordem | Fatia | Entrega |
|---|---|---|
| 0 | RF do tampo (fora do E11) | tampo da mesa em cinza quase preto no script do Blender; modelo do app e da web regerados |
| 1 | F2a · TASK-SPIKE-012 | Godot base no desktop e no Android, com o esquema e a pasta `benchmark/` |
| 2 | F2c · nova | Godot com a carga do produto |
| 3 | F2b · TASK-SPIKE-016 | Godot na web |
| 4 | Babylon · nova | web e Babylon Native no Android, com a carga do produto |
| 5 | F3 · TASK-SPIKE-013 | Unity, já com a carga |
| 6 | F4 · TASK-SPIKE-014 | Unreal, já com a carga |
| 7 | F5 · TASK-SPIKE-015 | comparação e ADR-011, lendo o `indice.json` |

**Ideia anotada:** o projeto mostra potencial de virar um software de benchmark de engines (cena
neutra, painel e presets comuns, física única por ABI C, registro único, microteste de linguagens).
Fica como ideia em `docs-mentor/rascunhos/ideias/`, sem mudar o escopo do E11.

## 13. Segundo replanejamento de 13/12/2026 (aprovado pelo mantenedor)

O mantenedor comparou a Godot da F2a com o app Bevy lado a lado e decidiu que o E11 deixa de ser
protótipo: com a ideia do software de teste de engines, cada engine tem de chegar ao nível do app Bevy
antes de qualquer medida oficial. A F2a tinha posto no painel só chaves de liga e desliga, copiando o
`painel.js` do E2. Foi escolha da fatia, não limite da Godot (conferido na API da Godot 4.8, abaixo).

**Decisões:**
1. **Nomes do Bevy em todas as engines.** O rótulo e o tipo de cada ajuste (liga e desliga, escolha,
   valor com − e +) são os do painel `[G]` do Bevy (`src/sorteio/graficos_ui.rs`). Um dicionário único
   no `painel.json` v2.
2. **Tudo o que for ajustável entra no painel**, inclusive a intensidade de cada grupo de luzes e a
   exposição. A tarefa inicial de cada engine é achar, por tentativa e erro com o mantenedor, o valor
   padrão de cada ajuste em cada preset. Ajustar luz e exposição substitui mexer na cor dos modelos.
3. **O painel mostra só o que a engine tem.** Some a linha desligada com o motivo. No Personalizado
   aparece tudo da engine, inclusive o que só ela tem.
4. **Os presets usam só o conjunto comum das cinco engines** (Bevy, Godot, Unity, Unreal, Babylon, pela
   seção 3), para as medidas gravadas agora valerem quando as outras chegarem:
   - **Mínima:** sem estúdio (Cenário "Só Chão"), neon, IBL, FXAA, ACES, sem pós. É o preset do teste
     de globos: de 1 a 10, até onde passa de 30 FPS;
   - **Média:** estúdio, TVs e câmera da mesa, SSAO, MSAA 4×, deband e saturação, sem sombras;
   - **Alta:** a Média mais sombras dos holofotes, SSR e TAA;
   - **Personalizado:** tudo o que cada engine tem;
   - VSync desligado nos três presets (ligado, o FPS para na taxa do monitor);
   - bloom e luz de área fora dos presets (decisão de 13/12), com ajuste no Personalizado;
   - o preset guarda a intenção (por exemplo, IBL médio); o valor de cada engine sai da calibração.
5. **Bevy como engine de referência** no desktop: modo de benchmark no app, com os presets comuns, o
   Medir, o R e o registro no esquema.
6. **Até 10 globos em todas as engines**, desenhado primeiro no Bevy; o esquema passa a aceitar 10.
7. **Paridade com o app Bevy em cada engine:** cenário, tema claro e escuro, câmeras F1 a F4 e livre
   (orbitar, mover, zoom), TVs e CAM 2, globos, barra e painéis animados com as cores do Bevy, painel
   de Desempenho com os mesmos campos (FPS, 1% low, mín 5 s, Frame, Física, Contatos), música e
   efeitos. Clima e local e o painel Info técnica continuam fora do E11.
8. **O código sai do laboratório** para `benchmark/engines/<engine>/`, versionado, com a linha na
   ADR-009. Feito na fatia do contrato v2.

**O que a Godot 4.8 tem e o que não tem** (conferido em `godot --dump-extension-api`, 13/12/2026):
- **Tem, e entra no painel dela:** exposição (`tonemap_exposure`, `exposure_multiplier`, exposição
  automática), tonemapping (Linear, Reinhard, Filmic, ACES, AgX, com branco e contraste do AgX), glow
  (intensidade, força, bloom, limiar, mistura, modo), brilho, contraste e saturação
  (`adjustment_*`), SSAO e SSR com os parâmetros, SSIL, SDFGI, neblina comum e volumétrica com
  densidade, energia, temperatura, tamanho e desfoque de sombra de cada luz, energia da luz na neblina,
  sombra de contato por luz, DOF com distâncias, filtro anisotrópico, limiar de LOD, FSR com nitidez,
  rugosidade e cor de cada material.
- **Não tem embutido** (nenhuma classe na API; só escrevendo um efeito de compositor): vinheta,
  desfoque de movimento, aberração cromática e nitidez separada (a `fsr_sharpness` só vale com o FSR).
  Ficam só no Personalizado do Bevy.

**Fatias e ordem:**

| Ordem | Fatia | Entrega | Tamanho H/IA |
|---|---|---|---|
| 0 | F2a · TASK-SPIKE-012 | prova da exportação Android da Godot base, sem medida oficial; Portão 2 | P/M |
| 1 | Contrato v2 · nova | dicionário de nomes, presets no conjunto comum, exclusivas por engine, painel de Desempenho comum, esquema com até 10 globos e valores numéricos, código movido para `benchmark/engines/` | P/M |
| 2 | Bevy referência · nova | modo de benchmark no app Bevy: presets comuns, Medir e R, registro, até 10 globos, contraste no painel | M/G |
| 3 | F2c · TASK-SPIKE-017, parte A | Godot igual ao Bevy no visual e nos controles, com o painel completo e a calibração dos valores padrão | G/G |
| 4 | F2c, parte B · nova | Godot com a carga: globos de 1 a 10 (ABI com vários globos), TVs e CAM 2, placar animado, som | G/G |
| — | mantenedor mede | Godot e Bevy no desktop, Godot no Android | — |
| 5 a 8 | F2b, Babylon, Unity, Unreal, F5 | a mesma paridade em cada uma; cada fatia de engine se divide em paridade e carga | — |

O Bevy vem antes da Godot porque copiar do Bevy pede que ele já tenha o que vai ser copiado: os 10
globos e a disposição deles se desenham uma vez nele.

<!-- mentor:plano:fim -->

## Plano da F2a (13/12/2026)

A F2 se dividiu como o plano do épico previa:
- **F2a (esta tarefa):** desktop e Android;
- **F2b (TASK-SPIKE-016):** web, que depende desta. A F5 passa a depender também da F2b.

**O que se constrói** (em `.mentor-saidas/spikes/e11-engines-nativas/codigo/godot/`):
- **Extensão `fisica_godot`:** crate Rust com o `gdext` 0.5.6 (API 4.7). Registra a classe `Fisica`, que
  chama o `nucleo_nativo` direto: `iniciar`, `reiniciar`, `quadro_em`, `metricas`, `digest_final` e o
  autoteste dos digests.
- **Projeto Godot em GDScript:**
  - Forward+ no desktop e Mobile no Android;
  - unidades físicas de luz;
  - tela ajustável (`canvas_items`/`expand`, área segura);
  - as ações do `painel.json` com tecla e botão de toque.
- **Cena:** carrega o `globo.glb` e o `estudio.glb` do E2 e aplica o `cena.json` (tema, luzes, câmeras,
  exposição, IBL). Também anima as peças com o porte do `cena.js` e desenha as bolas com o `bola.wgsl`
  portado para shader da Godot.
- **Painel:** nasce do `painel.json`, com Mínima, Média, Alta e Personalizado. Cada chave liga o recurso da
  Godot; o que o renderizador não tem fica desligado, com o motivo.
- **Medida:** Espaço começa e R reinicia. O roteiro tem 70 s, com troca de câmera a cada 10 s, e o registro
  vai por POST para o `servir.mjs`.
- **Microteste em GDScript:** roda sem tela (`godot --headless`) e é comparado com o Rust no mesmo número de
  passos.
- **`preparar.mjs`:** copia os assets do E2 para o projeto (eles não são versionados), compila a extensão e
  exporta.

**O que depende de download (cada um com autorização):**
- os modelos de exportação da Godot 4.8 (cerca de 1 GB), sem os quais não há medida que valha;
- o JDK 17, porque a Godot recusa Java mais novo no Android;
- o alvo `aarch64-linux-android` do Rust.

O NDK fica com o mantenedor.

**Critérios, riscos, alternativas e réguas:** estão no `.json` da tarefa.

**Ajuste do mantenedor (13/12/2026):** usar primeiro as versões mais recentes que já estão na máquina (o
JDK 25 do Android Studio e o NDK mais novo) e só trocar pelas recomendadas (JDK 17, NDK r28b) se der
problema. Se houver troca, ela fica registrada com o erro que a motivou.

**Replanejamento aprovado (13/12/2026):** a F2a passa a criar o formato único de resultados,
`benchmark/esquema/registro.schema.json`, e a pasta versionada `benchmark/resultados/<engine>/<plataforma>/`,
com o servidor de medidas validando e salvando cada rodada no lugar certo (seção 12 do plano do épico). A
carga do produto (globos, TVs e CAM 2, placar, som) fica para a F2c. O mantenedor testa uma plataforma
por vez: primeiro o Linux, depois o Android.

**Decisões do mantenedor ao retomar (13/12/2026):**
- **Sem bloom e sem luzes de área em todos os presets** (`painel.json`, vale para todas as engines). O bloom
  "só atrapalha em todas". Na Godot, as luzes de área (AreaLight3D) clareavam o tampo quase preto da
  TASK-RF-058 e apagavam a calha de acrílico: reduzir a força até 12% ou tirar o reflexo especular não bastou.
  Desligar só na Godot deixaria a comparação injusta, então saem de todas.
- **Rodada só pelo botão Medir:** nada grava sozinho. Teste do caminho usa `BENCHMARK_RESULTADOS` apontando
  para fora do git.
- **Validador:** a biblioteca `ajv` 8.20.0 (download autorizado), em `benchmark/package.json`; a `ajv-formats`
  ficou de fora, e a data do início é conferida por um padrão de texto no esquema.
- **Legado do E2:** as 112 rodadas foram copiadas como estão, trocando só o IP da rede de casa por
  `rede-local` no campo `url` (54 ocorrências); as originais seguem fora do git.

## Segundo replanejamento e Android (13/12/2026)

- O mantenedor aprovou o segundo replanejamento do E11 (seção 13 do rascunho): nomes do Bevy, tudo
  ajustável, painel só com o que a engine tem, presets no conjunto comum, Bevy como referência, até 10
  globos. Fatias novas: TASK-SPIKE-019 (contrato v2), TASK-SPIKE-020 (Bevy referência) e
  TASK-SPIKE-021 (F2c parte B); a TASK-SPIKE-017 virou a parte A. Esta fatia fecha com a prova da
  exportação Android, sem medida oficial.
- Android: a extensão `fisica_godot` compila para `aarch64-linux-android` com o NDK r30 (API 26). O JDK
  17 já está na máquina (o da Unity 6.7). A exportação da Godot 4.8 pede o `build-tools` 36.1.0 (há só
  o 36.0.0) e o caminho do Java nas configurações do editor. Preset Android e chave de depuração local
  prontos.
- APK gerado (13/12/2026), com autorização do mantenedor para baixar o `build-tools` 36.1.0 (150 MB
  instalados) e pôr o JDK da Unity nas configurações da Godot. A plataforma `android-36` e as
  `cmdline-tools` foram copiadas do SDK da Unity, sem download. `node godot/preparar.mjs --android
  --exportar` refaz tudo em 17 s: o Linux (72,3 MiB) e o APK de depuração arm64 (38,0 MiB, com a
  `libfisica_godot.so`, permissão de internet e o `servidor.txt`). Aviso sem efeito: o projeto não tem
  ícone, e o APK usa o da Godot.
- Primeiro teste no M35 (13/12/2026): abriu e rodou a 20 FPS na Mínima. O Medir foi recusado pelo
  servidor: `aparelho.ram_gb é null sem motivo em "ausentes"`. No Android a Godot 4.8 devolve -1 em
  `OS.get_memory_info()`; a medida passou a ler o `MemTotal` do `/proc/meminfo` e, sem ele, grava o
  motivo. O servidor agora guarda a rodada recusada com os erros em `codigo/saida/recusadas/`, fora dos
  resultados, para o diagnóstico não depender do terminal.

## Desfecho e Validação Real

**Comportamento observado:**
- **Desktop (Linux, Forward+):** a Godot exportada abre, desenha o globo, o estúdio e as 60 bolas com o
  shader portado, e a física vem do núcleo pela GDExtension. O mantenedor conferiu a imagem contra o Bevy
  e aprovou o tampo escuro com as luzes de área desligadas. Rodada de conferência na Média: 119 FPS, digest
  da referência.
- **Android (M35, Mobile, Mínima):** o APK instalou pelo `nativo.html`, abriu, mediu e gravou
  `benchmark/resultados/godot/android/2026-12-14T02-35-46Z--minima.json`: 23,1 FPS, 1% baixo 17,8, GPU
  31,6 ms contra 1,3 ms de CPU de desenho, física com r 0,437 e sem esperas, ponte de 34 µs. O digest
  `34fd7be2d5a90bd0` saiu igual ao da referência: o determinismo vale no ARM.
- **Microteste:** somas iguais bit a bit; C++ 0,98×, C# 1,57× e GDScript 112,5× o Rust.
- **Formato único:** o servidor recusou duas rodadas fora do esquema (o teste e a RAM do Android) e gravou
  a válida no lugar certo, com o índice atualizado.

**Armadilhas de ambiente:**
- A Godot 4.8 exige versões exatas do SDK Android (`build-tools` 36.1.0, `android-36`,
  `cmdline-tools/latest`) e o caminho do Java nas configurações do editor; o `JAVA_HOME` não basta.
- O caminho de saída do `--export-debug` é relativo ao projeto, não à pasta de onde se chama.
- Os presets de exportação guardam a chave fora do `export_presets.cfg`; a do laboratório entra pelas
  variáveis `GODOT_ANDROID_KEYSTORE_DEBUG_*`.
- No Android, a Godot devolve -1 na RAM e não leu `/proc` nem `/sys` (memória do processo e temperatura).
  Fica para o contrato v2 (TASK-SPIKE-019).
- O indexador de arquivos do GNOME saturou o disco durante a sessão e travou a máquina com a compilação;
  é do sistema, não do projeto.

**Critérios de aceite:** os oito atendidos, com duas ressalvas registradas. O painel com chaves
indisponíveis à mostra foi entregue como planejado, mas o segundo replanejamento o substitui. O registro
vai para `benchmark/resultados/`, e não para `saida/medidas/`, desde o primeiro replanejamento.

**Relatório:** `docs-mentor/rascunhos/analises/relatorios/2026-12-13--e11-f2a-godot-base.md`.
