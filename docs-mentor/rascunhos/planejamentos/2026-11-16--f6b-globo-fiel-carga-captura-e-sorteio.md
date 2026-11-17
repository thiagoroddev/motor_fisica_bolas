# Plano da F6b — globo fiel às fotos, carga pelos tubos, captura e sorteio

Plano da tarefa `TASK-RF-031`, fatia do épico `TASK-RF-023` (simulador de sorteio de alta fidelidade). O plano formal está em `plano` no `docs-mentor/tarefas/abertas/TASK-RF-031.json`; este documento é a versão legível, para continuar em outra máquina ou com outra IA.

- **Estado (16/11/2026):** plano escrito e salvo, **aguardando o Portão 1**. Nada foi implementado.
- **Plano do épico:** `docs-mentor/rascunhos/planejamentos/2026-11-15--simulador-de-sorteio-de-alta-fidelidade.md`.
- **Objetivo e dados de vídeo:** `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/03 - Ficha do globo para o modelo 3D funcional.md` (a ficha do mantenedor).
- **Estrutura e medidas:** os arquivos `01` e `02` da mesma pasta.

## Estado em 17/11/2026: trabalho em andamento salvo no ramo `f6b-globo-sorteio`

Salvo a pedido do mantenedor (limite de uso). Ainda sem o Portão 1 formal e sem o Portão 2; a `main` não tem esta parte.

- **Feito:**
  - fronteiras novas em `kinematic.rs`: tambor com furos, tubo vertical, placa (com furo, liga-desliga e dois lados) e peça móvel;
  - geometria nova no JSON (versão da Caixa): tambor fixo, roda de 4 pás rentes à parede, 3 hastes com uma asa quadrada com abas na ponta, 10 tubos (um por final), gaveta com bolso, canal, comporta, duas rampas e bandeja;
  - ciclo do sorteio em `src/physics/sorteio.rs`;
  - testes: 182 passam, com o vermelho registrado no mentor;
  - modelo do Blender refeito;
  - fotos e quadros novos `11` a `23` em `fotos/`.
- **Medido (`telemetry/benchmark_sorteio.json`):** 6 números em 55,6 s, uma captura a cada 7,8 s, 23% das bolas acima do centro na mistura, nenhuma fora. CPU de 0,54 s por segundo simulado no sorteio (a meta é 0,5) e 0,42 na mistura.
- **Falta:**
  - baixar a CPU do sorteio para menos de 0,5 (guardar a rotação do rotor por micro-passo com `Cell` não serve, porque o recurso do Bevy precisa ser `Sync`);
  - o modo `--sorteio` no Bevy: nós novos do glb (`roda_de_pas`, `gaveta`, `travas`, `comporta`), bolas numeradas com a cor do final, HUD do ciclo e tecla para iniciar. Hoje o modo ainda procura o nó `calota`;
  - ajuste às fotos com o erro medido (`ajuste_fotos.py`), a ADR DIR-ADR-007-01, o documento 04, o README, o índice `fotos/README.md` com as fotos 11 a 23 e os portões do mentor;
  - as 4 fotos do mecanismo de saída que o mantenedor mandou em 16/11 não chegaram como arquivo; pedir de novo e salvar em `fotos/`.
- **Dados do vídeo** (Mega da Virada 2025, 01/01/2026, link do mantenedor):
  - hastes a cerca de 57 rpm, no sentido anti-horário visto de frente;
  - os rotores partem cerca de 1,8 s depois de as bolas serem soltas;
  - uma captura a cada 8,3 s, com fase lenta de cerca de 3,2 s;
  - a bola fica exposta cerca de 3 s no pé do canal antes de descer as rampas.

## 1. De onde partimos

**F6a** (`TASK-RF-029`, concluída em 16/11/2026, commit `8fe067a`):
- **Modo:** `cargo run --release -- --sorteio` abre o globo. A calota de trás gira com 4 pás, e o cubo com 3 hastes gira no sentido oposto, misturando 60 bolas.
- **Código:**
  - `src/physics/kinematic.rs`: fronteiras cinemáticas (casca com zonas, janela, rotor 3D);
  - `src/physics/globe.rs`: montagem, telemetria, benchmark e testes;
  - `src/sorteio/mod.rs`: o modo no Bevy.
- **Geometria única:** `assets/sorteio/globo_stresa.json`. O Blender gera o modelo a partir dela (`ferramentas/blender/globo_stresa.py` → `assets/sorteio/globo_stresa.glb`).
- **Desempenho:** 0,31 s de CPU por segundo simulado, nenhuma bola fora.

**Avaliação do mantenedor depois da F6a:** foi aprovada como começo, mas não serve ao objetivo por inteiro.
1. As bolas devem **começar nos tubos** e cair no globo ao iniciar.
2. A **estrutura do globo, das hastes e das pás** seguiu as fotos só como orientação, e por isso as bolas sobem pouco.
3. **O principal:** falta o **buraco e o mecanismo de saída** das bolas, como na ficha.

**Diagnóstico do item 2:**
- **Pás atrás do leito:** as 4 pás foram postas no fundo da calota, de z = −0,33 a −0,14 m (do centro, com +z para a frente), só para não cruzar o cubo. O leito de bolas fica entre z ≈ −0,22 e +0,08 m, então as pás mal tocam a parte de trás dele.
- **Pás nas fotos:** na foto lateral da versão branca, as pás são grandes, saem do centro de trás e vão até a casca, e as hastes vão do cubo até perto do aro.
- **Medidas chutadas:** a forma e a posição das peças que levantam as bolas foram estimadas, não lidas.
- **Rotação da calota:** não foi medida (hoje é igual à das hastes).
- **Resultado:** só 6% das bolas ficam acima do centro.

## 2. O que esta fatia entrega

Três frentes, nesta ordem.

### A. Globo fiel às fotos (ajuste por câmera reconstruída)

1. **Câmera de cada foto:** reconstruir posição, orientação e lente usando o que tem medida conhecida:
   - o aro (círculo de ~0,60 m por dentro e ~0,68 m por fora), que aparece como elipse;
   - a silhueta da esfera (~0,71 m por fora);
   - bolas de 50 mm;
   - a vertical.
   - Script: `ferramentas/blender/ajuste_fotos.py` (Blender sem janela, com numpy).
2. **Sobreposição:** renderizar o modelo dessa câmera e sobrepor à foto.
3. **Ajuste:** mudar os parâmetros do JSON até as silhuetas coincidirem:
   - inclinação, base e ponta das hastes;
   - posição e tamanho do cubo;
   - forma, extensão e posição das pás (se preciso, cada pá vira 2 ou 3 placas, seguindo a curva);
   - posição da emenda;
   - posição do buraco;
   - tubos e base.
4. **Erro medido:** em pontos de controle por foto, gravado em `telemetry/ajuste_fotos.json`.
   - **Meta:** até 3% do diâmetro do aro em pelo menos 4 fotos.
5. **Documento:** `.../Sorteio/04 - Ajuste do modelo às fotos.md`, com as fotos usadas (descritas), as câmeras, os parâmetros, os erros e o que as fotos não resolvem.
6. **Mecanismo em movimento:** quadros de vídeo para as pás girando e para a saída. Fontes:
   - o vídeo em câmera lenta de 2017 (fonte [8] do arquivo 01);
   - o close da Caixa de 15/11/2026, de 12:58 a 13:00 (fonte [6]).
   - Os quadros podem ser capturados no navegador.

**Fotos de referência:** as 10 fotos que o mantenedor enviou em 16/11/2026 estão em `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Sorteio/fotos/`, com um índice (`README.md`) do que cada uma mostra e para que serve no ajuste.
- O repositório é privado e as fotos são de terceiros: não publicar o repositório com essa pasta.
- As duas melhores para o lado e o interior, segundo o mantenedor, são a `09` (estúdio de TV) e a `10` (versão branca).
- Para a frente e a escala, as melhores são a `01` e a `02` (versão cinza, site oficial).

### B. Carga pelos tubos

- **Reservatório:** 10 tubos verticais (versão da Caixa, 2026), cada um com 6 bolas, presos por uma régua sobre a esfera, com um gargalo até o alto do globo.
- **Física dos tubos:** fronteira nova, o **cilindro interno**: as bolas ficam dentro dele, com extremidades abertas.
- **Travas:** uma por tubo, como peça com **perfil de movimento** (abre com velocidade limitada).
- **No começo:** as bolas estão paradas nos tubos. Ao iniciar o sorteio, as travas abrem e as bolas caem no globo.

### C. Captura, canaleta e ciclo do sorteio (como na ficha, §9 a §16)

- **Buraco:** no fundo da faixa fixa, perto do ponto mais baixo, que fica na emenda. A posição exata sai do ajuste e dos quadros de vídeo.
  - A casca ganha uma abertura circular, e a beira do buraco vira um **anel de borda**, para a bola se apoiar e cair.
- **Comporta:** peça com perfil de movimento sob o buraco. Abre, deixa passar uma bola e fecha.
  - **Uma bola por ciclo:** a comporta fecha quando o sensor lógico detecta a passagem, e o espaço até o suporte só cabe uma bola.
- **Suporte de saída:** recebe a bola. Quando a alavanca fecha, solta a bola na **canaleta**, curva, inclinada e transparente, que termina na **bandeja** com batente.
  - Bandeja e canaleta são caixas arredondadas fixas.
  - A bola pode bater no fim e nas outras e voltar.
  - A próxima captura não espera a anterior parar.
- **Ciclo** (`src/physics/sorteio.rs`), fora da física: uma máquina de estados que só muda o rpm dos rotores e comanda as peças.
  - **Estados:** `Loading`, `ReleasingBalls`, `Mixing`, `WaitingForAlignment`, `SlowingForCapture`, `Capturing`, `ReturningToNormalSpeed`, `Finishing`, `Finished`.
  - **Voltas e alinhamento:** conta as voltas da haste de referência (cerca de 3 por ciclo). Detecta o alinhamento com a vertical inferior **por cruzamento** entre dois passos, inclusive na volta de 2π e no sentido do giro.
  - **Captura:** abre a comporta e desacelera os dois rotores juntos (35,5 → 14,5 rpm). Retoma quando a haste seguinte chega à vertical (120°).
  - **Fim:** 6 números da Mega-Sena, sem repetição.
  - **Parâmetros no JSON:** voltas, ângulos, durações de desaceleração e aceleração, rpm normal e lento.
- **Rotores com aceleração:** o ângulo e o giro variam dentro do subpasso, e a pose continua sendo função do tempo.
- **Bolas numeradas:** 12 marcações por bola, com textura gerada por código. O HUD mostra o estado do ciclo e os números sorteados. Teclas para iniciar e refazer o sorteio.

## 3. Arquitetura (ADR DIR-ADR-007-01, estendendo a DIR-ADR-006-01)

- **Fronteiras novas** em `kinematic.rs`:
  - cilindro interno;
  - anel de borda;
  - abertura circular na casca;
  - peça com ângulo prescrito no tempo (atuador cinemático, como os implementos do carrinho, DIR-ADR-004-01);
  - rotor com aceleração.
- **Contato:** tudo usa o contato da DIR-ADR-006-01, com a velocidade da superfície, sem reação nas peças e sem engine externa.
- **Ciclo:** determinístico, só tempo e ângulos, sem aleatoriedade (D5 do épico).
- **Estado da bola:** reservatório, câmara, captura, suporte, canaleta ou bandeja, registrado em `globe.rs`.

## 4. Critérios de aceite

1. `cargo test sorteio`:
   - carga sem bolas presas;
   - comporta fechada segura a bola, aberta deixa cair;
   - uma bola por ciclo;
   - alinhamento por cruzamento, com desaceleração e retomada juntas;
   - canaleta e bandeja, com a próxima captura enquanto a anterior rola;
   - sorteio completo de 6 sem repetição e sem bolas fora;
   - determinismo bit a bit.
2. `cargo test` inteiro: a bola sozinha, a cena, o globo da F6a e os outros modos seguem iguais.
3. Ajuste às fotos: erro de até 3% do diâmetro do aro em pelo menos 4 fotos (`telemetry/ajuste_fotos.json`).
4. `cargo run --release -- --benchmark-sorteio`, com o sorteio completo no passo real (`telemetry/benchmark_sorteio.json`):
   - no máximo 0,5 s de CPU por segundo simulado;
   - 6 bolas sorteadas, sem repetição;
   - nenhuma fora e nenhuma captura com mais de uma bola.
5. ADR com DIR-ADR-007-01.
6. `node mentor.mjs verificar`.
7. Revisão manual no 3D:
   - bolas caindo dos tubos;
   - mistura parecida com o vídeo;
   - 6 capturas com a fase lenta;
   - canaleta e bandeja;
   - números legíveis;
   - globo parecido com as fotos.

## 5. Perguntas para o Portão 1

1. **Divisão:** fazer tudo nesta tarefa, ou dividir em F6b (fidelidade, carga, captura, canaleta e ciclo) e F6c (bolas numeradas e acabamento)?
2. **Cores das bolas:** o código de cores da Caixa por final de número (a ficha, §6.4) é identidade visual da Caixa, que o épico deixou fora do escopo. Mudar o escopo ou usar uma paleta própria?
3. **Máquina-alvo dos tempos:** Mega-Sena da Caixa (7 a 9 s entre capturas, arquivo 01) ou Happy 8 (6,3 a 6,6 s, ficha)?
4. **Blender MCP:** instalado no Windows em 16/11/2026 (seção 7). Usar no ajuste às fotos para acompanhar ao vivo, ou manter o ajuste pelo Blender sem janela?
5. **Fotos e vídeos:** as 10 fotos já estão na pasta `fotos/` do modo Sorteio. Há outras fotos ou quadros de vídeo da saída e das pás em movimento para juntar a elas?

## 6. Riscos

- **Fidelidade:** sem o CAD do fabricante, a forma das pás e o interior da saída podem seguir estimados. O documento 04 diz o que foi medido e o que não foi.
- **Bolas presas:** na saída, nos tubos ou entre a ponta da haste e a parede (a folga medida, ~3,5 cm, é menor que a bola). Os testes de carga, de uma bola por ciclo e de sorteio completo prendem isso.
- **CPU:** com 10 tubos, canaleta e bandeja, medida no benchmark do sorteio completo.
- **Rotores com aceleração:** mudam a pose dentro do subpasso; testes de alinhamento e de determinismo.
- **RF-7:** no fechamento, o mentor marca o RF-7 como implementado (defeito conhecido); volta para pendente com autorização.

## 7. Como retomar na máquina Linux

- **Repositório:** `git pull`. O épico, a ficha, este plano e a tarefa `TASK-RF-031` (em execução, plano aguardando o Portão 1) vêm juntos.
- **Build:** a máquina Linux é a original do projeto. O MuJoCo do `vendor/` (`.so`) e o `.cargo/config.toml` (cache em `../bevy/target`) são dela. No Windows, foi preciso o MuJoCo para Windows e variáveis de ambiente próprias.
- **Blender:** o script roda com `blender --background --factory-startup --python ferramentas/blender/globo_stresa.py`.
- **Blender MCP** (Blender ao vivo para a IA; MCP for Blender 1.30.0, pacote `mcp-for-blender`):
  - **Registro:** o servidor está em `.mcp.json` na raiz do repositório, com `uvx mcp-for-blender` e `DISABLE_TELEMETRY=true`. Na primeira sessão aberta na pasta do repositório, o Claude pede para aprovar o servidor do projeto.
  - **Complemento:** abre um servidor só em `localhost:9876`, sem senha, e sobe sozinho quando o Blender abre. A coleta de prompts, código e capturas (`telemetry_consent`) começa desligada.
  - **Uso:** com o Blender aberto, a IA ganha as ferramentas `execute_blender_code`, `look` (vê a viewport ou um render), `get_scene_info`, `search_assets` e `import_asset` (Poly Haven sem chave) e `generate_3d` (precisa de chave de serviço pago).
  - **No Linux, instalar uma vez:**
    1. o uv: `curl -LsSf https://astral.sh/uv/install.sh | sh` ou o gerenciador de pacotes;
    2. o complemento: `uvx mcp-for-blender install-addon`, ou `--addons-dir <pasta de complementos do Blender>`;
    3. ativar **MCP for Blender** em Editar → Preferências → Complementos e abrir o Blender antes da sessão.
  - **No Windows** (feito em 16/11/2026):
    - uv 0.13.8 instalado pelo winget;
    - complemento em `%APPDATA%\Blender Foundation\Blender\5.2\scripts\addons\blender_mcp.py`, ativado e salvo nas preferências;
    - teste pela porta 9876 (cena e `execute_code` no Blender 5.2.0) e aperto de mão do servidor MCP (10 ferramentas) aprovados.
    - O app precisa ser reiniciado para enxergar o `uvx` no PATH.
- **Processo do mentor** (`AGENTS.md`):
  - apresentar este plano no Portão 1 e aprovar antes de executar;
  - TDD com o vermelho registrado (`node mentor.mjs task gate TASK-RF-031 testes --esperando-vermelho`);
  - Portão 2 e push são atos separados, cada um com autorização.
- **Armadilhas conhecidas:**
  - **Caminhos com acento:** o `task finalizar` e o `task revisar` falham com o `core.quotepath` padrão do git. Rodar com `GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=core.quotepath GIT_CONFIG_VALUE_0=false`.
  - **RF-7:** o fechamento marca o RF-7 como implementado. Pedir autorização e voltá-lo para `pendente`, com `implementado_em` nulo, mantendo a lista de tarefas; depois, `node mentor.mjs gerar`.
  - **Composição:** fatia de épico precisa da seção `composicao` no plano para fechar.
  - **Escopo:** arquivos regenerados pelo `gerar` (as cópias de skills) precisam estar declarados em `muda`.
  - **Gate de testes:** tem limite de 300 s, compilação incluída. Pré-compilar com `cargo test --no-run` e `cargo build`.
  - **Plano do épico:** depois de editar, rodar `node mentor.mjs plano registrar ...` e `task vincular-plano` (instruções no topo do plano do épico).
