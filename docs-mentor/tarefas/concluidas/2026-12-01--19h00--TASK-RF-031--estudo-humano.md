# TASK-RF-031 · F6b · Globo fiel às fotos, carga pelos tubos, captura, canaleta e ciclo do sorteio no modo --sorteio

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-11-16--f6b-globo-fiel-carga-captura-e-sorteio.md
<!-- mentor:plano:inicio sha256="7b7d29ccfb52e25aa304554478e0a8cb741b9af52fa4b3d694632f95d9cbb9d2" -->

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

<!-- mentor:plano:fim -->

## Decisoes tomadas
Na retomada, o mantenedor autorizou prosseguir com pesquisa, desenhos 2D e conclusão do modo. Escolheu manter a evolução no modo existente depois de reconsiderar a ideia de criar um segundo modo. A cópia provisória, ainda idêntica aos originais, foi descartada.

## O que nao foi feito, e por que
Plano aguardando o Portão 1 (16/11/2026); esta seção é escrita no fechamento da tarefa.

## Testes de descoberta
Plano aguardando o Portão 1 (16/11/2026); esta seção é escrita no fechamento da tarefa.

## Aprendizados
Plano aguardando o Portão 1 (16/11/2026); esta seção é escrita no fechamento da tarefa.

## Roteiro Sugerido de Validacao Manual (Usuario)
Plano aguardando o Portão 1 (16/11/2026); esta seção é escrita no fechamento da tarefa.

## Desfecho e Validacao Real
Plano aguardando o Portão 1 (16/11/2026); esta seção é escrita no fechamento da tarefa.

## Andamento da retomada

- O mantenedor autorizou começar pela pesquisa, desenhos 2D e aperfeiçoamento do modo. Depois considerou criar um segundo modo e desistiu dessa alternativa: a evolução deve continuar em `--sorteio`.
- O desenho enviado pelo mantenedor para as pás das hastes e as referências fotográficas adicionais estão indexados na pesquisa do modo. A ilustração gerada por IA é tratada como sugestão, sem substituir as fotos nem confirmar dimensões.
- As vistas 2D preliminares distinguem os dados do JSON dos valores oficiais; ainda faltam comparação e ajuste medidos às fotos, em especial as abas das pás. A interpretação de 700 mm como diâmetro externo não foi confirmada pelo fabricante.
- No modo visual, a integração em andamento usa o ciclo de sorteio, inicializa as bolas nos tubos, permite iniciar pelo teclado, desenha a numeração e acompanha os nós de rotor, gaveta, trava e comporta. A validação visual e funcional ainda está pendente.
- As marcações originais do mantenedor estão transcritas na ficha 03; ele esclareceu que vêm do tempo de um recorte no editor. A precisão da fração e os intervalos calculados anteriormente precisam ser conferidos antes da calibração.
- A gaveta com bolso segue como hipótese de projeto: os quadros disponíveis não permitem confirmar o mecanismo interno real. A aprovação registrada de tipos não substitui os demais gates e critérios da tarefa.
- Uma captura automática da janela mostrou 60 bolas coloridas nos tubos e motivou afastar a câmera para enquadrar o conjunto. O modo abriu após definir `BEVY_ASSET_ROOT` ao executar o executável diretamente; sem essa variável, o Bevy procurou os recursos junto do executável. A interação para iniciar o ciclo não foi observada: a autorização da ferramenta de controle expirou. Não equivale à validação visual do sorteio completo.
- O primeiro gate de build da retomada falhou porque o aplicativo estava aberto e o Windows impediu a substituição do executável. A repetição, com o aplicativo encerrado, foi aprovada; o build foi aprovado novamente após o ajuste de câmera.
- Achado de conteúdo de terceiros: o índice das fotos determina que são referências de terceiros destinadas a repositório privado, enquanto `docs-mentor/contexto.json` declara `visibilidade_codigo: publico`. A visibilidade real do remoto não foi verificada; resolver a divergência e os direitos de uso antes de disponibilizar as imagens publicamente.
- A retomada seguinte acrescentou o perfil 2D `06 - Perfil estimado da pa na haste.svg`: o ângulo inicial de 10° é uma hipótese derivada da projeção do esboço do mantenedor, não uma dimensão oficial. A geometria correspondente foi implementada tanto nas caixas de contato quanto no gerador Blender, e o GLB foi regenerado. O teste de fixação, abertura e folga foi observado falhando na forma antiga e passando após a alteração.
- Na versão com abas inclinadas, os gates de tipos, lint, testes e build foram aprovados; a suíte registrou 183 testes aprovados e 3 ignorados. Uma captura automática confirmou que a cena inicial carrega, mas não substitui a validação humana do ciclo e da semelhança com as fotos. O cache de compilação Windows foi mantido na pasta de visualização da sessão para permitir que o mantenedor execute o modo sem reconstrução completa.
- O ajuste de câmera a quatro fotos, com erro medido de até 3%, ainda não foi demonstrado. O documento `04 - Ajuste do modelo às fotos.md` distingue o que foi feito das lacunas; o benchmark em release precisa ser refeito para a geometria modificada.
- Achado de desempenho e evidência: `rodar_sorteio` mede com `std::time::Instant::elapsed`, mas os campos e o texto chamam o resultado de tempo de CPU. A medição é tempo decorrido de relógio no laço, sujeito a preempção e à carga da máquina; não comprova tempo de CPU de um núcleo. A comparação com 0,5 deve levar essa limitação em conta até o contrato e a medição serem corrigidos.
- Com as abas inclinadas, três execuções release deram razões de tempo decorrido de 0,761, 0,538 e 0,541. Na última, foram seis capturas, sem repetição nem bolas fora, em 54,8 s simulados. Uma tentativa de reutilizar rotações dos rotores em cada micro-passo resultou em 0,548; eventos e posições registrados foram iguais aos da medição anterior, mas não houve ganho demonstrado, então a otimização foi revertida. A meta de 0,5 permanece não atingida na métrica disponível e a definição correta de tempo de CPU continua pendente.
- Em medição auxiliar no Windows, a última amostra de `TotalProcessorTime` do processo foi 29,406 s para 54,820 s simulados, razão aproximada de 0,536. A amostragem foi a cada 100 ms e mede o processo inteiro; não substitui um benchmark de CPU próprio do projeto. Um perfil temporário marcou cerca de 6,5 s para formação das ilhas e 26,1 s para integração, com sobrecarga de instrumentação. A segunda tentativa, reutilizando o toque calculado no início de cada micro-passo, deu 33,10 s contra 32,88 s no perfil de referência. Sem ganho demonstrado, também foi revertida; a instrumentação foi removida.
- Após reverter os experimentos, tipos, lint, testes e build foram aprovados novamente. O benchmark release daquela geometria registrou 0,551 de tempo decorrido por tempo simulado, seis bolas na bandeja, nenhuma repetida ou fora, e intervalo médio de 7,86 s. O texto do relatório foi corrigido para identificar o tempo decorrido; os nomes históricos dos campos JSON foram mantidos por compatibilidade. A orientação corrigida da pá exige nova medição; o modo continua aguardando o teste visual do mantenedor.
- Na revisão visual, o mantenedor indicou em `fotos/28-correcao-orientacao-pa-mantenedor.png` que a face da pá deve apontar tangencialmente ao giro. O teste de orientação falhou antes da correção; a placa e suas abas foram giradas 90° no gerador Blender e nos contatos físicos. Com o centro a 220 mm, a folga calculada era 56,8 mm e o teste de margem de 60 mm falhou; com o centro a 215 mm, o teste passou, mantendo a ponta da haste na borda da pá. A equivalência com a intenção visual e o comportamento completo permanecem sujeitos à validação do mantenedor.
- Após essa correção, tipos, lint, testes e build passaram: 184 testes aprovados e 3 ignorados. O benchmark release completou seis capturas, sem repetição ou bola fora, com razão de 0,518 de tempo decorrido por tempo simulado; o valor continua acima do orçamento de 0,5 e não é uma medição direta de CPU. O modelo visual foi regenerado e o executável release atualizado.
- O mantenedor rejeitou a tentativa acima: a pá continuou em pé e seu ponto de fixação na haste foi alterado. A pedido dele, essa tentativa foi desfeita, preservando a geometria anterior com as abas de 10°. A direção pretendida deve ser obtida sem deslocar a fixação: deixar de apontar para a frente do globo e passar a apontar na direção do movimento da haste. Os gates e o benchmark da tentativa rejeitada não comprovam a geometria restaurada.

## Ajuste visual a partir da comparação enviada pelo mantenedor

Continuação do escopo autorizado da F6b. Problema: reconstrução visual a partir de fotos; a ferramenta CAD não resolve a interpretação incorreta das peças. Foram lidos os READMEs locais de SolidCraft, OpenCADStudio e homebrew-freecad. O último é empacotamento Homebrew, não uma instalação Windows de FreeCAD. Reutilizar o gerador Blender/GLB existente mantém a correspondência com os contatos analíticos (DIR-ADR-006-01) e evita introduzir um segundo modelo.

Plano desta passagem:
- `src/physics/globe.rs`: girar a pá completa 90° em torno do eixo radial passando pela ponta da haste. O comprimento que seguia +z passa a seguir a tangente do giro. Preservar a haste e o ponto de fixação; transformar também as abas. Testar direção e fixação nas três pás, união das abas e limites reais da geometria transformada.
- `ferramentas/blender/globo_stresa.py`: usar a mesma transformação da física, inclusive no suporte visual; corrigir o sombreamento das tampas dos cilindros; afinar o aro e suas orelhas; substituir apoios frontais inclinados por colunas verticais junto da flange; dar forma mecânica ao acionamento, reduzir opacidade das peças transparentes e detalhar bordas, fixadores e reservatório.
- `assets/sorteio/globo_stresa.json` e `.glb`: registrar as dimensões visuais estimadas e regenerar o modelo. A foto não transforma estimativa em medida oficial.
- `docs-mentor/padroes-de-stack/blender.md`: registrar o procedimento já usado no projeto, sem novas dependências.
- Pesquisa 04 e esta narrativa: guardar evidências, limitações e resultado observado, sem encerrar a tarefa.

Aceite desta passagem: haste/fixação invariantes; comprimento das pás tangente ao movimento; modelo e contatos com a mesma transformação; comparação renderizada e captura real do modo; benchmark sem repetição ou escape de bolas. Os quatro ajustes fotogramétricos com erro <=3% continuam sendo um critério separado, ainda não demonstrado.

Proporcionalidade: pediram maior semelhança; proponho corrigir o gerador existente e os contatos da peça girada, do tamanho do pedido porque são as diferenças identificadas na comparação. A nota Blender registra o fluxo existente e não introduz plataforma CAD. Teste discriminatório da direção/fixação antes da implementação; suíte declarada após alterar contatos, pois há risco de captura e mistura. Sem alterações no solver ou nova engine.

Habilidades: planejamento e consistencia-do-projeto; padrões Rust e Bevy; processo de teste. Planejamento M, execução M; incerteza alta nas dimensões fotográficas, raciocínio moderado nas transformações, acoplamento moderado entre Blender/Rust, validação visual alta (dimensão dominante); perfil avançado, effort alto. A fidelidade exige inspeção visual, não é comprovada por testes numéricos.

### Descoberta durante a validação desta passagem

O teste de orientação falhou na forma antiga (183 passaram, um falhou) e passou com o giro em torno da fixação. Na atualização dos testes existentes houve erro de compilação por uso de operações indisponíveis nos tipos matemáticos próprios; corrigido para conjugado e produto explícito dos componentes. O teste de carga então detectou cinco bolas paradas no segundo tubo: a pá tangencial oferecia apoio e o controle aguardava esvaziamento para girar. Em `src/physics/sorteio.rs`, a partida agora ocorre ao cumprir o atraso configurado, permitindo desobstruir o tubo. Não houve remoção da asserção nem extensão do prazo do teste.

O render isolado mostra a pá na parte inferior como uma bandeja, com comprimento na direção do movimento e abas nas bordas anterior/posterior. Captura no Bevy confirma aro mais fino, colunas verticais, motor com tampas planas e reservatório menos opaco. A confirmação humana de fidelidade permanece pendente. O conjunto ainda não é uma réplica dimensional.

Validação desta passagem: tipos, lint, testes e build aprovados pelos comandos do Mentor; 184 testes passaram e 3 foram ignorados. Executável release recompilado. Captura real do modo inspecionada após o build. O aviso do driver de gamepad não impediu a captura nem a saída normal. A execução do benchmark se destina à regressão funcional; concorreu inicialmente com a captura gráfica e não constitui medição isolada de desempenho. Não houve commit, publicação ou fechamento. Permanecem as lacunas de sobreposição quantitativa, mecanismo interno e calibração de desempenho já registradas.

## Reconstrução do conjunto traseiro — referências 29 a 33

O mantenedor aprovou hastes e pás dianteiras. Prosseguir somente nas quatro pás traseiras e base central. O desenho lateral da base é trapezoidal, compatível com tronco de cone: largo atrás, estreito na saída das hastes; não equivale a um triângulo visto de frente. Primeiro registrar a leitura geométrica em estudo 2D, confrontando vistas frontal e lateral. Não transformar a projeção do contorno vermelho diretamente numa peça plana: a pá acompanha a calota e muda de profundidade. Usar as referências salvas e distinguir as duas rotações concêntricas.

Implementação desta passagem: perfil das pás traseiras estendido até 72 graus da calota, com largura variável e contato subdividido em 8 graus; gerador costura as seções em uma única casca contínua, removendo os braços soltos. Cubo visual em tronco de cone, preservadas as posições de saída das hastes. A colisão do cubo permanece uma aproximação arredondada preexistente; esta passagem não a apresenta como cone exato. Proporcionalidade: mudanças no JSON e gerador existentes, sem nova dependência; custo de mais trechos de contato precisa ser medido. Aceite: inspeção frontal/lateral do render e captura, teste de folga e suíte do sorteio; estimativas não são cotas oficiais.

Resultado do conjunto traseiro: teste de folgas aprovado; a primeira geometria falhou no teste de mistura (14% acima do centro, mínimo 15%). A inclinação foi reduzida de 55 para 40 graus; suíte aprovada pelo Mentor. Inspecionadas vistas ortográficas de frente e de lado. O primeiro build release foi bloqueado pelo executável aberto (acesso negado); solicitada ao mantenedor a liberação da janela. O GLB já foi regenerado. Não declarar benchmark antigo como evidência desta geometria. A aprovação visual das hastes/pás dianteiras foi registrada; aprovação do conjunto traseiro permanece pendente.

Após o mantenedor fechar a janela, o release foi recompilado com sucesso. Suíte: 184 aprovados, 3 ignorados. Build do Mentor aprovado. Projeções ortográficas da geometria ficaram na pesquisa 07; são vistas do modelo proposto, não medições do fabricante nem um estudo anterior ao código.

Benchmark da nova geometria: seis números distintos na bandeja, zero escapes, zero capturas vazias ou múltiplas, 19% das bolas acima do centro durante a mistura. 54,8 s simulados em 33,54 s decorridos (razão 0,612), acima da meta 0,50; não é medição direta de CPU. A subdivisão da superfície adiciona contatos e desempenho continua pendente. Captura final do Bevy inspecionada; tarefa aberta, sem commit.

## Folgas e faces corrigidas pelo mantenedor

Pedido autorizado: alongar hastes para fora e para frente, impedir passagem de bolas sob as pás e reduzir a torção traseira. Plano: JSON com ponta a raio 337 mm/z 195 mm; Rust e Blender orientam a pá dianteira como corda, preservando forma e fixação na ponta. Teste de margem antiga (> raio da bola) contradiz o pedido e é substituído por folga de 1 a 15 mm sob a placa e não interpenetração. A inclinação traseira passa a medir torção a partir da face meridional quase frontal, com 5 graus; antes o número era medido a partir da aresta. Proporcionalidade: mudanças nos parâmetros e transformações existentes, sem nova malha de contato ou dependências. Risco: mudança na mistura e captura; testar geometria, suíte e benchmark, sem inclinar novamente para mascarar falha. Manter a exigência de mistura como diagnóstico até medir.

Descobertas: a referência de torção quase frontal fez a borda interna de uma placa traseira ultrapassar a casca em 2,2 mm. Ajustada a folga nominal da linha-base para 10 mm; a folga real da superfície é menor por causa da largura e curvatura. A primeira suíte teve 181 aprovados e três falhas: interferência geométrica, fixture de captura com monte artificial apoiado numa pá parada, e mistura com 11% acima do centro. O teste isolado da gaveta agora remove apenas as formas dos rotores, mantendo todos os asserts de isolamento de uma bola; o teste completo mantém rotores. O mínimo de mistura não foi reduzido e a torção não foi aumentada para mascarar o resultado.

Na revisão da fixture, corrigido um erro da intervenção: limpar todos os rotores removia também os contatos das rampas (estrutura fixa representada na mesma lista). A exclusão agora se restringe a ROTOR_RODA e ROTOR_AGITADOR; os testes completos mantêm ambos. A geometria corrigida passou no teste de folgas e foi inspecionada numa captura do Bevy. O primeiro build release ficou bloqueado pela janela aberta; após o pedido de prosseguir, a recompilação foi concluída. A mistura permanece em investigação sem reduzir o mínimo de 15% nem alterar a orientação pedida.

Validação final desta passagem: 183 testes aprovados, 3 ignorados e uma falha preservada, globo_60_bolas_contidas_e_energia_em_patamar: 14,63% acima do centro, mínimo 15%. Geometria, carga, captura isolada e sorteio completo passaram. Lint aprovado; build de desenvolvimento e release gerados. Benchmark com carga real: seis bolas distintas na bandeja, nenhuma fora, nenhuma captura vazia/múltipla, 55,0 s simulados em 35,34 s decorridos (0,643; acima do orçamento 0,50). A estatística de mistura do ciclo completo foi 16%, cenário diferente do teste com bolas inicialmente na câmara. Não houve ajuste artificial do limiar nem mudança adicional da orientação para aprovar a suíte. Captura da geometria no aplicativo inspecionada. Tarefa segue aberta; desempenho, critério de mistura e validação humana permanecem pendentes.

## Boca menor e pás rentes — referências 36–38

Pedido autorizado: baixar a borda de coleta das pás e tornar a boca menor que o centro junto da saída. Plano desta passagem: perfil frontal analítico de dois trechos de revolução (z/raio: 0/0,345; 0,195/0,350; 0,270/0,330 m), malha Blender com os mesmos pontos; contato pela projeção mais próxima na meridiana, normal axial capaz de conduzir a bola para o maior raio. Limites dos tubos, classificação e telemetria acompanham o perfil. Pás dianteiras com duas faces para seguir os declives, linha-base a 4 mm da parede e espessura 4 mm, sem alterar a torção traseira.

Arquivos: JSON, kinematic.rs (perfil/contato/limites), globe.rs (montagem/classificação/testes), gerador Blender, pesquisa 04 e narrativa. Proporcionalidade: reaproveitar contatos analíticos e caixas arredondadas; sem engine nova, dependências ou módulos. Mudança maior que baixar uma pá porque o declive precisa existir no visual e no contato. Cobertura: planejamento/consistência e padrões Rust/Blender; invariantes DIR-ADR-006-01 preservadas (fronteiras prescritas, contato contínuo único). Complexidade alta em acoplamento e validação, carga M, perfil avançado e effort alto.

Aceite: boca menor, normals direcionadas à saída em ambos os lados; uma bola escoa da frente sem rotores; ausência de interpenetração das pás e folga estreita; testes de carga/captura/sorteio. Imagens de inspeção e benchmark após build. Valores são estimados, não dimensões de fabricante. O histórico do teste de mistura reprovado permanece; não baixar o limiar.

## Desfecho da execução — perfil abaulado (tarefa aberta)

Implementados o perfil compartilhado, aro menor, contato inclinado, limites dos tubos e duas faces por pá acompanhando a parede. A primeira validação detectou dois testes ainda dependentes do fundo cilíndrico e uma abertura de 3,83 mm na junção da aba. Corrigidas as fixtures para o declive e o repouso na gaveta fechada; a fixação da aba passou a derivar da própria face correspondente, sem relaxar a tolerância. Os testes novos foram acrescentados durante a implementação; não houve rodada vermelha isolada anterior a ela, portanto não se declara evidência de TDD para esses testes.

Evidências do Mentor: tipos `TASK-RF-031-tipos-1795036434164.log`, lint `TASK-RF-031-lint-1795036439962.log`, testes `TASK-RF-031-testes-1795036516261.log`, build `TASK-RF-031-build-1795036547081.log`, em `docs-mentor/.evidencias/logs/`. Suíte: 186 aprovados, 3 ignorados, nenhuma falha. O teste de mistura antes reprovado passou sem mudar seu mínimo nem a torção traseira. Release compilado, GLB regenerado e captura real inspecionada. Alterações posteriores limitadas a comentários e documentação.

Benchmark release final em `telemetry/benchmark_sorteio.json`: 55,25 s simulados em 36,19 s decorridos, razão 0,655 acima da meta 0,50; seis bolas distintas na bandeja, 54 na câmara, nenhuma fora e nenhuma captura vazia/múltipla. Os campos históricos de CPU medem relógio decorrido. Varredura obrigatória: permanece o custo acima do orçamento; nenhum novo achado de segurança, exposição pessoal ou gate vazio nesta passagem. Fidelidade dimensional e mecanismo interno continuam aproximações já documentadas.

Teste humano sugerido: iniciar com Espaço, observar a pá inferior em câmera lenta (C), girar com A/D e conferir a borda junto ao acrílico e o escoamento da frente para a saída. Inspeção visual humana ainda pendente; sem commit, push ou fechamento da tarefa.

## Queda de FPS após o sorteio

O mantenedor relatou redução de FPS depois das capturas e autorizou correção, commit e push. A cena do globo desativava o repouso por grupo mesmo com o sorteio concluído e os rotores parados. Em `src/physics/globe.rs`, habilitado o mecanismo existente de repouso apenas em `Finished`, preservando a física nas fases de carga, mistura e captura; sem dependências nem novo motor. Acordar por contato continua a cargo da cena. O estado concluído pode ser alcançado por timeout após 30 s, portanto uma bola ainda em movimento continua simulada até satisfazer os critérios de repouso.

Teste de transição cobre a ativação somente depois do fim. Diagnóstico release com 60 bolas e ciclo completo, seguido de 10 s simulados: 60 bolas em repouso, 1,62 s de relógio nesse trecho. Não é medição de FPS nem comparação controlada antes/depois; a melhora na máquina deve ser conferida pelo mantenedor. O diagnóstico adicional é ignorado na suíte de rotina e pode ser executado explicitamente. Mantém-se o risco anterior de desempenho durante a mistura.

## Taça suave sem vincos, bojo central livre de pás e conexões estruturais

O mantenedor apontou que o perfil de três pontos gerava dois cones retos com vinco brusco e queda reta da boca ao centro, além de peças visuais aparentemente soltas/flutuando, e decidiu dividir a evolução em duas partes: primeiro os acabamentos da taça, posicionamento central sem alcance direto das pás e conexões estruturais das peças; em etapa posterior, o mecanismo basculante ("poltrona/cadeira" com mola) de captura e soltura da bola.

Mudanças desta passagem:
- `src/physics/kinematic.rs`: `PerfilFrontal` avaliado como curva parabólica suave $C^1$ (tangente horizontal no maior diâmetro $z = 52\text{ mm}$, raio $352\text{ mm}$, reduzindo-se continuamente até $312\text{ mm}$ na boca em $z = 270\text{ mm}$) com projeção por Newton-Raphson na meridiana, eliminando o vinco angular entre trechos.
- `assets/sorteio/globo_stresa.json` e `src/physics/globe.rs`: recuo da divisão/junção do globo para $z = -58\text{ mm}$ (atrás das saídas dos tubos, deixando a metade frontal maior que a traseira); as 4 hélices traseiras cruzam por cima da divisão e sobram além dela até $z \le 20\text{ mm}$; posicionamento dos 10 tubos superiores ($z = 49\text{ mm}$) e do furo inferior de saída ($z = 52\text{ mm}$) na faixa livre entre as pás traseiras e as 3 pás dianteiras ($z \in [87, 203]\text{ mm}$), com trava nos testes geométricos impedindo sobreposição de qualquer pá com os tubos ou com o furo inferior.
- `ferramentas/blender/globo_stresa.py` e `assets/sorteio/globo_stresa.glb`: câmara gerada como superfície de revolução única de alta densidade axial (84 anéis suaves) sem vincos; divisão do globo em $z = -58\text{ mm}$ com dois anéis metálicos colados um no outro e apoiados nas colunas inferiores; pás dianteiras costuradas com as abas de $10^\circ$ em malha contínua moldada à parede e presas às pontas das hastes por sapata baixa ($3{,}8\text{ mm}$) em formato de cunha/rampa nos quatro lados (`sapata_em_rampa`) para as bolas deslizarem sem prender; buchas de saída das 3 hastes no cubo central; 4 hélices traseiras subdivididas suavemente e encaixadas por sapatas/luvas no rotor traseiro tronco-cônico; 10 tubos superiores e bocal do furo inferior contornados ponto a ponto na superfície 3D da taça; proteção traseira fechada com polias e correia; mesa e pedestal estendidos até a frente do globo mantendo a vitrine frontal das rampas aberta.

## Poltrona rotativa da catraca e pendências registradas

### Progresso realizado nesta rodada:
- Implementação da catraca basculante em sanduíche de 3 placas (placa central com berço em formato de poltrona para 1 bola e duas placas laterais com mancais cilíndricos e furo do eixo).
- Remoção da gaveta linear antiga e calibração do ciclo de captura com retenção de 3,0 segundos na posição aberta e velocidade lenta dos rotores aumentada em 50% (4,5 RPM).
- Calibração de alinhamento das duas máquinas lado a lado com mesas encostadas ($X = \pm 0,40\text{ m}$) e câmera centralizada no globo ativo e no mecanismo de captura com atalhos de foco (`[F1]`, `[F2]`, `[F3]`, `[F]`).
- Remoção do vão retangular vazio da catraca e fechamento das ranhuras laterais (peças 100% maciças com materiais opacos temporários para inspeção).

### Pendências e pontos incompletos anotados (para iteração com modelo de maior capacidade):
1. **Passagem da bola e visibilidade na catraca**: o furo inferior no acrílico do globo precisa de uma abertura/bocal visível com diâmetro calibrado para a saída da bola, e a catraca deve expor claramente o número da bola capturada enquanto retida no berço (evitar que fique escondida ou coberta pelas placas).
2. **Queda e transição para a mesa**: a bola atualmente atravessa a superfície plana da mesa para alcançar a caixa de rampas em zigue-zague interna. É necessário implementar a calha/corredor acrílico aberto (conforme CAD com colunas verticais de 190 mm e 68 mm) guiando a bola da catraca até a caixa sem atravessar a mesa.
3. **Mecanismo cinemático e colisor da catraca**: unificar o colisor físico do motor (atualmente baseado na simplificação analítica da gaveta/tubos) com a superfície rotativa 3D real da catraca, garantindo colisão completa e contínua em todo o corpo basculante.
4. **Acionamento e rotor**: modelagem do atuador mecânico lateral (biela, mola/pistão e solenoide articulado visível nos blueprints do CAD) e refinamento do rotor e suas conexões.
5. **Detalhes da estrutura de sustentação**: travessas estruturais, sapatas e braços do berço inferior conforme a vista frontal e fotos da TV.

## Modelo único `globo_stresa_th.glb`, física analítica completa, suavidade e otimização de desempenho

Nesta rodada, o mantenedor forneceu o modelo 3D próprio `assets/sorteio/globo3-catraca-completo-editato-th-2.7.blend` como modelo único definitivo do modo `--sorteio` (descartando os modelos anteriores) e aprovou duas ondas sequenciais de entregas com validação visual e técnica a cada etapa.

### Onda 1 · Integração do modelo único e fidelidade física (commits `415cdd5`, `a855c28`, `ca7afda`, `448c79a`)

1. **Pipeline não-destrutivo Blender → GLB (`415cdd5`):**
   - Criado `ferramentas/blender/preparar_globo_th.py` para exportar `assets/sorteio/globo_stresa_th.glb` diretamente de `assets/sorteio/globo3-catraca-completo-editato-th-2.7.blend` (sem jamais sobrescrever o `.blend` original), aplicando modificadores `Mirror` antes da limpeza de helpers, centralizando a hierarquia e preservando os nós móveis (`roda_de_pas`, `agitador`, `travas`, `catraca_rotativa`, `pino_trava`).
2. **Modo `--sorteio` com modelo único e automação de conferência (`a855c28`):**
   - `src/sorteio/mod.rs` passou a carregar exclusivamente `assets/sorteio/globo_stresa_th.glb`, adicionou `--iniciar` para conferência automatizada junto de `--captura` e `--foco <1|2|3>`, e corrigiu alertas de `clippy` (`collapsible_if`).
3. **Sincronização do agitador e eliminação de enganchamento de bolas (`ca7afda`):**
   - Investigação visual apontou bolas presas girando junto às pás do agitador por cunha aguda entre a haste inclinada e a aba interna da pá.
   - A haste passou a terminar em `r = 0,247 m` com `pedestal da asa` radial perpendicular até a pá-concha inclinada `10°` (`assets/sorteio/globo_stresa.json`, `src/physics/globe.rs` e `ferramentas/blender/preparar_globo_th.py`), mantendo folga mínima `> 64 mm` (> diâmetro da bola de `50 mm`).
   - Adicionado teste de regressão `sorteio_bolas_nao_ficam_presas_nas_pas_do_agitador`.
4. **Física analítica da catraca rotativa, calha em V, pino-trava retrátil e zigue-zague frontal (`448c79a`):**
   - Posição de repouso da `catraca_rotativa` fixada em `0°` (fechada sob o furo), girando até `-48,6°` para abrir e capturar exatamente uma bola.
   - Modelados analiticamente (sem malha arbitrária, preservando `DIR-ADR-006-01`): `ROTOR_CATRACA` (11 formas), `ROTOR_CALHA` (calha frontal em V sobre a mesa + anteparo frontal superior `"calha anteparo"` impedindo a bola de pular sobre o pino), `ROTOR_PINO` (pino-trava retrátil em `z = 0,3364 m`) e `ROTOR_ESTRUTURA` (caixa frontal em zigue-zague em `z = 0,36665 m`).
   - Baseline medido ao fim da Onda 1: `cargo test` 188/188 verdes; `--benchmark-sorteio` com 6 bolas na bandeja, 54 na câmara, 0 fora, 0 vazias, em `65,3 s` simulados / `45,70 s` decorridos (**razão `0,700`**, acima do orçamento `0,50`).

### Onda 2 · Telemetria, suavidade de rotação, otimização de pilha densa e frame pacing

Motivação relatada pelo mantenedor em teste ao vivo: queda severa de FPS quando os rotores desaceleram e ao sortear a última bola; velocidade lenta baixa demais; transições bruscas de rotação; ausência de indicador de FPS/frame rate alternável na tela.

#### Tarefa 1 · Overlay de FPS e telemetria alternável (commit `20b912a`)
- `src/physics/globe.rs`: adicionados `rpm_atual_roda()` e `rpm_atual_agitador()`.
- `src/sorteio/mod.rs` e `README.md`: registrado `FrameTimeDiagnosticsPlugin` e criado o painel `HudDesempenho` (canto superior direito) com alternância independente por **`[F9]`** e ocultação total da HUD por **`[X]`/`[F10]`** (estado preservado no `[R]`). Exibe FPS (instantâneo e médio), frame time (ms), física (ms/passo atual, média e pico vs alvo `4,17 ms`), passos fixos/frame (atual e pico), ilhas ativas/dormindo, bolas dormindo, contatos (candidatos, pares, fronteiras e micro-passos), RPM real dos rotores e flag de sono (`ON`/`OFF`).
- **Diagnóstico ao vivo revelado pelo painel (baseline antes da otimização):**
  - Mistura rápida (`57,0 rpm`): `185,7 FPS` médios (`7,42 ms/frame`), física em `2,52 ms/passo` (pico `3,90 ms`), 37 ilhas ativas, 2 pares em contato.
  - Captura lenta (`4,5 rpm`): colapso para **`32,0 FPS`** (`31,27 ms/frame`), física em `3,74 ms/passo` com **pico de `5,81 ms` (> `4,17 ms`)**, 60 bolas em 2 ilhas com 68 pares e 42 contatos de fronteira, gerando acúmulo de **6 a 10 passos fixos por frame** (espiral da morte).

#### Tarefa 2 · Velocidade lenta +50%, frenagem suave e retomada sincronizada na pá (commit `eab923b`)
- `assets/sorteio/globo_stresa.json`: `rpm_lento` da roda de pás e do agitador elevado em +50% de `4,5` para **`6,75 rpm`**; rampas estendidas (`duracao_desaceleracao_s`: `0,4 → 1,4 s`, `duracao_aceleracao_s`: `0,5 → 1,5 s`, `duracao_da_parada_s`: `1,0 → 2,4 s`).
- `src/physics/globe.rs`: criada `curva_suave(t)` (curva em S `smoothstep` $3x^2 - 2x^3$) aplicada em `Globe::comandar` para `ligado` e `mistura`, garantindo aceleração angular zero no início e no fim de cada transição (efeito de frenagem/aceleração progressiva sem trancos). Adicionado teste `sorteio_rampa_suave_e_velocidade_lenta_calibrada`.
- `src/physics/sorteio.rs`:
  - Em `SlowingForCapture`, a catraca só abre (e a contagem lenta só inicia) quando `mistura <= 0,30`, momento em que a 1ª pá chega sobre o furo já desacelerada (`~271°`).
  - **Descoberta em teste ao vivo do mantenedor:** a `6,75 rpm`, a próxima pá cruza o furo (`270°`) em `~2,70 s` após a abertura da catraca, mas `espera_da_catraca_s = 3,0 s` (calibrado para os antigos `4,5 rpm`) prendia o rotor até `~4,0 s`, fazendo a próxima pá subir quase até o topo antes de acelerar.
  - **Correção:** `espera_da_catraca_s` ajustado para `0,5 s` (tempo de assentamento no bolso antes de despejar para a calha, onde a bola segue exibida por `3,0 s` no pino-trava) e criada `verificar_proxima_pa_no_buraco()`, disparando `ReturningToNormalSpeed` no cruzamento exato da próxima pá sobre `270°`, protegido pelo teste `sorteio_retoma_velocidade_quando_proxima_pa_cruza_o_buraco`.

#### Tarefa 3 · Otimização exata da física em pilha densa e repouso antecipado (commit `2d91a90`)
Todas as otimizações preservam 100% o solver contínuo viscoelástico (Velocity-Verlet), as fronteiras analíticas (`DIR-ADR-006-01`) e o determinismo bit-a-bit por semente:
- `src/physics/kinematic.rs` e `src/physics/globe.rs`:
  - Criada `ZONA_CALHA` (`8`) para `ROTOR_ESTRUTURA`, `ROTOR_CALHA` e `ROTOR_PINO` (ativa apenas para `d.y < -(raio - 0,01)`), eliminando essas 15 formas da fase larga de todas as 54 bolas na câmara.
  - Adicionados `Rotor::toque_com_rotacao`, `Rotor::esfera_envolvente_com_rotacao` e `Fronteiras::toque_com_rotacoes`; `Fronteiras::velocidade_maxima()` pula rotores com `giro == 0.0` e calcula `rotacao(0.0)` uma única vez por rotor.
- `src/physics/scene.rs`:
  - Pré-cálculo das esferas envolventes dos rotores 1 vez por subpasso e das 6 rotações de rotores 1 vez por micro-passo (`tau` e `tau + dt_micro`), em buffers pré-alocados (zero alocação por passo).
  - Descarte rápido por distância ao quadrado (`length_squared`) no laço `O(n²)` de `formar_ilhas` e para pares inativos dentro de `integrar_ilha`.
  - Reaproveitamento do `Toque` de fronteira (`ContatoFronteira.toque_atual`) e da geometria de pares (`geom_pares`) entre a atualização de contatos e a 1ª metade do Velocity-Verlet (corta 50% das avaliações no mesmo `tau`).
  - Pulo das 5 rotinas de planos quando `planes.is_empty()` e pré-cálculo de `inv_mass`, `inv_inertia` e `m_eff_t` fora do loop de micro-passos.
- `src/physics/ball_contact.rs` e `src/physics/solver.rs`: caminho rápido sem `libm::powf` para expoente Hertziano $n = 1{,}5$ (`delta.sqrt()`, `delta * delta.sqrt()` e `ratio.cbrt()` ao quadrado), mais `pair_forces_first_half_com_geometria`.
- `src/physics/globe.rs` (repouso no fim do sorteio):
  - `allow_sleep` habilitado não apenas em `Finished`, mas também em `Finishing` assim que `ROTOR_RODA` e `ROTOR_AGITADOR` param por completo (`giro == 0.0`), permitindo que a ilha das 54 bolas na câmara durma durante os ~6 s em que a 6ª bola ainda é exibida na calha e desce o zigue-zague.
  - **Armadilha capturada pelo benchmark:** durante o `Finishing`, a 6ª bola apoiada contra o pino-trava dormiu e não acordou quando o pino desceu porque o pino translada `origem.y` sem `giro` angular (`velocidade_maxima() == 0.0`). Corrigido em `Globe::comandar` acordando automaticamente (`scene.wake`) qualquer bola dormindo abaixo da câmara sempre que `ROTOR_PINO.origem.y` varia.

#### Tarefa 4 · Proteção de frame pacing no Bevy, telemetria estável e validação final
- `src/sorteio/mod.rs`:
  - Adicionada `configurar_relogio` em `Startup` aplicando `Time::<Virtual>::set_max_delta(Duration::from_secs_f32(1.0 / 30.0))` (máximo de 8 passos fixos por frame a 240 Hz), impedindo espiral da morte do `FixedUpdate` diante de picos pontuais de GPU ou escalonamento do SO.
  - Refinada a telemetria do painel `[F9]` (`MetricasPerf`) para medir diretamente com `Time<Real>` (sem distorção de `max_delta`) e atualizar o texto em janela fixa de **`0,5 s`**, exibindo **FPS médio**, **`1% low`** (percentil 99 dos últimos 180 frames), **`mín 5s`** e **pior frame / pico de física dos últimos 5 s**, eliminando oscilação frame-a-frame e garantindo que qualquer queda recente fique registrada na tela e em prints.

### Evidências e comparações medidas (ANTES × DEPOIS em `--release`)

Máquina de medição: Intel Core i5-10400F (6 cores), 15 GiB RAM, AMD Radeon RX 6600 (Vulkan/RADV), Linux Ubuntu 26.04.

| Métrica / Cenário | Antes (baseline Onda 1 / T1–T2) | Depois (T3 + T4) | Ganho observado |
|---|---:|---:|---|
| **`--benchmark-sorteio` (razão relógio / simulado, meta `≤ 0,50`)** | `0,708` (`48,38 s` / `68,3 s`) | **`0,366`** (`26,34 s` / `71,9 s`) | **1,93× mais rápido** (dentro do orçamento `≤ 0,50`) |
| **Mistura rápida (`57,0 rpm`) — física / passo (alvo `4,17 ms`)** | `2,52 ms` média (pico `3,90 ms`) | **`1,41 ms` média** (pico `3,01 ms`) | **1,79× mais leve** (`59,6 FPS` VSync) |
| **Captura lenta (`6,75 rpm`, pilha densa 66–83 pares) — FPS** | `25,7 FPS` (`38,93 ms/frame`) | **`69,9–117,4 FPS`** (`8,53–15,30 ms/frame`) | **~2,7× a 4,5× mais FPS** |
| **Captura lenta — física / passo (alvo `4,17 ms`)** | `3,88 ms` média (**pico `5,34 ms`**) | **`2,23 ms` média** (**pico `3,30 ms`**) | **1,74× mais leve**, pico sempre abaixo do orçamento |
| **Passos fixos/frame na captura lenta** | `6` (pico `10`, espiral) | **`2–6`** (pico `≤ 8`, teto `max_delta`) | Espiral da morte eliminada |
| **Pós-sorteio (`Finished`, 60 bolas)** | `2,40 s` para 10 s simulados (`diagnostico_repouso_apos_sorteio`) | **`0,34 s`** para 10 s simulados · **`60,5 FPS`** · **`0,11 ms/passo`** · **60/60 dormindo** | **7× mais rápido**, 0 ilhas ativas |
| **Suíte completa `cargo test` (debug)** | `62,59 s` (188 testes) | **`33,19 s`** (190 testes, 0 falhas, 4 ignorados) | **1,89× mais rápida** |

### Onda 3 · Pás `th-2.8.1`, números sublinhados, saída dos tubos e alinhamento 3D do colisor do agitador

Relatório técnico consolidado (com medições, análises de causa raiz e tabelas comparativas): `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`.

1. **Pás `th-2.8.1` simetrizadas em 3×120° (commit `28a49ad`):**
   - `ferramentas/blender/preparar_globo_th.py` passou a extrair a pá mais limpa (Setor 0) de `assets/sorteio/globo3-catraca-completo-editato-th-2.8.1-atual.blend` e replicá-la simetricamente a `0°`, `120°` e `240°` ao exportar `assets/sorteio/globo_stresa_th.glb`, sem jamais sobrescrever os `.blend` do mantenedor.
2. **Números grandes sublinhados e correção da queda nos tubos de carga (commit `af52b75`):**
   - `src/sorteio/mod.rs`: textura das bolas ampliada de `256×192` para `512×384` com dígitos `0–9` em SDF vetorial anti-aliased e traço preto sublinhado, fiéis à referência da Mega-Sena.
   - `src/physics/kinematic.rs` e `src/physics/globe.rs`: diagnosticado o **efeito giroscópico/centrífugo de Routh** nos tubos verticais estreitos (`R = 28,5 mm`, folga `3,5 mm`), onde uma perturbação lateral sustentava órbita helicoidal lenta (`~1,8 g` centrífugo, `μ = 0,90`, rolamento plano `0,003`) por até `1,58 s`. Corrigido via silenciamento cilíndrico vertical em `Tambor::toque_parede` e material conformal côncavo (`rolling_resistance_mult: 12.0`, `mu: 0.45 / 0.35`) restrito aos 10 tubos de carga. Coberto pelo teste multi-semente `sorteio_bolas_caem_dos_tubos_sem_se_debater` (10 sementes `2026..=2035` esvaziam em `0,33–0,53 s`).
3. **Auditoria geral da física e alinhamento 3D exato do agitador (`src/physics/globe.rs`, `assets/sorteio/globo_stresa.json`):**
   - Motivação: na semente `2030`, bolas pararam aparentemente sem apoio sobre a pá lateral (`40`, `44`) e bolas (`21`, `28`) apareceram atravessadas pela haste metálica visual.
   - Auditoria geral (`solver.rs`, `ball_contact.rs`, `scene.rs`, `kinematic.rs`): integrador contínuo, atrito Mindlin, rolamento/pivô, sono por ilhas e demais colisores do globo (`roda_de_pas`, `camara`, `catraca`, `calha`, `pino`, `zig-zag`) íntegros. Registrada observação sobre `support_force` (`solver.rs:1639`), que soma `-m·(g·n)` em contato raso, sem capacidade de deter esfera livre sem batente.
   - Causa raiz comprovada em Raio-X 3D no Blender: a haste e o pedestal analíticos estavam no plano `0,00°` (`y = 0`), deslocados `24,5 mm` (`5,72°`, quase 1 raio de bola) abaixo da haste visual real de `th-2.8.1` (`base` em `-1,49°`, `ponta` em `+5,72°`), enquanto o colisor retangular antigo da pá/abas sobrava além da malha visual formando uma prateleira invisível.
   - Correção: adicionados os campos polares opcionais `base_angulo_graus`, `ponta_angulo_graus`, `angulo_inicio_graus` e `pedestal_angulo_graus` em `src/physics/globe.rs` e calibrados em `assets/sorteio/globo_stresa.json` diretamente sobre a malha `th-2.8.1` simetrizada (`abas_altura_m = 16 mm`, abertura `42°`). Atualizado `globo_geometria_bate_com_o_json` e adicionado o teste de regressão `sorteio_bolas_nao_atravessam_haste_alinhada_do_agitador`.

### Gates verificados nesta rodada
- `cargo clippy -- -D warnings`: aprovado sem alertas.
- `cargo test --quiet`: **192 aprovados, 0 falhas, 4 ignorados** (`34,15 s`).
- `cargo test --release diagnostico_repouso_apos_sorteio -- --ignored --nocapture`: 60/60 bolas dormindo em `0,34 s` decorridos.
- `cargo run --release --quiet -- --benchmark-sorteio`: 6 bolas `[13, 58, 41, 3, 5, 27]`, `67,4 s` simulados em `24,11 s` decorridos (**razão `0,358`**, orçamento `≤ 0,50`), 6 na bandeja, 54 na câmara, 0 fora, 0 vazias, `15,2%` acima do centro (`telemetry/benchmark_sorteio.json`).
- Conferência visual no Blender (sobreposição Raio-X dos colisores) e no Bevy (`--release`, `--sorteio --iniciar --captura`): verificadas mistura rápida (`57,0 rpm`), captura lenta (`6,75 rpm`), queda limpa nos tubos, números grandes sublinhados e pós-sorteio com colisor alinhado sem bolas atravessadas pela haste.

## Desfecho

As entregas planejadas para integração do modelo único `globo_stresa_th.glb` (`th-2.8.1` simetrizado em 3×120°), física analítica fiel da catraca/calha/pino-trava/zigue-zague, alinhamento 3D exato da haste, pedestal e pás do agitador, correção do efeito orbital de Routh nos tubos de carga, números grandes sublinhados nas bolas, overlay de telemetria `[F9]`, velocidade lenta em `6,75 rpm` com rampa suave sincronizada na pá, otimização exata do solver de pilha densa (atingindo razão `0,358 ≤ 0,50`), repouso antecipado em `Finishing` e proteção contra espiral da morte (`max_delta = 1/30 s`) foram implementadas e validadas nos testes, no benchmark e em execução visual real, com relatório técnico salvo em `docs-mentor/rascunhos/analises/relatorios/2026-12-01--relatorio-fisica-desempenho-e-colisores-sorteio.md`. Fechamento autorizado pelo mantenedor no Portão 2.

```json mentor:memoria
{
  "resultado": "Modo --sorteio completo com modelo único th-2.8.1 simetrizado (3×120°), carga limpa pelos 10 tubos, captura analítica por catraca/calha/pino-trava/zigue-zague, agitador 3D alinhado sem penetração nas hastes, números grandes sublinhados, overlay [F9], 192 testes verdes e benchmark em 0,358 (meta <= 0,50).",
  "aprendizados": [
    "Em tubos verticais estreitos (folga 3,5 mm), resistência ao rolamento plana gera aprisionamento orbital giroscópico de Routh; contato conformal côncavo localizado nos tubos resolve a queda para 0,33–0,53 s sem alterar o restante do globo.",
    "Desalinhamentos angulares pequenos (5,72° / 24,5 mm) entre malha visual e colisor analítico da haste produzem interpenetração visual e prateleiras fantasmas; sobreposição Raio-X no Blender detecta imediatamente qualquer desvio.",
    "Em pilha densa a 240 Hz, pré-cálculo de esferas envolventes e rotações dos rotores, ZONA_CALHA, descarte por length_squared, reutilização de geometria no Velocity-Verlet, repouso antecipado em Finishing e max_delta = 1/30 s derrubam a razão de 0,708 para 0,358 preservando determinismo bit-a-bit."
  ],
  "limites_conhecidos": [
    "Materiais realistas PBR, iluminação de estúdio, cenário de TV, placar destacado na tela e trilha/efeitos sonoros ficam para as próximas fatias de acabamento.",
    "A calibração experimental de atrito/restituição contra vídeo (F5) e demonstrações comparativas (F7) permanecem em fatias próprias do épico."
  ]
}
```
