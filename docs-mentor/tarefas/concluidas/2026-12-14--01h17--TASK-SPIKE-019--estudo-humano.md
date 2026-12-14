# TASK-SPIKE-019 · E11 contrato v2: nomes do Bevy em todas as engines, presets no conjunto comum, exclusivas por engine, painel de Desempenho comum, esquema com até 10 globos e o código movido para benchmark/engines/

## A resposta
O código do E11 sai do laboratório e passa a morar em `benchmark/`, ao lado do esquema e dos
resultados. Os arquivos foram movidos com `git mv`, e o histórico segue pelo `git log --follow`.
O `nucleo_nativo` entrou no workspace do Cargo. Os gates agora o conferem: tipos, lint com
`-D warnings` e os testes dele.

O contrato do painel passou à versão 2 (`benchmark/contrato/painel.json`):
- 39 configurações com os nomes do painel [G] do Bevy;
- o tipo de cada uma: liga, escolha ou valor com faixa e passo;
- o grupo e quem tem cada uma entre as cinco engines. "a_confirmar" fica para a fatia de cada
  engine e, até lá, não aparece;
- os presets Mínima, Média e Alta, que só ligam o que as cinco têm (conferido por script) e guardam
  a intenção ("padrao" = o valor calibrado de cada engine);
- a calibração por engine. O Bevy parte dos valores do Show Máx; a Godot fica para a TASK-SPIKE-017;
- o painel de Desempenho comum: FPS, 1% low, mín 5s, Frame, pior 5s, Física, Hz × sub e Contatos;
- o limite de 1 a 10 globos.

O esquema das rodadas aceita até 10 globos e valores numéricos nas configurações, sem mudar de
versão. As rodadas gravadas continuam válidas.

A Godot lê o v2 com o que já fazia:
- o painel mostra só o que ela tem, o que o projeto já aplica e o que o renderizador consegue;
- os presets desligam o VSync, e `--vsync=1` o religa;
- entram o Tonemapping com as opções dela (Nenhum, ACES, AgX, Reinhard, Filmic) e as teclas G
  (gráficos) e F (desempenho).

No Android, a medida lê pelo Java (`JavaClassWrapper`, sem plugin nem Gradle):
- a RAM, pelo `/proc/meminfo`;
- o pico do processo, pelo VmHWM de `/proc/self/status`;
- a temperatura, pelo `/sys/class/thermal`;
- a taxa da tela, pelo `Display.getMode().getRefreshRate()`.

O acesso a arquivos da Godot passa pelo Java e recusa caminhos fora do app. O Java lê esses
caminhos direto. A taxa de 20 Hz da `screen_get_refresh_rate` deixa de ser gravada.

## O que foi descartado
Nada do código do laboratório foi descartado: tudo foi para `benchmark/`, porque o E11 virou o
software de teste de engines e deixou de ser experimento. Ficaram no laboratório só arquivos gerados
e fora do git:
- os atalhos `.desktop` antigos;
- a pasta vazia `codigo/saida`;
- as saídas antigas em `e11-engines-nativas/saida/`.

O perfil de release próprio do `nucleo_nativo` saiu, porque um membro do workspace tem o perfil
ignorado pelo Cargo. O `construir.mjs` passa o mesmo perfil (lto, codegen-units 1, panic abort) por
`--config`. O `Cargo.lock` próprio também saiu: o núcleo usa o da raiz.

## A tarefa que isto destrava
TASK-SPIKE-020 (o app Bevy como referência do contrato v2) e, depois dela, TASK-SPIKE-017 (Godot no
nível do Bevy, com calibração e a investigação do Android).

## Desfecho e Validacao Real
**O que foi conferido:**
- **Gates** por `task gates` (14/12/2026): os 5 aprovados (tipos, lint, testes, build,
  determinismo), já com o `nucleo_nativo` no workspace.
- **Esquema:** `node benchmark/registro.mjs validar` aceita as três rodadas do Android e uma cópia
  com 10 globos e valores numéricos, e recusa a de 11 globos (`globos must be <= 10`).
- **`preparar.mjs --android --exportar`** pelos caminhos novos: Linux em
  `benchmark/engines/godot/exportado/linux/` e APK de 38 MiB em `benchmark/servidor/web/apk/`.
- **Godot no desktop:** imagens da Mínima e da Alta, com o painel v2 por grupos e só o que a Godot
  tem. Houve uma rodada de diagnóstico com `--medir`, enviada a uma porta sem servidor para não
  entrar em `benchmark/resultados/`. Ela passou no esquema: Mínima, 936,7 FPS, digest ok, VSync
  desligado pelo preset, RAM 15 GB, 119,93 Hz, pico do processo 331 MB, tarefa TASK-SPIKE-019.
- **Servidor** rodado de `benchmark/servidor/` numa porta livre: serve o painel v2, o
  `disponivel.json`, o APK e a página de links, cuja tabela de presets já lê o v2.
- **Atalhos** gerados em `benchmark/atalhos/`, apontando para o executável novo.

**Conferido no M35 (14/12/2026):** o APK novo foi instalado pelo adb por Wi-Fi, e o mantenedor mediu
deitado a Mínima (04-11-18Z) e a Média (04-12-39Z). Pelo Java vieram:
- RAM: 7,3 GB;
- pico do processo: 734 e 991 MB;
- taxa da tela: 120 e 60 Hz.

A temperatura segue nula, com o motivo: o sistema não deixa ler `/sys/class/thermal` nem pelo
Java. O log do app não teve exceção do Java.

A taxa gravada é a do modo da tela no fim da rodada, e o Android troca de modo sozinho. Na Média, a
GPU (46,7 ms) deixou o FPS em 20 cravado, que é 60 ÷ 3 com o VSync. Na Mínima, deu 43 a 120 Hz.

**Armadilhas:**
- **Doc-tests vazios.** O gate de testes leu a última linha do `cargo test`, que era a dos
  doc-tests vazios do `nucleo_nativo` ("0 passed"), e declarou "nenhum teste executado" com a suíte
  inteira verde. Correção: `doctest = false` no núcleo, que não tem exemplos na documentação. O
  defeito do mentor (ler só a última linha) vai como achado.
- **Membro do workspace.** O perfil de um membro do workspace é ignorado.
- **Caminhos relativos.** `export_presets.cfg` grava o caminho de saída relativo ao projeto.
- **`get` no `JavaClass`.** Chamar `Paths.get` pelo `JavaClass` colidiria com o `Object.get` do
  GDScript; por isso entra o `FileSystems.getDefault().getPath`.

**Descoberta do mantenedor no meio da tarefa** (registrada na TASK-SPIKE-017): a lentidão da Godot
no M35 era o celular em pé.
- Deitado, com os mesmos pixels, a GPU caiu de 31,6 para 18 a 20 ms e a média subiu de 23 para
  40 e 43 FPS.
- O 40 fixo é o VSync numa tela de 120 Hz (120 / 3).
- A direção para a interface: maior no celular, com a mesma proporção da tela no PC e no celular.

**Achado fora do escopo:** a cena da Godot ainda vem de
`.mentor-saidas/spikes/e2-plataforma-web/codigo/web/cena`, que não está no git. Num clone novo, o
`preparar.mjs` não acha a cena.

## Plano aprovado no Portão 1 (14/12/2026)

**O que muda:**
1. **O código sai do laboratório para `benchmark/`** (com `git mv`, preservando o histórico):
   `benchmark/contrato/painel.json`, `benchmark/servidor/` (`servir.mjs` e `web/` com `nativo.html` e
   `engines.json`), `benchmark/nucleo_nativo/`, `benchmark/microteste/`, `benchmark/engines/godot/`
   (`preparar.mjs`, `extensao/`, `projeto/`) e `benchmark/atalhos/`. O `.gitignore` deixa de fora os `bin/`,
   a cena copiada, o `.godot/`, os exportados, a chave, o `servidor.txt`, os APKs e o `saida/`. As saídas
   brutas antigas ficam em `.mentor-saidas/.../saida/`.
2. **O `nucleo_nativo` entra no workspace do Cargo**, e os gates (tipos, lint, testes) passam a conferi-lo.
   A extensão da Godot fica fora (o `gdext` é pesado para todo gate).
3. **`painel.json` v2:** dicionário de configurações com os nomes do Bevy, o tipo (liga, escolha, valor com
   faixa e passo), o grupo e o que cada engine tem (`tem` por engine; o que não tem não aparece); presets
   Mínima, Média e Alta só com o conjunto comum, guardando a intenção; calibração por engine com os valores
   de partida do Bevy (dos presets dele) e da Godot (os atuais), afinados com o mantenedor na
   TASK-SPIKE-017; painel de Desempenho comum com os campos do Bevy (FPS, 1% low, mín 5 s, Frame e pior
   5 s, Física ms e Hz × sub, Contatos).
4. **Esquema:** até 10 globos e efeitos com valor numérico. Só alarga, então segue na versão 1 e a rodada
   gravada continua válida.
5. **Godot lendo o v2** com o que ela já faz, para não quebrar até a TASK-SPIKE-017 (que traz os ajustes de
   valor e o painel completo).
6. **Medidas no Android** (da revisão da TASK-SPIKE-012): RAM, memória do processo e taxa da tela pelo
   `JavaClassWrapper` da Godot, sem plugin nem Gradle; se não der, null com o motivo. A taxa deixa de gravar
   os 20 Hz enganosos.
7. **Registros:** ADR-009 com as pastas novas, `benchmark/OBSERVACOES.md` com os caminhos novos, mapa da
   documentação.

**Critérios de aceite:** os gates passam com o `nucleo_nativo` no workspace; `node benchmark/registro.mjs
validar` aceita as rodadas que existem; a Godot abre no desktop com o painel v2 e mede; o APK sai pelos
caminhos novos; `git log --follow` mostra o histórico de uma fonte movida; não sobra fonte do E11 no
laboratório.

**Riscos:** caminhos relativos quebrados (servidor, `engines.json`, atalhos `.desktop`, `preparar.mjs`),
reimportação da Godot na pasta nova, o `JavaClassWrapper` não alcançar o serviço do Android (fica null com
motivo).

**Proporcionalidade:** pediram o contrato comum; proponho também mover o código e adaptar a Godot ao v2,
porque sem isso ela quebra até a 017. M/M em vez de P/M.

**Avaliação:** moderada; dimensão dominante: acoplamento (muitos caminhos mudam juntos). Geral, effort
médio.
