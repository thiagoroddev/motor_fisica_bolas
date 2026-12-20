# TASK-SPIKE-028 · E11 F4a · Unreal 5.9 Desktop: física em C++ pela ABI C, cena, BolaSDF instanciada, painel com presets e Personalizado, carga do produto e medida 70 s

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md (§ 14)
<!-- mentor:plano:inicio sha256="8d3fdd990c35b44958a24e886d90464200999e1e0ebe72ead1757670c34b2fec" -->

# Épico E11 · Teste de engines nativas (SPIKE): Godot, Unity e Unreal no desktop, no Android e na web

13/12/2026 · planejamento prévio · **aprovado no Portão 1 em 13/12/2026** (terceira versão). Nasceu do rascunho gerado
pela F4 do E2 (TASK-SPIKE-009) e das decisões do mantenedor no mesmo dia.

> **Em vigor: seção 14** (terceiro replanejamento, 14/12/2026) do rascunho
> `docs-mentor/rascunhos/planejamentos/2026-12-13--teste-de-engines-nativas.md`. A ordem das fatias e as regras
> dos presets mudaram duas vezes; as seções anteriores ficam como histórico, e o que contradiz a 14 vale a 14.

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

> **Substituída** pela seção 12, depois a 13 e a 14: a ordem e o conteúdo das fatias abaixo são o histórico de quando foram escritos.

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

> **Substituída** pela seção 13 e depois pela 14 (ordem vigente em 14.3).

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

> **Substituída** pela seção 14 (ordem vigente em 14.3).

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

## 14. Terceiro replanejamento de 14/12/2026 (aprovado pelo mantenedor)

Fechada a TASK-SPIKE-019 (contrato v2 e o código em `benchmark/`), o planejamento da TASK-SPIKE-020
mostrou conflitos entre o app Bevy e o contrato, e o mantenedor reorientou a sequência. A execução
segue em conversas separadas, uma fatia por conversa; esta seção é o ponto de partida de cada uma.

### 14.1 O que o mantenedor decidiu

1. **A régua comum vem dos ajustes do Bevy.** Todo ajuste de intensidade que o Bevy tem (força do
   bloom, do IBL, exposição, saturação, rugosidade) entra em toda engine que também o tiver, como
   valor com − e +, não só liga e desliga. A F2a da Godot ficou só com liga e desliga por escolha da
   fatia, e isso se corrige na TASK-SPIKE-017.
2. **Contraste entra no Bevy e em todas.** As cinco engines o têm (Bevy pela correção de cor, Godot
   `adjustment_contrast`, Unity Color Adjustments, Unreal Color Grading, Babylon `imageProcessing`),
   então ele entra no painel de todas e nos três presets com o valor "padrão".
3. **Presets:**
   - **Mínima e Média:** só o conjunto comum das cinco engines, com os mesmos itens ligados. "A
     justiça é só na base."
   - **Alta:** os itens comuns da Alta, e o antisserrilhamento é o melhor de cada engine.
   - **Personalizado:** livre. É onde o mantenedor busca a aparência mais bonita de cada engine.
   - **Antisserrilhamento:** FXAA na Mínima e na Média; na Alta, cada engine com o seu melhor.
   - **O que só uma ou duas engines têm** fica desligado nos presets, mas disponível no
     Personalizado.
   - **O que a engine não tem não aparece no painel**, nem com aviso de "não tem nesta engine".
4. **Valor comum, ajuste fino só onde precisa.** Se o mesmo valor dá a mesma aparência em todas, fica
   um valor só. O ajuste por engine existe porque as luzes com o mesmo valor ficaram normais numa e
   estouradas noutra; só onde a aparência diverge entra a calibração da engine.
5. **LOD e otimizações próprias são mérito de cada engine**, em todos os presets. A Godot cria LOD
   sozinha ao importar, e isso vale. Não se iguala nada além do que os presets fixam.
6. **Ordem das engines.** Primeiro o Bevy recebe as melhorias desta seção. Depois a Godot se iguala
   ao Bevy no desktop, depois no Android e na web. A Godot, que tem as três plataformas, passa a ser a
   referência das engines seguintes (Babylon, Unity, Unreal), que copiam dela.
7. **Globo enxuto.** Os parafusos e porcas do globo vieram prontos de um addon do Blender e saem do
   modelo. Fica um `.blend` só como fonte.
8. **Estúdio maior, com o chão num nível só.** Os degraus do palco podem sair. O limite da câmera
   livre acompanha o estúdio novo.
9. **Até 10 globos, em anel acima de um número de globos.** Os globos são transparentes e não
   tapam os de trás. A câmera gira por fora do anel, com todos os globos no campo de visão. 10 é a
   sugestão do mantenedor para o máximo.
10. **Divisão em quantas fatias for preciso**, cada uma executada numa conversa própria, com atenção,
    para nenhuma conversa ficar extensa.

### 14.2 O que o código mostrou (14/12/2026)

- **MSAA no Bevy:** o Bevy 0.20 não liga MSAA 4× junto com SSAO ou SSR. O
  `normalizar_compatibilidade` do `src/sorteio/graficos_ui.rs` troca para TAA. A Média do contrato
  v2 pedia MSAA com SSAO, por isso a Média passa a FXAA (decisão 3).
- **Teclas do app de sorteio** (`src/sorteio/atalhos.rs`):
  - globos: Espaço inicia todos, de 1 a 6 inicia cada um, Q/E mais e menos globos;
  - sorteio e interface: R reinicia, P pausa, C câmera lenta, T tema, G gráficos, F ou F9
    desempenho, B placar, M música, H oculta a interface;
  - câmeras: F1 a F4.

  O contrato v2 usa C para trocar de câmera e 1/2/3 para os presets. O contrato passa às teclas do
  Bevy (F1 a F4 nas câmeras, Q/E nos globos, T no tema). No modo de benchmark, Espaço mede e 1/2/3
  trocam o preset; no app normal as teclas ficam como estão.
- **Globos:** `MAX_GLOBOS = 6` em `src/sorteio/multi_globo.rs`, em linha reta, com 1,02 m entre
  centros. Ele também é o tamanho dos vetores de `placar_tv.rs` e o limite do `registro.rs`. Dez em
  linha mediriam 9,2 m, com a sala de 6,1 m de raio.
- **"Só Chão (antes)":** no Bevy, ele apaga tudo (neon, IBL, AA, tonemapping). A Mínima do contrato
  pede o chão com neon, IBL, FXAA e ACES: o preset tem de aplicar o cenário e depois os efeitos.
- **Painel [G] do Bevy:**
  - **ajustes de valor que já tem:** IBL Força, Rugosidade Piso, Bloom Força, Exposição e Saturação;
  - **o que falta:** Contraste e as forças dos holofotes, da luz de área e do neon, que o contrato
    v2 já marca como do Bevy.
- **Modelos:**
  - **No app, só dois arquivos:** o app carrega só `assets/sorteio/globo_stresa_th.glb` e
    `assets/sorteio/estudio_tv.glb`, uma vez cada, pelo `AssetServer`, em segundo plano.
  - **Globos extras não carregam de novo:** as instâncias de globo usam o mesmo asset, então 10
    globos não carregam 10 vezes.
  - **Leituras do `.glb` nos testes:** os `std::fs::read` dos `.glb` estão só nos testes.
  - **Assets sem uso no app:** os `.glb` antigos (`globo_stresa.glb`, `globo_stresa_backup.glb`,
    `catraca_globo.glb`, `globo_stresa_catraca.glb`) não são carregados; só os scripts antigos
    `ferramentas/blender/globo_stresa.py` e `globo_stresa_catraca.py` os citam.
- **Peso do globo:**
  - **total:** 228.166 triângulos em 80 malhas, 131 primitivas e 26 materiais;
  - **parafusos e porcas:** perto de 60%. `Bolt_juncao_acrilico_globo` tem 51.792 (22,7%),
    `nut_juncao_crilico_globo` 21.384, e `Bolt.001` a `Bolt.005` cerca de 11 mil cada;
  - **estúdio:** 42.044 triângulos em 156 malhas.

  O custo de 10 globos é desenhar, não carregar: carregar por partes não mudaria o FPS.
- **Geradores:**
  - o globo sai de `ferramentas/blender/preparar_globo_th.py`, a partir de um `.blend` fora do git
    (README, "Modelo 3D do globo");
  - o estúdio sai de `ferramentas/blender/gerar_estudio_tv.py`;
  - mudança visual se faz no gerador e se regera o `.glb`, nunca à mão.
- **Flag nova:** `--benchmark` já é a calibração das bolas em `src/main.rs`. O modo de benchmark de
  engines precisa de outro nome: `--benchmark-engines`.
- **Sorteio de referência:** `crates/nucleo_bolas/src/referencia.rs` tem os 10 casos (sementes 1 a
  8 sem clima; 9 La Paz e 10 Manaus com clima) e o `digest`. Com o globo k rodando o caso k, cada
  globo tem digest esperado, no Bevy e em toda engine.
- **Campos que o Bevy não informa:** draw calls, triângulos e memória de vídeo vão como null com o
  motivo. A ponte é "nenhuma": a física é chamada direto em Rust. O tempo de GPU vem do diagnóstico
  de render do Bevy, que depende de timestamp na GPU (a RX 6600 tem).

### 14.3 Fatias e ordem

| Ordem | Tarefa | Entrega | Depende de | H/IA |
|---|---|---|---|---|
| 1 | TASK-SPIKE-020 · Bevy A1 | régua no painel [G] (Contraste, forças de holofotes, área e neon), presets Mínima, Média e Alta do contrato com o Personalizado; contrato: Média em FXAA, Alta com o melhor AA de cada engine, teclas do Bevy, valor comum com ajuste fino por engine; a Godot só o necessário para ler as teclas novas | 019 (feita) | M/M |
| 2 | TASK-SPIKE-022 · Bevy A2 | modo `--benchmark-engines`: Medir e R, roteiro de câmeras de 70 s, registro no esquema enviado ao `servir.mjs` (sem servidor, arquivo local), globo k = caso de referência k com digest conferido | 020 | M/G |
| 3 | TASK-REF-008 · globo enxuto | sem parafusos e porcas do addon no gerador, um `.blend` só, `globo_stresa_th.glb` regerado, triângulos e FPS antes e depois, os `.glb` e scripts antigos aposentados com confirmação | — | P/M |
| 4 | TASK-RF-060 · 1 a 7 globos | até 7 em linha reta (limite do modo de simulação, decisão de 14/12); pose de cada globo só no desenho (ADR-011); anel e arco medidos e guardados como opção de teste `--arranjo` para a RF-061 | REF-008 | M/G |
| 5 | TASK-RF-059 · chão nivelado | chão num nível só, sem degraus e sem relevo, com os LEDs do palco embutidos no mesmo contorno; o estúdio mantém o tamanho | — | P/M |
| 6 | TASK-SPIKE-023 · calibração por imagem | mesma câmera, instante e preset capturados no Bevy e na engine; `benchmark/calibracao/` compara o brilho por região e sugere o valor | 022 | P/M |
| 7 | TASK-SPIKE-017 · Godot A | Godot igual ao Bevy no desktop: painel completo com valores, presets, cenário, tema, câmeras, interface e desempenho, calibração pela 023; globo e estúdio novos; investigação do Android | 023, REF-008, RF-059 | G/G |
| 8 | TASK-SPIKE-021 · Godot B | a carga: 1 a 7 globos em linha (ABI de vários globos), TVs e CAM 2, placar, música e efeitos | 017, RF-060 | G/G |
| 9 | TASK-SPIKE-016 · Godot web | a Godot na web; com ela, a Godot fica nas três plataformas e vira a referência | 021 | — |
| 10 | 018, 013, 014, 015 | Babylon, Unity e Unreal copiam da Godot; F5 compara e decide | — | — |

- **Fatias sem dependência:** a fatia 3 não depende das outras e pode andar em paralelo à 1 e à 2.
  A 4 (060) só depende da 3 (feita), e a 5 (059) de nenhuma.
- **Limite de 7 globos e foco (decisão do mantenedor em 14/12/2026, depois das capturas da 060):**
  o foco passa a ser só o modo de simulação de sorteio inspirado em reais. Até 7 globos em linha reta,
  com a interface de cada globo (mais que isso, os resultados não cabem na tela), dentro do estúdio
  de hoje. O estúdio nunca limita as opções: acima de 7, o modo roda sem estúdio, em anel ou arco à
  escolha do usuário, até existir o estúdio dinâmico (TASK-RF-061, futuro: chão, telão e pilares
  acompanham a quantidade de globos; limite acima de 10 para o benchmark e o produto final).
- **Ordem com o mantenedor:** o mantenedor mede o Bevy depois da 2 e da 5, e o Bevy com a Godot no
  desktop depois da 8.

### 14.4 Decisões em aberto para o Portão 1 de cada fatia

- **020:**
  - **Presets do app normal:** Show Máx, Equilibrado e Base ficam no app normal, ou o painel [G]
    passa a ter só Mínima, Média, Alta e Personalizado? Recomendação: uma régua só no painel inteiro,
    com o Show Máx de hoje como ponto de partida do Personalizado.
  - **Faixas das forças:** as dos holofotes, da luz de área e do neon como multiplicador de 0 a 3
    sobre o valor da cena, padrão 1.
- **022:** com o limite de 7 em linha (060), o roteiro de medida usa as câmeras fixas; o globo k roda
  o caso de referência k, com k de 1 a 7.
- **REF-008:**
  - conferir no `.blend` se algum parafuso é peça de encaixe que a física ou os testes usam;
  - o `pino_trava` é colisor e fica;
  - aposentar os `.glb` antigos é ato destrutivo e pede confirmação.
- **RF-059:** só o chão nivelado (Y = 0), sem degraus e sem relevo, com os LEDs do palco no mesmo
  contorno, embutidos rente ao chão; HDR e luzes ficam. Estúdio maior e limites da câmera pelo
  tamanho do estúdio vão para a RF-061.
- **RF-060:** decidida em 14/12/2026: 7 em linha. Medidas da onda 1 (10 mesas, sem estúdio): mesa de
  0,82 × 1,10 m e 2,07 m de altura; anel de 10 com 2,29 m de raio e câmera a 6,7 m; arco de 150° com
  a câmera a ~12 m. Ficam como dado de partida da RF-061.
- **017:** a interface mobile first (maior no celular, mesma proporção da tela no PC e no celular)
  e o celular deitado, registrados nos achados da 017.

### 14.5 Como retomar numa conversa nova

1. Ler esta seção e a ficha da fatia (o `.json` em `docs-mentor/tarefas/abertas/`), e trazê-la da
   reserva com `node mentor.mjs task puxar <ID>`.
2. Carregar a skill `planejamento` e fazer o planejamento individual da fatia, com o Portão 1 do
   mantenedor antes de executar.
3. Trabalhar no ramo `task/<ID>`; só documentação vai direto na main.
4. Benchmark só pelo botão Medir; o mantenedor mede.

<!-- mentor:plano:fim -->

# Plano da fatia TASK-SPIKE-028 · Unreal 5.9 Desktop (Portão 1 aprovado em 18/12/2026)

A TASK-SPIKE-014 era XG e juntava desktop e Android. Seguindo o que a Unity fez (025 desktop, 026 Android,
027 web), ela foi fatiada em 028 (desktop Linux) e 029 (Android). Esta fatia usa a 025 como molde e leva o
Unreal ao nível do app Bevy: carga completa, Personalizado e 6 medidas oficiais.

## 1. Descoberta (18/12/2026)

- **UE 5.9.0 instalado** (build 61469031, `++UE5+Release-5.9`, 83 GB) em
  `/run/media/thiagorod/HD-Ubuntu/repo-outros-ubuntu/Engines/UnrealEngine_5.9.0`, com o toolchain próprio
  `v26_clang-20.1.8-rockylinux8` (compila C++ sem `clang` no sistema). O editor já abriu na máquina
  (`UEIntroProject`) com `SDL_VIDEODRIVER=x11`.
- **Plugins presentes:** `PythonScriptPlugin` (importação sem janela) e Interchange com `GLTFCore`. Fontes do
  renderizador com `Lumen`, `MegaLights`, `VirtualShadowMaps` e `VolumetricFog.cpp`.
- **Máquina:** 14 GB de RAM (7 GB livres na descoberta), 12 threads, 201 GB livres no HD.
- **Auditoria pendente:** `benchmark/CAPACIDADES_ENGINES.md` seção 2.5 "pendente"; `aa_melhor.unreal` =
  `a_confirmar` em `benchmark/contrato/painel.json`.
- **Reuso:** ABI de vários globos de `benchmark/nucleo_nativo/include/nucleo_nativo.h` (`nn_*_slot`), GLBs
  enxutos de `assets/sorteio/`, `bola.json` e `glifos_sdf.png`, `painel.json` v4, `registro.schema.json` (já
  aceita `"unreal"`), `servir.mjs`, `registro.mjs`, `calibracao/comparar.mjs`, `atalhos.mjs` e
  `microteste/cpp/microteste.cpp`.

## 2. Escopo

**Entra:** tudo o que a skill `paridade-benchmark-engines` lista para o desktop: 1 a 7 globos (Q/E); BolaSDF
com 420 bolas em 1 draw call; acrílico transparente; as 5 câmeras v4 com limites do estúdio; CAM 2 e TVs 2D;
placar G1..G7 animado; barra superior e modais [K], [I], [N], [G]; tema claro e escuro; áudio; 100% dos
atalhos; presets Mínima, Média e Alta; Personalizado com todos os exclusivos reais e prova A/B; Espaço e R
com o roteiro de 70 s; registro v1 por POST, com `registro.mjs gravar` sem servidor; calibração escuro e claro
em ±5%; atalhos `.desktop`; microteste C++ conferido contra o Rust.

**Fica fora:** Android (TASK-SPIKE-029), web (achado da seção 9) e regras do produto (E12).

## 3. Ondas

| Onda | Entrega | Ponto de parada |
|---|---|---|
| 0 · Ambiente | projeto C++ vazio compila; o editor importa um GLB pelo Python sem janela; `BuildCookRun` gera o executável Linux; RAM, tempo e disco medidos | travou por memória duas vezes: parar e trazer opções |
| 1 · Auditoria doc-first | seção 2.5 do `CAPACIDADES` com classes e cvars conferidas no disco; `aa_melhor.unreal` (TSR; trocado para TAA na decisão de 19/12, ver onda 1); `api_nativa.unreal` dos exclusivos (Lumen GI, Lumen Reflections, VSM, MegaLights, lens flare, film grain…) | `painel.json` só depois da auditoria |
| 2 · Núcleo | física pela ABI, cena, bolas instanciadas, câmeras, presets comuns, Espaço e R, registro | medida Alta 1g válida |
| 3 · Carga e Personalizado | TVs, CAM 2, placar, áudio, interface completa, exclusivos com prova A/B, calibração | capturas inspecionadas |
| 4 · Medida | o mantenedor grava 1g e 7g × Mínima, Média e Alta | validação manual |

## 4. O que muda

- `benchmark/engines/unreal/preparar.mjs` (novo): compila o `nucleo_nativo`, copia assets e JSONs, roda a
  importação; `--exportar` chama `RunUAT BuildCookRun` e põe o executável em `exportado/linux/`.
- `benchmark/engines/unreal/.gitignore` (novo): Binaries, Intermediate, Saved, DerivedDataCache, Content
  gerado e exportado. Fica local para não tocar o `.gitignore` da raiz durante o paralelo.
- `benchmark/engines/unreal/projeto/E11Unreal.uproject` e `Config/Default{Engine,Game,Input,Scalability}.ini`
  (novos): Vulkan SM6, regra de DPI, Enhanced Input, Python, Interchange e glTF ligados.
- `benchmark/engines/unreal/projeto/Source/E11Unreal/` (novo, C++): `FisicaNativa` (a `.so` como ThirdParty
  com `RuntimeDependencies`, sem marshalling), `PrincipalSorteio`, `Bolas`
  (`UInstancedStaticMeshComponent` com `PerInstanceCustomData` r, g, b, número), `Cameras`,
  `EfeitosUnreal` (PostProcessVolume e cvars), `PainelUI` (UMG montado em C++, sem `.uasset`), `Tv2d` e
  CAM 2 (`SceneCaptureComponent2D` 320×200, meia taxa, só ativa na captura ou [V]), `Placar`, `Audio`,
  `MedidaBenchmark` (módulo HTTP).
- `benchmark/engines/unreal/projeto/Source/E11Shaders/` e `Shaders/BolaSDF.ush` (novos): o shader da bola
  em HLSL como texto; o nó Custom faz `#include "/E11/BolaSDF.ush"`.
- `benchmark/engines/unreal/ferramentas/importar.py` (novo): importa `globo_stresa_th.glb`,
  `estudio_tv.glb`, o HDR e os OGG pelo Interchange e cria os materiais BolaSDF e acrílico. Os `.uasset` saem
  dele e ficam fora do git.
- `benchmark/resultados/unreal/desktop/*.json` (novos) e `docs-mentor/skills/unreal-5-9-benchmark/` (nova,
  exigida pela skill de paridade).
- **Compartilhados com a TASK-SPIKE-027, só na onda final** (seção 7): `benchmark/contrato/painel.json`,
  `benchmark/CAPACIDADES_ENGINES.md`, `benchmark/PARIDADE_ENGINES.md`, `README.md`, `.gitignore` da raiz,
  `benchmark/resultados/indice.json`, `benchmark/atalhos/atalhos.mjs`, `benchmark/registro.test.mjs` e
  `node mentor.mjs gerar`.

## 5. Critérios de aceite

1. `node benchmark/engines/unreal/preparar.mjs --exportar` gera `e11-unreal` (Linux, Shipping) sem erro, a
   partir de um clone limpo.
2. Digests de referência dos slots 1 a 7 conferem dentro do app, com 0 esperas.
3. Paridade com a checklist da `paridade-benchmark-engines`, com capturas do executável final inspecionadas.
4. Todo exclusivo com `tem.unreal=true` tem `api_nativa.unreal` e prova A/B;
   `node --test benchmark/registro.test.mjs` passa.
5. `node benchmark/calibracao/comparar.mjs` escuro e claro rodado contra o Bevy, com a diferença por região
   registrada na narrativa. **Reescrito em 19/12/2026 (decisão do mantenedor):** era "dentro de ±5%"; virou
   registro, sem meta, porque o UE é a referência visual e não se limita ao Bevy.
6. 6 medições oficiais válidas no esquema v1.
7. `node mentor.mjs task gates TASK-SPIKE-028` roda os gates declarados do produto.

## 6. Alternativas profissionais

| Decisão | Escolha | Por que não as outras |
|---|---|---|
| Assets | importar pelo Python sem janela; `.uasset` fora do git | versionar `.uasset` incha o repositório e cria segunda fonte além do GLB; glTF em tempo de execução (glTFRuntime) é dependência de terceiros |
| Interface | UMG montado em C++ | Blueprint e Widget `.uasset` são binários fora do git; Slate puro dá mais trabalho e não traz escala DPI de graça |
| Física | ABI C chamada direto do C++ | Chaos recusado pela ADR-008 e pelas diretrizes das ADRs de contato |
| Build medido | Shipping | Development mede overhead de depuração; se o Shipping cortar o tempo de GPU, `null` com o motivo |
| Nanite e LOD | mérito da engine (decisão 14.1-5) | o acrílico translúcido não entra em Nanite; a auditoria registra |

## 7. Trabalho paralelo com a TASK-SPIKE-027 (Unity web)

Alinhado em 18/12/2026 pelo protocolo `.mentor/processos/trabalho-paralelo.md`:
- cadastro da 028 e 029 na main (`5b676ba`) e `versionamento.worktree_por_tarefa: true` (`eaeefc8`);
- 027 em `../motor_fisica_bolas-wt/TASK-SPIKE-027` (ramo `task/TASK-SPIKE-027`); 028 em
  `../motor_fisica_bolas-wt/TASK-SPIKE-028` (ramo `task/TASK-SPIKE-028`);
- **só da 027:** `benchmark/engines/unity/**`, `benchmark/servidor/web/unity/**`, `benchmark/servidor/servir.mjs`
  (porta 8093) e `docs-mentor/skills/unity-6-7-urp-benchmark/**`;
- **só da 028:** `benchmark/engines/unreal/**`, `benchmark/resultados/unreal/**` e
  `docs-mentor/skills/unreal-5-9-benchmark/**`; a 028 não roda o `servir.mjs` durante o desenvolvimento;
- **compartilhados:** só na onda final, depois de `git merge main`, uma integração por vez.

## 8. Proporcionalidade, decisões, habilidades e avaliação

- **Proporcionalidade:** pediram a tarefa do UE desktop; a 014 foi fatiada e a 028 tem o tamanho da 025. Os
  artefatos novos são os que a Unity precisou, mais o importador Python, porque o Unreal não importa GLB em
  tempo de execução sozinho.
- **Decisões aplicáveis:** ADR-007 (cargo em `target/lab-nativo`), ADR-008 (núcleo Rust e determinismo),
  ADR-009 (`benchmark/engines/unreal/`), ADR-011 (pose do globo só no desenho), contrato v4 e seção 14.1
  (justiça só na base).
- **Habilidades:** `paridade-benchmark-engines`, `planejamento`, `unity-6-7-urp-benchmark` (molde de
  estrutura), `physics-test-validator` (digests); lacuna: `unreal-5-9-benchmark`, criada aqui.
- **Avaliação:** planejamento M (alta); execução H M / IA G, complexidade muito alta, dimensão dominante
  incerteza (primeiro UE no projeto, C++ e shaders com 14 GB, importação sem janela); perfil avançado, effort
  alto.

## 9. Riscos e achados

- **RAM de 14 GB:** limitar `MaxParallelActions` e ShaderCompileWorkers; primeiro cozimento lento. A onda 0
  mede antes de tudo.
- **Disco:** DerivedDataCache e Saved podem passar de 20 GB; ficam no HD, fora do git.
- **Wayland:** o executável usa X11 como o atalho do editor.
- **Achado · o UE 5.9 tem web:** `Engine/Platforms/Wasm` com binários e `Docs/SupportMatrix.md` (preview
  WebGPU, tiers mobile forward e deferred, sem Nanite, VSM nem ray tracing; no Chrome Linux só com flags e
  tier mobile). Contradiz a decisão 11 do épico ("Unreal sem web"). Fora desta fatia; o mantenedor decide se
  vira F4c.
- **§6 do núcleo:** segurança e dados pessoais: nada encontrado.

## Registro de execução

### Onda 0 · Ambiente (18/12/2026) — passou

| Passo | Tempo | Pico de RAM | Resultado |
|---|---|---|---|
| `Build.sh E11UnrealEditor Linux Development -MaxParallelActions=4` | 1 min 55 s | 2,1 GB | módulo C++ do editor compilado |
| `UnrealEditor-Cmd -run=pythonscript -script="ferramentas/importar.py <cena>"` | 1 min 03 s | 2,75 GB | `globo_stresa_th.glb` e `estudio_tv.glb` viraram 279 assets (106 + 173) em `/Game/Gerado`, 23 MB, fora do git |
| `RunUAT.sh BuildCookRun -platform=Linux -clientconfig=Shipping -cook -stage -pak -archive` (`-UbtArgs=-MaxParallelActions=4`) | 6 min 44 s | 3,8 GB | `exportado/Linux/E11Unreal.sh`, 695 MB; abriu com X11 e rodou 20 s sem falha até o timeout |

- **Memória:** com 4 ações em paralelo, nenhum passo passou de 3,8 GB. O risco dos 14 GB não se confirmou na onda 0.
- **Disco do projeto:** `Saved` 1 GB, `Intermediate` 860 MB, `exportado` 695 MB; todos no `.gitignore` local.
- **Armadilhas:**
  - o cozimento grava `projeto/Build/Linux/FileOpenOrder/*.log`; entrou no `.gitignore` local;
  - o Shipping não grava log; a confirmação do RHI (Vulkan SM6) fica para a onda 2, num build Development ou
    por `stat`/registro próprio;
  - a linha `unreal.log` do importador não apareceu no log do commandlet; a conferência foi pela contagem dos
    `.uasset`.

### Onda 1 · Auditoria doc-first (18/12/2026) — passou

A instalação é de código-fonte (`UnrealEngine_5.9.0`, changelist `61469031`). A matriz foi conferida no
código: `FPostProcessSettings` (`Engine/Classes/Engine/Scene.h`), enums de `EngineTypes.h` e a definição de
cada cvar no `Renderer`/`RenderCore`. O resultado completo, com classe, cvar e arquivo de cada chave, está na
skill nova `docs-mentor/skills/unreal-5-9-benchmark/SKILL.md`. É arquivo só desta fatia. A cópia em
`.agents/` e `.claude/` (`mentor gerar`) fica para a onda final.

**Resumo por chave do contrato v4:**

- **Comuns:** todas existem no deferred de desktop. Duas exceções estão nas opções do `aa` e do
  `tonemapping`, logo abaixo.
- **Exclusivos já no contrato:**
  - sim: `escalonador` (TSR), `lens_flare` (`LensFlareIntensity`), `film_grain` (`FilmGrainIntensity`);
  - sim, a provar no A/B: `ssr_alta_qualidade` (`r.SSR.Quality=4` + `r.SSR.Temporal=1`);
  - não: `sdfgi`, `ssil`, `gi_surface_cache`, `brilho`, `nitidez_cas`.
- **Candidatos com chave própria (fora dos presets):** `lumen_gi`, `lumen_reflexos`, `sombras_virtuais`,
  `bloom_convolucao`, `exposicao_local`.
- **Fora do painel:** MegaLights (experimental, exige RT por hardware) e SSGI (Deprecated).

**Divergências com o contrato v4 (para a onda final, depois do `git merge main`):**

| Item | Contrato hoje | Código da 5.9 | Proposta |
|---|---|---|---|
| `aa.opcoes_tem.smaa.unreal` | `false` | `AAM_SMAA` (5) existe e roda no deferred | `true` |
| `aa` opção `msaa` no Unreal | implícito `true` | MSAA só no renderizador forward de desktop | `opcoes_tem.msaa.unreal = false` no desktop (volta no Android) |
| `aa_melhor.unreal` | `a_confirmar` | TAA (2) e TSR (4) são métodos diferentes | `taa`, como no Unity (o STP de lá também fica no escalonador). Muda o plano, que dizia TSR: **aprovado em 19/12** |
| `nitidez_cas.unreal` | `a_confirmar` | `Sharpen` é máscara de borda no tonemapper, não CAS | `false` |
| `tonemapping` `agx`, `reinhard` | `a_confirmar` | não existem | `false` |
| `tonemapping` `filmic` | `a_confirmar` | `ETonemappingMethod::Filmic` | `true` |
| `tonemapping` `aces` | implícito | `StandardACES` (ACES 2.0; `r.HDR.Aces.Version=1` = 1.3) | `true`, com ACES 1.3 para ficar perto do "ACES Fitted" |
| `tonemapping` `nenhum` | implícito `true` | não há método; o ShowFlag desliga o passe inteiro | `false` |
| `deband.tem.unreal` e a nota | `true`, citando `r.Tonemapper.GrainQuantization` | essa cvar não existe na 5.9; o pontilhado é fixo | `false` (fora do painel) e nota corrigida; ver a decisão 1 |
| `filtro_sombras.opcoes_por_engine.unreal` | ausente | `r.ShadowQuality` 1 a 5 | `{"maximo": "Máximo (5)", "alto": "Alto (4)", "medio": "Médio (3)", "baixo": "Baixo (2)", "duro": "Sem filtro (1)"}`; PCSS fica fora (experimental) |
| `lens_flare`, `film_grain`, `escalonador`, `ssr_alta_qualidade` | `false` / TSR | ver acima | `true` com `api_nativa.unreal`, depois do A/B |

**Decisões do mantenedor (19/12/2026):**

1. **Deband no Unreal:** fica o padrão da engine, sempre ligado, e a chave **não aparece no painel** do
   Unreal (`deband.tem.unreal = false`). Nada de cvar de sobrescrita. Na onda final:
   - a nota do `deband` diz que o Unreal aplica o pontilhado sempre, no tonemapper, sem chave;
   - a Média e a Alta (`deband: true`) ganham uma exceção nomeada para o Unreal, porque a regra dos presets
     só liga o que as cinco engines têm;
   - na Mínima, o Unreal roda com o pontilhado, e as outras sem. O custo é o do passe do tonemapper, que
     roda de qualquer jeito. A diferença fica escrita na exceção.
2. **`aa_melhor.unreal = taa`** (`AAM_TemporalAA`), como no Unity. O TSR fica no `escalonador`.
3. **Lumen:** medir a Mínima com e sem `r.GenerateMeshDistanceFields` na onda 3, antes de expor `lumen_gi` e
   `lumen_reflexos`.

**Armadilhas para a onda 2:**

- o preset tem de fixar `r.AntiAliasingMethod`, porque o padrão do código é TSR;
- a Scalability reescreve as cvars de qualidade: fixar os grupos `sg.*` antes de aplicar o preset;
- o lens flare só aparece com o bloom ligado (`bLensFlareEnabled = bBloomEnabled && ...`).

**Por que nada mudou em arquivo compartilhado:** pela divisão combinada com a 027 (seção 7), o
`CAPACIDADES_ENGINES.md` §2.5 e o `painel.json` recebem a tabela acima só na onda final.

### Onda 2 · Núcleo (19/12/2026) — passou

**Base pronta:**

| Passo | Resultado |
|---|---|
| `preparar.mjs` | compila o `nucleo_nativo`, copia os dados (`Content/E11Dados`, fora do `.pak` por `DirectoriesToAlwaysStageAsNonUFS`) e as fontes (`Saved/E11Fontes`), extrai a hierarquia dos nós dos GLBs, compila o editor, importa e confere a importação; `--exportar` gera o Shipping |
| Ponte C++ | `FisicaNativa.h` (cabeçalho do repositório + `.so` em `ThirdParty/`, `RuntimeDependencies`); `DT_NEEDED` só com o nome e rpath `${ORIGIN}` |
| Microteste `-run=ConferirNucleo -globos=7` | **7 de 7 digests iguais à referência** em 35,5 s, r ≈ 0,52 com os 7 em paralelo; 63 s de processo, pico 2,7 GB |
| Importação | 80 malhas do globo e 156 do estúdio no espaço local, 26 + 15 materiais, o HDR como `TextureCube`; o mapa malha → asset sai em `globo_malhas.json` e `estudio_malhas.json` |

**Armadilhas:**

- **A `.so` do Rust sai sem `DT_SONAME`.** Sem ele, o linker do UBT grava o caminho absoluto no `DT_NEEDED`, e o
  pacote só abre nesta máquina. Por isso o `preparar.mjs` compila com `cargo rustc ... -C link-arg=-Wl,-soname`.
  O perfil é o `--release` simples, como na Unity e na Godot.
- **A importação padrão "assa" o nó na malha** (`bBakeMeshes = true`), e a peça perde o pivô. O importador passa um
  `InterchangeGenericAssetsPipeline` com `bake_meshes = False` por `InterchangePipelineStackOverride.add_pipeline`.
  Com o override:
  - os assets vão direto para `/Game/Gerado/<Sub>/`, sem as subpastas `StaticMeshes` e `Materials`;
  - cada asset tem o nome da **malha** do glTF, com `.` virando `_`, e não o nome do nó;
  - quando o nome colide com o de um material, o asset ganha sufixo (`pedestal1`, `estrutura1`). Daí o mapa
    explícito em vez de adivinhar no C++.
- **O `UnrealEditor-Cmd` sai com 1 mesmo com a importação completa**, porque o glTF do Interchange loga erro em
  `MF_ClearCoat_Body` (sem `AlphaMode`). O sucesso é o marcador `importado.json` escrito no fim do script.
- **Reimportar com outro pipeline deixa as duas estruturas misturadas.** `Content/Gerado` foi apagado (é saída
  gerada, fora do git) e importado do zero.
- **O `print()` do Python aparece no log do commandlet; o `unreal.log()` não.**
- **A cena do E2 (`.mentor-saidas/...`) não existe no worktree**, só na pasta principal. O `preparar.mjs` a procura
  pelo `git --git-common-dir`.
- **Eixos glTF → Unreal** (`GLTFCore/Private/GLTF/ConversionUtilities.h`): posição `(x, z, y)`, em centímetros;
  quaternion `(-qx, -qz, -qy, qw)`.

**Cena e bolas (19/12/2026, tarde):**

| Item | Estado |
|---|---|
| Estúdio e globo pelos nós do glTF (`E11Cena`, `AE11Principal`, `AE11GameMode`) | feito; eixos e pivôs certos |
| Peças animadas (roda, agitador, catraca, pino, pistão e mola) | feito; porte de `AplicarPosesPecas` |
| 420 bolas num `InstancedStaticMeshComponent`, `M_BolaSDF` com `BolaSDF.ush` | feito; número e paleta por final conferidos na câmera da catraca |
| Física pela ABI, 1 a 7 slots, Espaço inicia, R reinicia, 1 a 5 trocam a câmera | feito |
| Luzes do `cena.json` (spot e ponto em candela, área em nits) e IBL do HDR | feito; os feixes de show ficam apagados até a chave de neblina |
| Exposição manual com `bias = log2(fator_linear)` | feito; conferida no fonte e por A/B (−4 EV escurece) |
| Vulkan SM6 | confirmado no log: `Vulkan RHI ShaderPlatform for SM6: VULKAN_SM6` |

Armadilhas desta etapa, do SKILL (itens 12 a 17): Nanite ligado por padrão, pipeline glTF fora da pilha substituta,
textura do telão detectada como normal map, cache de shader frio na primeira execução, fator 1,2 da exposição e chaves
`TSharedString` no JSON.

**Decisão do mantenedor (19/12/2026):** o Bevy tem a melhor aparência hoje, mas nenhuma engine limita o UE, e as
calibrações das outras não são regra. Os modos "claro" e "escuro" serão refeitos como **quantidade de luz**: o
escuro tem menos luzes e destaca os feixes volumétricos. O tema de cores por papel do `cena.json` foi erro de
interpretação, porque mexeu nos materiais e deixou partes brancas. Por isso o UE usa os materiais do glTF como
vieram (leitura errada, corrigida na manhã seguinte: ver "Cores numa versão só"), e só o emissivo é convertido (dividido pelo fator, ganho 1 = semântica do Bevy, `-emissivo=<g>`). O
mantenedor vai calibrar no UE as duas versões, e o UE passa a ser a referência visual das outras engines.

**Painel de luz e modo claro/escuro (19/12/2026, noite):** o mantenedor achou bom o print com tudo em 1×
(`cap_tex_final`) e o chamou de meio-termo entre claro e escuro. Esse ponto virou a referência, e os dois modos
saem dele só pela luz.

- **Painel `[G]` em Slate** (`E11Painel.h/.cpp`): lê o `painel.json` e mostra só as chaves já ligadas, com os
  grupos e rótulos do contrato. Liga vira ON/OFF, escolha cicla e valor tem − e +. As chaves de valor ficam
  guardadas por tema, e tudo grava em `Saved/E11Painel.json`. O ponto de partida é o preset inicial do desktop
  (Alta). Os botões não pegam foco, então as teclas seguem indo para o jogo. `G` abre e fecha o painel.
- **Chaves ligadas:** Modo Estúdio, Área (RectLight), Área Força, Holofotes Força, Feixes Volumétr., Sombras
  Holofote, LEDs Neon Globo, Neon Força, Cor LED Principal e Secund., IBL (HDRI), IBL Força e Exposição.
- **Base por tema** (`BaseTema` em `E11Principal.cpp`, em múltiplos do `cena.json`): o claro põe mais
  preenchimento, e o escuro tira preenchimento e baixa o emissivo do telão, que é a luz da tela e não a cor do
  material. No escuro, o softbox direito e o telão ficam com a cor do LED, como no app; no claro, ficam brancos.
  Os valores são o ponto de partida do mantenedor e vão para `painel.json → calibracao.unreal` na onda final.
- **Ajuste fino de exposição por tema:** o padrão comum é +0,5 EV. O ajuste do Unreal é −0,5 no escuro, para a
  Exposição ficar em 0, o ponto do print aprovado. No claro é −1,0, porque ele tem mais luz e o piso branco
  estourava: com os primeiros múltiplos (1,6× no IBL e 1,3× nos holofotes e na área), 30% da imagem saturava,
  contra 19% no print aprovado. Ficou em 24%, com IBL 1,25×, área 0,75× (a área branca rende mais que a ciano)
  e −0,5 EV. O escuro tem 0,1% saturado. O resto da calibração fica com o mantenedor, no painel.
  O escuro mudou depois, com os feixes (ajuste −1,5; ver abaixo).
- **Feixes de show:** primeira tentativa sem feixe visível; resolvido na madrugada seguinte (abaixo).
- **Diagnóstico** (não entra em preset): `-tema=claro|escuro`, `-feixes`, `-painel` (a captura sai com o
  painel) e `-neblina=<densidade>`, além de `-luzes=` e `-sem_ceu`.

**Feixes e chaves sem efeito (19/12/2026, madrugada).** Decisão do mantenedor no começo desta etapa: cada
engine tem as próprias intensidades, ajustadas no olho; o preset é comum só no que liga, não no valor. Pedido:
"siga com os feixes e valores que não mudam nada visualmente ainda".

- **Por que os feixes não apareciam** (três causas, confirmadas por captura isolada):
  1. **Todas as luzes espalhavam na neblina.** O `VolumetricScatteringIntensity` padrão é 1 em toda luz e no
     SkyLight, e o ar virava uma névoa clara que lavava o estúdio. No app, só os dois holofotes de show têm
     `VolumetricLight` e o ambiente da neblina é 0 (`graficos_ui.rs`, `VolumetricFog { ambient_intensity: 0 }`).
     Agora só `show_esq` e `show_dir` espalham (força `intensidade_luz` 10,5), e o céu não espalha.
  2. **Densidade 23 vezes menor.** O Unreal guarda `FogDensity / 1000` por cm (`SceneCore.cpp`,
     `FExponentialHeightFogSceneInfo`), e o Bevy usa extinção por metro = densidade × (absorção + espalhamento).
     A densidade do `cena.json` (0,03) entrava direto. Agora `FogDensity = 0,03 × (0,008 + 0,42) × 10 = 0,128`,
     o albedo é espalhamento / extinção na cor da neblina, e a queda com a altura é 0 (o volume do app é uma caixa
     uniforme). O modo escuro multiplica a densidade por 4 (no olho, para o feixe aparecer sobre o fundo azul); o
     claro, por 0,6.
  3. **O filtro de diagnóstico enganava:** `FParse::Value` para na vírgula por padrão, então `-luzes=show_esq,show_dir`
     acendia só a primeira. O dourado parecia quebrado; era o filtro. Agora com `bShouldStopOnSeparator = false`
     (vale também para `-cfg=`).
  Testado e descartado: sombra do holofote cortando o feixe (`-diag_show_sem_sombra` e VSM desligado não mudaram
  nada) e falta de suporte (`r.VolumetricFog` = 1 no Epic; a injeção de luz local está em `VolumetricFog.cpp`).
- **Escuro recalibrado para os feixes** (ponto de partida): luz de área 0,12× (isolada, era a que mais clareava o
  plano geral), banhos 0,3× (separados dos holofotes de show, que ficam em 1×), exposição com ajuste −1,5 (o painel
  mostra −1,0). Branco estourado: 0,0% no escuro com e sem feixes (média 83 e 74); o claro segue em 23% com ou sem
  feixes. Métrica: pixels com os três canais ≥ 250 (`lum.py` no rascunho da sessão).
- **Medida chave a chave** (base × uma chave mudada, câmera geral, 1600×900; ruído entre duas bases: 0,2% dos
  pixels com diferença > 8): Área 65%, Área Força 58%, Holofotes Força 71%, Sombras 7%, Cor LED Principal 75%,
  Secundária 30%, IBL 27%, IBL Força 60%, Exposição 99%, Feixes 45%. **Sem efeito:** LEDs Neon Globo e Neon Força
  (0,5% e 0,4%).
- **Neon:** o material do friso tem a cor da luz na cor base, então aceso pela cena ele parecia ligado mesmo com
  o emissivo em 0 (o app tem o mesmo efeito). Com o neon desligado, a cor base do friso cai a 8% (LED apagado);
  ligado, volta. Só nos papéis `neon_globo_*`, os LEDs do estúdio não mudam. Agora o friso apaga de verdade.
- **Chaves novas no painel**, com o efeito medido do mesmo jeito (claro, câmera geral; ruído 0,2%): VSync,
  Sombras Contato (0,5%: traço de 0,05 da tela nas luzes com sombra, sutil por natureza), Rugosidade Piso (3,8%;
  padrão 0,18 do glTF nos dois temas, para o material não mudar com o tema; o contrato tem 0,08/0,18), Reflexos SSR
  (9,3%; desligado = `ReflectionMethod::None`), Oclusão SSAO (25%), Modo AA (Off 3,2%, FXAA 3,2%, TAA), Tonemapping
  (Filmic 94%), Bloom (24%) e Bloom Força (55% entre 1× e 3×), Foco DOF (7,9% de perto, f/2,8 com foco no alvo da
  câmera a cada quadro), Motion Blur, Vinheta (41%), Aberração Crom. (11%), Saturação (35%), Contraste (59%),
  Resolução (3,7% a 50%) e Escalonador (2,6% em Desempenho; TSR, que passa a ser o AA, com 67% ou 50% da escala).
- **Motion Blur não aparecia** porque as bolas eram atualizadas com teleporte (`BatchUpdateInstancesTransforms(...,
  bTeleport = true)`), sem pose anterior e sem vetor de movimento. Agora sem teleporte no quadro a quadro (a
  montagem segue com teleporte). Com o globo girando (captura aos 12 s), as pás e as bolas borram. De quebra, o
  TAA passa a ter vetor de movimento nas bolas.
- **Opções conferidas no 5.9:** Tonemapping só ACES e Filmic (`ETonemappingMethod`; AgX e Reinhard não existem,
  e "Nenhum" também não). AA sem MSAA (só no renderizador forward; o projeto é diferido) e sem SMAA. O painel
  mostra só essas, e um valor gravado que a engine não tem cai na primeira opção. O "melhor" da Alta vira TAA.
- **Fora do painel na primeira passada:** Estúdio, Filtro Sombras, Nitidez CAS e as exclusivas. A decisão
  seguinte do mantenedor reverteu isso (parágrafo abaixo).
- **Capturas sem janela:** `-RenderOffscreen` captura igual à janela (0,2% de diferença, o ruído). Com janela,
  o jogo prende o mouse; um clique fora pede para fechar e a captura se perdia ("Closing by request" no log).
- **Diagnóstico novo** (não entra em preset): `-cfg=id:valor,id:valor` muda qualquer chave sem gravar.

**Painel completo, piso e o jogo morto (19/12/2026, manhã).** Três falas do mantenedor: "nada configurável de
config de vídeo fica fora do painel, apenas desligado se não for comum dos presets"; o claro "é apenas mais luzes
ligadas, mais brilho, saturação, etc." (nas outras engines o claro pinta o chão de branco, "algo mal feito"); e o
jogo que não abria, morto (`Killed`) logo depois do `LogWGSLShaderCompiler: Tint in process`.

- **Jogo morto:** não é defeito do jogo. Nesse ponto ele carrega os shaders e passa uns 55 s sem escrever no
  log; o pico de uma execução é de 2,9 GB (`/usr/bin/time -v`). A sessão estava com 12,4 de 14,9 GB ocupados e
  6,8 GB de swap, com o `systemd-oomd` ativo (limite de pressão de memória de 50% na fatia do usuário): o sistema
  matou o processo mais novo. O mesmo comando, logo depois, abriu e fechou normalmente (saída 0).
- **Piso branco no centro:** o glTF traz as cores do **modo claro** do Bevy: piso 0,24/0,28/0,35, pódio
  `podio_resina_clara` 0,86/0,88/0,91 e `podio_degrau_claro` 0,68/0,72/0,78 (`ferramentas/blender/gerar_estudio_tv.py`,
  desde a RF-033). O UE usava essas cores, e era o erro a não repetir.
- **Cores numa versão só (correção do mantenedor):** "o chão padrão é da cor do chão do Bevy no modo escuro";
  as cores ficam iguais nos dois temas e só a iluminação muda. O UE aplica agora, em `MaterialFisico`, o
  `tema.materiais` do `cena.json` (as cores do modo escuro do Bevy, `graficos_ui.rs`, `PapelMaterialCena`) nos
  papéis piso, pódio (topo e base), parede, teto, ripado e arco: `BaseColorFactor`, `RoughnessFactor`,
  `MetallicFactor`, `ClearCoatFactor` e `ClearCoatRoughnessFactor` da biblioteca glTF do Interchange. A rugosidade
  do piso tem padrão 0,08 nos dois temas, e o verniz acompanha (rugosidade × 0,55, entre 0,03 e 0,25, como o app).
  LEDs, neon, telão e softbox seguem com cor e força do painel. Com o piso escuro e polido, o claro estourava 12,5%
  da tela no reflexo do softbox: a área do claro caiu de 0,75 para 0,22 e a exposição dele para −1,5 EV (a mesma
  do escuro). Medido: escuro com brilho médio 63 e 0% estourado; claro com 119 e 0,3%. Os efeitos das chaves
  medidos antes desta correção foram feitos com as cores do glTF.
- **Estúdio (contrato):** o modo só chão do app (`src/sorteio/mod.rs`): chão fosco de 10 × 8 m a −0,02 m e
  duas direcionais apontadas para o globo, 9000 lx com sombra e 4000 lx sem. Some o estúdio com todas as luzes
  dele e a neblina. O fundo é cinza como o `clear_color` do app (0,22/0,24/0,28): uma segunda neblina, opaca,
  que começa a 1 km e só pinta o fundo; ganho 2 dá (57, 65, 79) na tela contra (56, 61, 71) do app.
- **Filtro Sombras (contrato, opções do Unreal):** Suave, Médio e Duro = 8, 4 e 0 raios do SMRT nas sombras
  virtuais e `r.ShadowQuality` 5, 3 e 1 nos mapas de sombra. Na Unreal entra com `DefinirOpcoes`, porque o
  contrato não lista opções para ela (onda final).
- **Exclusivas do contrato ligadas:** SSR Alta Qualidade (`ScreenSpaceReflectionQuality` 100 e
  `r.SSR.Temporal`), Lens Flare (`LensFlareIntensity`), Film Grain (`FilmGrainIntensity` 0,3).
- **Exclusivas só do Unreal** (grupo Exclusivo, desligadas): Sombras Virtuais (`r.Shadow.Virtual.Enable`; o
  projeto é SM6), GI em Tela (SSGI, marcado *Deprecated* no 5.9, mas existe e funciona), Bloom Convolução
  (`BM_FFT`), Exposição Local (contraste local 0,8), Exposição Auto (histograma), Nitidez (`Sharpen`, a máscara
  de borda do tonemapper, com o nome dela e não como CAS), Ganho de Cor (`ColorGain`), Gama (`ColorGamma`),
  Temperatura (`WhiteTemp`) e Limite FPS (`t.MaxFPS`).
- **Grupo Qualidade (escalabilidade):** os nove `sg.*` do menu de vídeo do Unreal (distância, AA, sombras,
  GI, reflexos, pós, texturas, efeitos, sombreamento), de Baixo a Cinemático, Épico por padrão. São aplicados
  antes das outras chaves, porque reescrevem cvars que elas ajustam.
- **Lumen GI e reflexos** ficam para a medida da onda 3: exigem `r.GenerateMeshDistanceFields=1`, que é só
  leitura e refaz todas as malhas.
- **Efeito medido** (% de pixels com diferença > 8 contra a base; ruído ≈ 0,2%): Estúdio 98,5 · SSGI 16,1 ·
  Exposição Local 38,6 · Ganho 84,1 · Gama 99,9 · Temperatura 85,8 · Nitidez 3,2 · SSR alta 1,3 · Sombras
  Virtuais 0,5 · Filtro Duro 0,3 · Film Grain 0,1 (diferença média 1,17 contra 0,4 do ruído: grão fino, abaixo do
  limiar) · q_pos 16,0 · q_reflexos 8,2 · q_aa 1,0 · q_sombreamento 0,8 · q_sombras 0,6 · q_gi 0,2 ·
  q_texturas, q_distancia e q_efeitos ≈ ruído (cena pequena e parada; são chaves de desempenho). Limite FPS
  não muda a imagem: 88 quadros até a captura com 30 FPS contra 491 sem limite.
- **Exposição Auto sem efeito na primeira medida (0,1%):** o `r.DefaultFeature.AutoExposure=False` do projeto
  trava a faixa de brilho em 1 (`SceneView.cpp`, `StartFinalPostprocessSettings`). Com a chave ligada, a faixa
  volta ao padrão da engine (EV100 de −10 a 20) e a base de exposição passa a −5,5 EV: o histograma leva a cena,
  quase toda escura, ao cinza médio e estourava 68% da tela. Medido: brilho médio 101 contra 96 da manual, 0%
  estourado, 4,0% de efeito.
- **Lens Flare e Bloom Convolução sem efeito com o bloom desligado (0,1%):** o flare é multiplicado pelo
  `BloomIntensity` (`PostProcessLensFlares.cpp`), e o bloom está desligado em todos os presets. Dependem do Bloom.
  Com o Bloom ligado: Convolução muda a imagem (diferença média 4,5, halo mais largo e fraco); Lens Flare 0,6%
  com o limiar baixado de 8 para 1 (no 8, só 0,3%).
- **Sombras de perto (câmera `globo1_catraca`):** Sombras Virtuais 2,2%; Filtro Duro 0,6% nos mapas de sombra e
  0,8% nas virtuais. O efeito é pequeno porque as sombras desta cena vêm de luzes com raio de fonte, já macias.

**Presets, Medir e registro v1 (19/12/2026, manhã).** Com o "pode prosseguir" do mantenedor depois das cores:

- **Presets** (`FE11Config::AplicarPreset`): Mínima, Média e Alta do contrato, nas teclas 1, 2 e 3 e em três
  botões no topo do painel, com o rótulo do preset em uso ("PERSONALIZ. (ALTA)" depois de mexer em qualquer
  chave, como o Bevy). Cada preset fixa todas as chaves (`presets_regras`): tudo volta ao padrão e entra o que o
  preset lista; "padrao" fica no padrão do Unreal, "melhor" é o TAA, e as chaves só do Unreal voltam ao padrão
  delas (desligadas, grupo Qualidade em Épico). O preset e o personalizado ficam gravados com o resto
  (`Saved/E11Painel.json`). `-preset=<id>` aplica sem gravar (capturas).
- **Atalhos do contrato:** 1, 2 e 3 deixaram de ser câmeras. Fora da rodada, F1 vai às câmeras do globo 1
  (frontal e catraca), 0 à visão geral (3/4, frente e móvel), X troca dentro do grupo e Shift+X volta. F2 a F7
  ficam para as câmeras por globo da onda 3.
- **Medir (Espaço) e Reiniciar (R):** Medir reinicia o sorteio (semente do caso k, rpm padrão), anda o roteiro
  de 70 s trocando de câmera a cada 10 s na ordem do contrato e mede até o fim; R descarta a rodada. Um cartão no
  topo da tela mostra o preset, o andamento e o resultado, com os botões Medir e Reiniciar.
- **Registro v1** (`E11Medida.cpp` e a seção Medida de `E11Principal.cpp`, port do `medida.gd` da Godot): quadros
  (total, por câmera e a série), física (digest por globo contra o caso de referência, números, custo, r,
  esperas, passos por quadro), ponte (o `nn_quadro_em_slot` cronometrado), render (CPU da thread mais lenta,
  GPU pelo `RHIGetGPUFrameCycles`, draw calls e primitivas do RHI), memória (pico físico), aparelho (placa pelo
  `/sys/class/dmi`, sistema pelo `/etc/os-release`), carregamento (quatro marcas desde o início do processo) e
  configuração (todas as chaves, as exclusivas inclusive; `indisponiveis` com o motivo de cada chave do contrato
  que o Unreal não liga). Todo null tem motivo em `ausentes`. Grava em `Saved/E11Medidas/` e chama o
  `node benchmark/registro.mjs gravar`, como o Bevy, sem servidor. `-medida_resultados=<pasta>` desvia para outra
  pasta (`BENCHMARK_RESULTADOS`), e `-medir` mede sozinho e fecha (diagnóstico).
- **Conferido sem tocar nos resultados de verdade** (pasta de rascunho, 1 globo, janela 1600 × 900 sem tela):
  Mínima 356,8 FPS (1% baixo 112,1), Média 205,6 (118,3), Alta 169,3 (100,3); digest `34fd7be2d5a90bd0` igual ao
  caso 0 nas três; r entre 0,41 e 0,45; 0 esperas; o `registro.mjs validar` aceita. Essas não são as medidas
  oficiais: essas são do mantenedor, no botão.
- **Achados:** o `registro.mjs` precisa do `ajv` (`npm ci` em `benchmark/`, ignorado pelo git; o worktree não
  tinha). Nos primeiros quadros depois da carga, `GGameThreadTime` e `GRenderThreadTime` trazem segundos de
  trabalho de carga (2,2 s de pico com quadros de 35 ms): o `-medir` espera 120 quadros. Os engasgos de 0,1 a
  0,5 s na primeira aparição de cada câmera são reais (o Unreal compila os PSOs da vista nova). As duas
  direcionais do modo só chão disputavam o sombreamento forward e o sol da atmosfera (aviso na tela): a
  principal ficou com a prioridade.
- **Arquivo compartilhado:** o `registro.mjs gravar` refaz `benchmark/resultados/indice.json`. Medida gravada
  neste ramo conflita com a do main no merge; o índice se refaz com `node benchmark/registro.mjs indice`.

**Medida Alta 1g do mantenedor (19/12/2026, manhã): ponto de parada da onda 2 alcançado.** Duas rodadas no botão,
gravadas pelo `registro.mjs` em `benchmark/resultados/unreal/desktop/` e aceitas pelo `validar`, 1600 × 900, sem
personalizado e sem mudança durante a rodada: 167,8 FPS (1% baixo 129,8, pior 26,3 ms) e 168,8 FPS (1% baixo
124,0, pior 75,8 ms); r 0,39; digest `34fd7be2d5a90bd0` igual ao caso 0; GPU média 5,4 ms; pico de memória 2,8 GB.
Por câmera, de 164 (geral 3/4 e móvel) a 179 (catraca). Ainda não se compara com o Bevy Alta (60,5 FPS): lá a
janela era 1853 × 1013 e a carga tinha TVs, CAM 2 e placar, que aqui entram na onda 3.

### Onda 3 · Carga e Personalizado (19/12/2026) — passou

Commit da onda 2: `398166e`, no ramo da tarefa (o `indice.json` ficou de fora: é compartilhado, onda final).

- **TVs da mesa** (`PrepararTv`, `DesenharTv2d`, material `M_TelaTV` unlit criado pelo importador): a tela 2D de
  cada globo é um `UTextureRenderTarget2D` 480 × 300 desenhado pelo `UCanvas` só quando o número muda (fundo,
  faixas, "AGUARDANDO SORTEIO" ou "BOLA SORTEADA" com a esfera na cor do final e "BOLA NN"), com o ganho 1,16 do
  unlit do Bevy dividido pela exposição física. TV desligada (chave `tvs_mesa` ou estúdio desligado) volta ao
  material do glTF.
- **CAM 2** (`AtualizarCam2`): uma `USceneCaptureComponent2D` por globo, como o Bevy (G1 480 × 300, os outros
  320 × 200), criada só na primeira captura, na meia taxa (globos alternam o quadro), FOV vertical 32°, sem bloom,
  SSR, AO, motion blur, DOF, lens flare, neblina volumétrica e AA, com a exposição manual da cena. Liga com bola
  na catraca ou na calha (estados 4 a 6, mais 0,65 s) ou com o [V]; a TV do globo troca para ela. A imagem já sai
  tonemapeada (`FinalColorLDR`) e passa no tonemapper de novo como emissivo: o ganho ao vivo é 0,7 do da tela 2D
  (no olho). Primeira versão com uma câmera só mostrava a mesma bola nas três TVs: corrigido.
- **Câmeras e atalhos:** F1 a F7 focam o globo k (frontal, catraca e 3/4, X troca), 0 a visão geral; Q e E mudam
  a quantidade de globos fora da rodada (até 7); P pausa e C dá 0,25× fora da rodada; T alterna o tema; A/D,
  setas, roda e botão direito movem a câmera livre (raio 5,65 m só com estúdio; 12 m sem). Esc deixou de fechar o
  jogo: fecha o painel aberto, como no Bevy.
- **Largada:** Medir e Iniciar esperam todos os slots calcularem o bloco inicial (0,25 s) antes de largar o
  relógio (invariante da paridade); a marca `fisica_pronta` passou a ser esse momento.
- **Interface** (`E11Interface.cpp`, Slate): barra superior (selo com globos, semente e pausa; Atalhos [K],
  Gráficos [G], Info [I], Desempenho [F], Música [M]), placar de 1 globo embaixo (estado, n/6, semente, quadrado
  dourado da bola na catraca ou na calha e as 6 esferas das confirmadas, y < 0,689 m) e, com vários, a coluna de
  cartões G1..G7 com o botão de foco; atalhos [K] com o catálogo do Bevy (só o que esta engine faz), info [I],
  desempenho [F/F9] (FPS suavizado, quadro, CPU, GPU, draw calls e triângulos), B placar, N cartão do benchmark,
  H/F10 esconde tudo. `-ui` põe a interface na captura e `-abrir=atalhos,info,desempenho` abre os cartões.
- **Áudio:** a trilha em laço e os efeitos de início, captura e conclusão (`assets/sorteio/audio`, importados
  pelo `SoundFactory`, que lê OGG), ligados por padrão também na medida; M liga e desliga, - e + mudam o volume,
  `-sem_audio` desliga. O registro grava `carga.som`.
- **Importador:** reimportar por cima falhava (colisão de nome no Interchange entre a malha e o material
  `estrutura` da importação anterior). O `preparar.mjs` apaga `Content/Gerado` antes de importar, o mesmo que um
  clone limpo.

- **Áudio conferido no log** (rodada de 40 s com som): trilha tocando desde a largada, `sfx_inicio` em t = 0 e
  `sfx_captura` a cada bola (10,6 s, 20,4 s, 29,7 s, 39,0 s). Neste ambiente o SDL abre o backend "dummy"
  (sessão sem saída de som real); o mixer e os eventos rodam igual.
- **Lumen (item 3 da onda 1): medido antes de expor.** Mínima 1g, 1600 × 900 sem tela, pasta de rascunho:

  | Situação | FPS médio (rodadas) | GPU média |
  |---|---|---|
  | sem campos de distância | 378,0 · 389,6 | 1,42 a 1,43 ms |
  | `r.GenerateMeshDistanceFields=True` (padrão do Unreal liga junto DFAO e sombras por campo) | 371,9 · 369,1 (a 1ª, 325,2, gerou os campos na carga) | 1,46 ms |
  | campos ligados, `r.DistanceFieldAO=0` e `r.DistanceFieldShadowing=0` | 382,4 · 377,9 · 361,3 | 1,45 a 1,47 ms |

  O DFAO e as sombras por campo mudariam a imagem e o custo de todos os presets e o Lumen não usa nenhum dos
  dois: ficam desligados no `DefaultEngine.ini`. Manter os campos de distância custa ~2 a 3% de GPU na Mínima
  (no ruído do FPS, consistente no tempo de GPU) e ~20 a 30 MB de memória. **Decisão do mantenedor
  (19/12/2026): manter o Lumen** — os campos de distância ficam sempre ligados e o custo entra nos três presets
  do Unreal, registrado aqui.
- **Lumen GI e Lumen Reflexos** (exclusivos, desligados nos presets; `EDynamicGlobalIlluminationMethod::Lumen` e
  `EReflectionMethod::Lumen`, Lumen por software): prova A/B na Alta, `geral_3_4`, t = 6 s. GI: diferença média
  6,6, 22,3% dos pixels (a luz ciano da mesa rebate no piso e no entorno; média 63 → 67). Reflexos sozinhos:
  0,5% (ruído) — o código do 5.9 só faz Lumen Reflexos por software com o Lumen GI ligado
  (`ShouldRenderLumenReflections`, `LumenReflections.cpp:790`), e do jeito ingênuo ligar só os reflexos tiraria
  o SSR. A chave virou "Lumen Reflexos (c/ GI)": só vale com o GI; sozinha, fica o SSR. GI contra GI + reflexos:
  5,5% dos pixels na geral, 4,4% na catraca (piso com o reflexo completo). Imagem: `ue_lumen_ab.png`.

- **Executável final (Shipping Linux, `preparar.mjs --exportar`):** 224 s de BuildCookRun, ~712 MiB. A primeira
  exportação saiu com a cena preta (só a interface): os assets de `/Game/Gerado` são carregados por caminho e
  nenhum mapa os referencia, então o cozimento os deixava de fora. `DirectoriesToAlwaysCook=/Game/Gerado` no
  `DefaultGame.ini` resolveu. Capturas do executável com 1 e 7 globos (Alta, t = 40 s, com a interface):
  estúdio, globos, TVs com a CAM 2 de cada mesa, placar e cartões G1..G7 corretos.
- **Medida no executável:** o registro procura `benchmark/registro.mjs` subindo as pastas (o exportado não fica
  ao lado do projeto). Alta 7g (rascunho, sem tela, sem som): 120,9 FPS, 1% baixo 36,3, pior quadro 510 ms;
  r 0,52; **digests dos 7 slots iguais aos casos 1 a 7 de referência, 0 esperas** (critério 2). `carga.som`
  passou a exigir dispositivo de áudio aberto (com `-nosound` gravava `true`), e `pacote_bytes` passou a ser a
  soma da pasta exportada no Shipping, pelo disco físico (`IPlatformFile::GetPlatformPhysical`): pelo
  `IFileManager` a soma passava pelo `.pak` e contava 27,8 MB a mais. Conferido: 746.881.128 bytes, igual ao
  `du -sb exportado/Linux`.
- **Shipping contra editor:** Alta 1g 163,6 FPS (1% baixo 113,1) e Mínima 1g 572,5 FPS (1% baixo 280,7) no
  executável, contra ~169 e ~380 pelo editor `-game`. As medidas oficiais saem do Shipping (seção 6).
- **Engasgos no Shipping: cache de PSO e série de quadros** (decisão do mantenedor, 19/12/2026: usar o cache).
  - **Diagnóstico corrigido:** eu tinha atribuído o engasgo de ~0,5 s com 7 globos à primeira aparição de cada
    câmera. A série mostrou outra coisa: era sempre o **quadro 0**, e não era de PSO. A medida do Unreal contava
    desde o clique em Medir, com o reinício dos 7 globos e a espera pelo primeiro bloco da física dentro do
    primeiro intervalo. A Godot (`medida.gd`, `comecar`) conta a partir da largada e não conta o quadro da
    largada. O Unreal passou a fazer o mesmo (`bContandoQuadros`). A medida Alta 1g do mantenedor (168,8 FPS)
    foi feita na regra antiga; com 1 globo o efeito é um quadro.
  - **Cache de PSO empacotado:** no Vulkan a pré-compilação de PSO (padrão) desliga o cache em arquivo
    (`VulkanRHI.cpp:465`); `r.Vulkan.EnablePSOFileCacheWhenPrecachingActive=1` liga os dois. O cache pessoal que
    o Shipping gravaria entre rodadas ficou desligado (`r.ShaderPipelineCache.SaveUserCache=0`): cada medida parte
    só do que vem empacotado. Chaves estáveis no cozimento (`NeedsShaderStableKeys`), gravação com `-logPSO` nas
    6 combinações (1g/7g × Mínima/Média/Alta, 54 PSOs), `ShaderPipelineCacheTools expand` →
    `projeto/Build/Linux/PipelineCaches/PSO_E11Unreal_SF_VULKAN_SM6.spc` (versionado por exceção no `.gitignore`
    do Unreal: o preparo não o refaz). A largada e o `-medir` esperam a compilação do cache na carga.
  - **Efeito** (Shipping, 1600 × 900 sem tela, rascunho):

    | Combinação | Sem cache, regra antiga | Com cache, regra antiga | Com cache e série a partir da largada |
    |---|---|---|---|
    | Média 1g: pior quadro | 64,7 ms | 22,3 ms | — |
    | Alta 1g: 1% baixo · pior | 101,9 · 48,2 ms | 114,2 · 23,5 ms | 115,1 · 12,4 ms |
    | Mínima 7g: FPS · 1% baixo · pior | 350,8 · 80,4 · 556,5 ms | 345,0 · 87,3 · 233,6 ms | 341,9 · 106,2 · 16,0 ms |
    | Média 7g: FPS · 1% baixo · pior | 187,3 · 57,8 · 616,5 ms | 197,9 · 61,4 · 437,4 ms | 190,2 · 73,0 · 22,7 ms |
    | Alta 7g: FPS · 1% baixo · pior | 118,1 · 31,8 · 595,5 ms | 117,6 · 30,6 · 741,8 ms | 124,8 · 51,8 · 26,8 ms |

    Com as duas correções: 0 engasgos acima de 33 ms nas quatro medidas, digests dos slots iguais aos de
    referência e 0 esperas, registros válidos no `registro.mjs validar`.
  - **Regravar o cache** quando mudarem materiais, presets ou a versão do Unreal (comandos na skill do Unreal).

- **Comparação com o Bevy (critério 5, como registro, sem meta):** `comparar.mjs`, grade 3 × 3, 1480 × 920,
  Alta, 1 globo, t = 6 s, as duas engines sem largar (bolas nos tubos). Bevy `--benchmark-engines` com a
  correção da TASK-BG-020 (o `--tema claro` passou a valer junto com o preset; antes saía escuro) e com
  `BEVY_ASSET_ROOT` apontando o repositório (sem ele o binário procura os assets em `target/release/assets`).
  Com 1 globo o Bevy abre na `Vista::Globo(0, 2)`: alvo (0; 0,98; 0,05), yaw −0,35, pitch 0,10, 2,15 m, os
  mesmos números da `geral_3_4` de 1 globo do Unreal. Unreal: o projeto já com o merge do `main`, com `-parado`
  (a captura do Unreal larga sozinha; a do Bevy não). Imagem: `calib_bevy_ue.png`.

  | Tema | Luminância Bevy → Unreal | Global | Por região (L1C1 … L3C3) | p99 Bevy → Unreal |
  |---|---|---|---|---|
  | Escuro | 0,156 → 0,109 | −30,4% | −9, −47, +17, −18, −37, −47, −29, −50, −58% | 0,83 → 0,56 |
  | Claro | 0,412 → 0,310 | −24,9% | −10, −40, −1, −24, −40, −42, +3, −35, −66% | 0,92 → 0,95 |

  - O Unreal fica 25 a 30% abaixo do Bevy nos dois temas, mais nas regiões de baixo (piso e mesa) e no centro.
    É registro: a luz do Unreal é a calibrada a olho pelo mantenedor e não se ajusta para o Bevy.
  - A captura escura do Bevy saiu um pouco mais perto que a clara (mesa maior, tubos fora do quadro), com os
    mesmos parâmetros; o enquadramento do Unreal é o mesmo nos dois temas. Pesa nas regiões de cima.
  - **Bolas antes da largada: sem diferença.** Uma primeira rodada mostrou as bolas dentro do globo no Unreal e
    nos tubos no Bevy, mas era a captura do Unreal que largava sozinha (`Iniciar()` com `-captura_em`). Com
    `-parado` (novo, só diagnóstico: não larga e a captura conta o tempo real) o Unreal mostra as bolas nos
    tubos, como o Bevy.
- **Merge do `main` (20/12/2026, pedido do mantenedor):** trouxe a TASK-BG-020, a TASK-BG-021 e as Unity Android/Web.
  Único conflito: as contagens geradas do `docs-mentor/contexto.json`, refeitas com `node mentor.mjs gerar`
  (as cópias da skill do Unreal e a `reserva.md` que o `gerar` também refez ficam para a onda final). A BG-020
  trocou o padrão comum da exposição por `padrao_por_tema` (escuro −1,0, claro +0,5); o Unreal já lia o campo,
  mas o ajuste fixo de −1,5 EV deixaria o escuro 1,5 EV mais escuro que a imagem aprovada. O ajuste passou a
  ser por tema (escuro 0, claro −1,5), e a exposição final do Unreal segue em −1,0 EV nos dois. Conferido por
  captura: escuro 0,095 e claro 0,273 de luminância, a mesma proporção de antes.

**Na onda 3 não falta mais nada da lista.** Na onda final,
no `painel.json`: `calibracao.unreal` (bases por tema, ajuste de exposição, densidade da neblina),
`tonemapping.opcoes_tem` (agx, reinhard e filmic do Unreal), `aa_melhor.unreal = taa`, as opções do Unreal no
`filtro_sombras` e as chaves só do Unreal (grupo Exclusivo e Qualidade).

### Onda 4 · Medidas oficiais (20/12/2026) — passou

Feitas pelo mantenedor no executável Shipping (`exportado/Linux/E11Unreal.sh`), com o botão Medir, em
1920 × 1080, sem VSync, só com os presets. Todas válidas no esquema v1, com os digests dos slots conferindo e
0 esperas da física.

| Preset | 1 globo: FPS · 1% baixo · pior quadro | 7 globos: FPS · 1% baixo · pior quadro |
|---|---|---|
| Mínima | 513,7 · 393,6 · 10,3 ms | 353,0 · 155,0 · 13,7 ms |
| Média | 163,4 · 153,4 · 7,7 ms | 165,6 · 122,3 · 13,4 ms |
| Alta | 129,1 · 105,5 · 10,7 ms | 108,9 · 54,8 · 32,3 ms |

- **Registros oficiais:** `2026-12-20T13-09-13Z--minima`, `13-10-50Z--media`, `13-12-06Z--alta`,
  `13-04-16Z--minima-g7`, `13-02-55Z--media-g7` e `13-52-47Z--alta-g7`, em `benchmark/resultados/unreal/desktop/`.
- **Nenhum engasgo (quadro > 33 ms)** nas seis. A Alta usou TAA (o `aa_melhor.unreal`).
- **Média com 1 e 7 globos quase iguais (163 e 166 FPS):** hipótese, não medida: a placa de vídeo é o limite
  nessa resolução, e não a carga dos globos. Não é o VSync, porque a Mínima passa de 500 FPS na mesma sessão. Um
  teto de 165 Hz do monitor não foi descartado.
- **Registros que não são oficiais, mantidos como histórico** (decisão do mantenedor, 20/12/2026): seis do
  Personalizado (o painel salvo de uma rodada anterior deixava o AA em FXAA na Alta; o índice os marca) e
  dois de 19/12 (Alta com 1 globo, pela regra antiga da série de quadros, que contava a espera da largada).
- **Armadilha de uso:** o painel fica salvo em `~/.config/Epic/E11Unreal/Saved/E11Painel.json` entre as
  aberturas. Quem abre o executável depois de mexer no painel cai no Personalizado; é preciso apertar 1, 2 ou 3
  antes de medir. O cartão do benchmark mostra "PERSONALIZ." quando é o caso.

### Onda final · Arquivos compartilhados (20/12/2026) — passou

O `main` não andou desde o merge da manhã (a TASK-BG-022 ainda não entrou); não houve novo merge.

- **`benchmark/contrato/painel.json`:**
  - `aa`: `opcoes_tem.msaa.unreal = false` (só no forward); `aa_melhor.unreal = "taa"`.
  - `tonemapping.opcoes_tem`: `nenhum`, `agx` e `reinhard` sem o Unreal; `filmic` com ele.
  - `nitidez_cas.tem.unreal = false`; `deband.tem.unreal = false`, com a nota corrigida e a exceção nomeada na
    Média e na Alta (decisão 1 da onda 1).
  - `filtro_sombras.opcoes_por_engine.unreal`: Suave, Médio e Duro.
  - `ssr_alta_qualidade`, `lens_flare` e `film_grain` com `tem.unreal = true` e `api_nativa.unreal`.
  - 21 chaves só do Unreal: 12 no grupo Exclusivo e as 9 da escalabilidade no grupo novo `qualidade`
    (Épico nos presets, como `padrao`).
  - `calibracao.unreal` por tema: `base` (IBL, área, neon e os holofotes por papel), `ajuste` (exposição −1,5 EV
    no claro) e `cena` (neblina, emissivo do telão e cor das áreas), os valores aprovados a olho em 19/12.
- **`benchmark/registro.test.mjs`:** uma escolha que nem todas as engines têm e que declara `padrao` vai como
  `padrao` no preset, igual às de valor; sem isso, a escalabilidade teria de entrar na primeira opção (Baixo)
  ou com a ordem das opções trocada. Os 12 testes passam.
- **O Unreal passou a ler tudo isso do contrato** (`E11Painel.cpp`, `E11Principal.cpp`): saíram as definições
  locais das chaves exclusivas, as opções fixas do AA e do tonemapping, o `DefinirOpcoes` do filtro, o "melhor"
  fixo no TAA, o ajuste de exposição e a base por tema, que os comentários do código já mandavam para o contrato
  na onda final. O motivo escrito de cada indisponível (deband, nitidez_cas, brilho) vence o genérico do
  `tem.unreal`.
  - **Equivalência conferida no executável novo:** Alta com 1 globo, `efeitos_pedidos` e `efeitos_efetivos`
    iguais aos do registro oficial `13-12-06Z--alta`, digests ok e 0 esperas. Capturas iguais às de antes da
    mudança: escuro com a interface em t = 25 s (luminância 0,0949 → 0,0948), escuro e claro sem largar
    (0,0947 e 0,2726, iguais), nenhuma região acima de 0,6%. As 6 medidas oficiais valem para o código novo.
  - O FPS dessa conferência (84,6) não conta: uma build da Unity de outra sessão ocupava a CPU (il2cpp e os
    compiladores de shader).
- **`benchmark/CAPACIDADES_ENGINES.md`:** a coluna do Unreal na tabela dos exclusivos e a seção 2.5 preenchida
  (fonte, diferenças nos presets, opções, exclusivos, escalabilidade, ausentes).
- **`benchmark/PARIDADE_ENGINES.md`:** série de quadros a partir da largada (§1), cache de pipelines antes da
  largada (§7), e o Unreal como referência visual na calibração por imagem (§6 e §8).
- **`README.md`:** linha do Unreal na tabela das engines e o passo 3b do roteiro de medida.
- **`benchmark/servidor/web/engines.json`:** o caminho do Unreal estava em `exportado/linux/e11-unreal.sh` (o
  plano da 014); o Unreal exporta em `exportado/Linux/E11Unreal.sh`, o leiaute dele. Nome "Unreal 5.9", fatia
  TASK-SPIKE-028. O `atalhos.mjs` não precisou mudar: o `FParse::Value` do Unreal acha `preset=` também em
  `--preset=`.
- **`.gitignore` da raiz: não mudou.** O `benchmark/engines/unreal/.gitignore` fica onde está: as regras de
  negação que versionam só o cache de PSO (`projeto/Build/Linux/PipelineCaches/`) são mais claras ao lado do
  projeto, e o git lê `.gitignore` aninhado.
- **`node mentor.mjs gerar`:** cópias da skill do Unreal em `.agents/` e `.claude/` e a `reserva.md`.
- **`benchmark/resultados/indice.json`:** as 12 rodadas do dia (6 oficiais, 6 do Personalizado).
- **Critério 1 e o nome do executável:** o plano dizia `e11-unreal`; o executável é `E11Unreal.sh` com
  `E11Unreal/Binaries/Linux/E11Unreal-Linux-Shipping`, o nome do projeto que o `BuildCookRun` usa.

**Avisos (§6 do núcleo):**

- **Requisito contradito:** o critério 1 diz "a partir de um clone limpo", mas a cena do E2 vem de
  `.mentor-saidas/`, fora do git. Isso já vale para a Unity e a Godot. A 028 não resolve; fica registrado.
- **Segredo em configuração (resolvido em 19/12/2026):** ao abrir o editor, o Unreal gravou em `DefaultEngine.ini` a
  seção do Android File Server com um `SecurityToken` aleatório. Por decisão do mantenedor ("se não tem motivo pro
  token ser versionado, não será"), o plugin `AndroidFileServer` foi desligado no `.uproject` e a seção removida.

## Desfecho e Validação Real

**Comportamento real observado.** O executável Shipping do Unreal 5.9 (Linux, Vulkan SM6, `exportado/Linux/E11Unreal.sh`,
~712 MiB) roda a sala de 1 a 7 globos com a física do núcleo nativo por FFI, o painel do contrato v4 inteiro
(comuns, exclusivos e escalabilidade) e a medida pelo botão Medir. O mantenedor fez as 6 medidas oficiais
(tabela da onda 4): todas válidas, digests ok, 0 esperas, nenhum quadro acima de 33 ms. A luz do Unreal é a
aprovada a olho pelo mantenedor em 19/12; contra o Bevy ela fica 25 a 30% mais escura (registro, critério 5).

**Decisões tomadas** (todas do mantenedor, na data indicada): `aa_melhor.unreal = taa` e o TSR no escalonador
(19/12); deband no padrão da engine, sem chave (19/12); manter o Lumen, com os campos de distância sempre ligados
(19/12); cache de PSO empacotado para a medida (19/12); critério 5 virou registro, sem ±5% (19/12); os registros
do Personalizado e os dois da regra antiga ficam como histórico (20/12); os artefatos do Unreal mudam para a pasta
principal antes do fechamento, para não serem apagados com o worktree (20/12).

**O que não foi feito e por quê.**
- Android (F4b) e a prévia Wasm/WebGPU da 5.9 (achado da seção 6 da skill): fora do escopo desta fatia.
- "A partir de um clone limpo" (critério 1): a cena do E2 vem de `.mentor-saidas/`, fora do git, como na Unity e
  na Godot; o primeiro preparo também precisa do editor para importar os modelos. Fica registrado nos avisos.
- O nome `e11-unreal` do plano: o executável segue o leiaute do `BuildCookRun` (`E11Unreal.sh`).
- A hipótese de a Média estar no limite da placa de vídeo (1 e 7 globos quase iguais) não foi medida.

**Armadilhas e aprendizados** (o detalhe técnico está nos itens 35 a 46 da skill `unreal-5-9-benchmark`):
- **Cache de PSO no Vulkan:** com o `r.PSOPrecaching` padrão, o cache em arquivo vem desligado; sem a cvar
  `r.Vulkan.EnablePSOFileCacheWhenPrecachingActive=1` e o `.spc` empacotado, a 1ª medida depois da instalação
  pagava compilação de shader em engasgos.
- **Série de quadros:** começar a contar no clique de Medir pôs na série a espera do primeiro bloco da física;
  ela começa na largada e descarta o quadro da largada, como a Godot. Medidas da regra antiga não se comparam.
- **Diagnósticos errados corrigidos no caminho:** o engasgo de 7 globos não era PSO de câmera, era o quadro do
  reinício; a diferença das bolas antes da largada era a captura do Unreal largando sozinha (daí o `-parado`).
- **Painel salvo entre aberturas:** seis das medidas do mantenedor saíram como Personalizado porque o painel de
  uma rodada anterior ficou salvo. O cartão mostra "PERSONALIZ."; apertar 1, 2 ou 3 antes do Espaço.
- **Ambiente:** o Shipping não escreve log no terminal; o `pkill -f` com o nome do executável matou o próprio
  shell; a pasta de rascunho foi limpa de um dia para o outro; uma build da Unity de outra sessão derrubou o FPS
  de uma conferência (por isso a equivalência foi conferida pelos efeitos e pelas imagens, não pelo FPS).
- **Contrato como fonte única:** depois das medidas, o Unreal passou a ler do `painel.json` o que estava no C++.
  A equivalência foi provada no executável novo (efeitos iguais aos registros oficiais da Alta e da Mínima,
  capturas iguais nos dois temas), então as medidas valem para o código entregue.

**Gates** (`node mentor.mjs task gates TASK-SPIKE-028`, 20/12/2026): tipos, lint, testes, build e determinismo
aprovados. A primeira bateria estourou o limite de 300 s do gate de testes ainda compilando dependências, com a CPU
dividida com a exportação do Unreal e a build da Unity; com os testes compilados antes (`cargo test --no-run`), o
gate rodou o comando declarado e passou (incluindo `presets_do_bevy_iguais_ao_contrato`). Fora dos gates:
`node --test benchmark/registro.test.mjs` com 12 de 12, e `node benchmark/registro.mjs validar` nas 12 rodadas do dia.

**Achados encaminhados:** nenhum. **Tarefas geradas:** nenhuma. O Android é a F4b, já prevista no épico E11; a prévia Wasm/WebGPU da 5.9 fica registrada na skill para o mantenedor decidir se vira fatia.
