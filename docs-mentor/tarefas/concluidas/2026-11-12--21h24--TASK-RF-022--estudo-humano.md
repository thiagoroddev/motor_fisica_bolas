# TASK-RF-022 · Modo desafio da falta por fora da barreira no ângulo

Plano de referencia: docs-mentor/rascunhos/planejamentos/2026-11-12--desafio-da-falta-por-fora-da-barreira.md
<!-- mentor:plano:inicio sha256="35491727047183e6777f7e5ac757a0a50883da7c7f833431ca34d4a2cae2944a" -->

# Desafio da falta por fora da barreira

Rascunho aberto em 12/11/26 00:33.

> Rascunho nao e tarefa: sem gate, sem criterio de aceite, fora da fila.
> Sai daqui de quatro jeitos: requisito · ADR · tarefa · descartado com uma linha.

## Pedido original

> "faça alguma melhoria visual ou de mecanica que deixe mais divertigo e legal de jogar. [...] criando mais um modo usando outros anteriores melhorados ou um novo com o motor de fisica de bolas sempre incluido pq é o principal"

> "Falta por fora da barreira, no ângulo. Apenas esse, usando a fisica da bola de futebol de campo."

## Problema

Os quatro modos (sala, `--carrinho`, `--falta`, `--biomecanica`) são bancadas de laboratório: nenhum tem objetivo, pontuação nem retorno ao jogador. O motor não tem uma vitrine jogável em que a física da bola seja o próprio desafio.

**Problema canônico:** balística externa de esfera com rotação (efeito Magnus, a "falta com curva"); no desenho de jogo, o laço mirar, disparar, observar e ajustar dos jogos de artilharia e de quebra-cabeça físico.

## Solução sugerida e alternativas

A solução sugerida (escolhida pelo mantenedor entre as opções apresentadas) é um desafio único: cobrar a falta com a bola de futebol de campo, passar por fora da barreira e acertar o ângulo.

| Prática | Resolveria o caso? | Custo | Situação |
|---|---|---|---|
| Lançamento paramétrico (direção, altura, força e efeito), como nos jogos de bola parada e de golfe | Sim. A sonda achou 1.127 soluções em 66.150 cobranças | Baixo: reusa `BallLaunchConfig` em `DirectLaunch` | **Escolhida** |
| Chute pela chuteira anatômica do `--falta` (contato contínuo) | Em tese, com mais fidelidade do pé | Alto: a mira hoje é fixa em +X, o envelope de saída não foi medido para este cenário e o controle é de laboratório | Evolução futura; a arena daqui serve à TASK-RF-008 |
| Golpe excêntrico instantâneo (`apply_articulated_strike`, "onde bater na bola") | Não bem: desvio de 0,3 R gera cerca de 1.100 a 1.200 rpm, o dobro de uma falta real, e não muda a direção de saída | Médio | Descartada; a ADR do contato trata esse golpe como exceção legada |
| Motor de terceiros (Avian, Rapier) para bola, gol e barreira | Perderia a aerodinâmica calibrada | Alto | Descartada pela DIR-ADR-003-01 |

**Estado da arte e custo de oportunidade.** A física é o diferencial do projeto e não há biblioteca que a substitua. Para o acabamento: `bevy_hanabi` (partículas), `bevy_tweening` (animação) e `bevy_egui` (HUD) cobririam partes pequenas; a compatibilidade delas com o Bevy 0.20 não foi verificada e o que restaria construir é quase tudo. Semanas economizadas por adotá-las: perto de zero. Nenhuma dependência nova.

## Evidência medida no planejamento

Sonda headless fora do repositório (pasta temporária da sessão), compilando `src/physics/` sem alterações:

- **Curva do motor:** a 26 m/s, 250 rpm de efeito lateral desviam 1,92 m em 20 m; 500 rpm, 2,96 m; 800 rpm, 3,59 m.
- **Cenário proposto:** de 66.150 cobranças simuladas, 1.127 (1,7%) cumprem o objetivo, 269 acertam o ângulo por cima da barreira, 13.634 batem na barreira e 6.234 são gol fora do ângulo.
- **Sem efeito não há solução:** nenhuma cobrança com 0 rpm acerta o ângulo. As soluções por fora começam em 200 rpm.
- **Janela de mira:** a 26 m/s com 400 rpm, 1,6° de direção por 2,2° de altura; com 600 rpm, 2,5° por 2,3°.

Os testes de aceite 2 e 3 reproduzem essas conclusões dentro do repositório.

## Desenho do jogo

Referencial do campo: X para o gol (como no `--falta`), Y para cima, Z lateral.

- **Cenário:** bola na marca; linha do gol a 20 m; gol oficial de 7,32 × 2,44 m com o centro 2 m para o lado, de modo que a trave de perto fique a 1,66 m da linha reta da bola. Barreira de 4 bonecos (0,50 × 1,85 m cada) a 9,15 m, cobrindo a linha da bola à trave de perto com 24 cm de sobra.
- **Alvo:** retângulo de 0,89 × 0,79 m no ângulo da trave de perto, aceso e pulsante.
- **Controles:** `←/→` direção, `↑/↓` altura, `W/S` força (18 a 32 m/s, mostrada em km/h), `A/D` efeito (até 800 rpm para cada lado), `Shift` ajuste fino, `Espaço` chuta, `R` repete, `C` troca a câmera, `P` pausa.
- **Prévia parcial:** só os primeiros 6 m da trajetória, calculados pelo próprio solver. Termina antes da barreira, e o resto o jogador precisa ler.
- **Aprendizado entre tentativas:** rastro fantasma das 3 últimas cobranças, marcas de onde a bola cruzou o plano da barreira e o do gol, e o erro em texto ("0,42 m para fora do alvo").
- **Desfechos:** no ângulo por fora (objetivo), no ângulo por cima, gol, trave, barreira, fora.
- **Pontuação:** estrelas pelo número de tentativas até cumprir o objetivo (3 até a terceira, 2 até a sexta, 1 depois). Sem gravação em disco.
- **Câmera:** atrás da bola na mira; segue a bola no voo; câmera lenta automática (0,25×) ao passar pela barreira e nos últimos 4 m.
- **Visual:** gramado listrado (textura gerada em código), linhas da área, gol com rede em grade que estufa com a bola, bonecos da barreira, céu com neblina de distância, HDR com bloom, rastro colorido pela rotação.
- **HUD de jogo (Bevy UI):** painel compacto de direção, altura, força e efeito; tentativas e estrelas; faixa de resultado com a telemetria do chute (velocidade de saída, rpm, curva lateral em metros, folga na barreira, velocidade no gol).

## O que muda, arquivo por arquivo

- [NEW] `src/desafio/mod.rs`: `run()`, fases `Mira`, `Voo` e `Resultado`, recursos e ligação dos sistemas; passo de física a 240 Hz com 4 subpassos por `step_ball_with_bodies`, com os planos num recurso (sem alocar no laço).
- [NEW] `src/desafio/regras.rs`: sem Bevy. Geometria do desafio, `Cobranca`, `simular`, `classificar`, `Desfecho` e estrelas, com os testes unitários.
- [NEW] `src/desafio/campo.rs`: corpos de contato (traves, travessão, painéis da rede, barreira) e cenário visual.
- [NEW] `src/desafio/controle.rs`: teclado para `Cobranca`, disparo e repetição.
- [NEW] `src/desafio/camera.rs`: câmeras e câmera lenta automática.
- [NEW] `src/desafio/hud.rs`: painel, tentativas, estrelas e faixa de resultado.
- [NEW] `src/desafio/efeitos.rs`: prévia parcial, rastro, fantasmas, marcas de cruzamento, pulso do alvo e rede que estufa.
- [MODIFY] `src/main.rs`: `mod desafio;`, a flag `--desafio` e a linha do `--help`.
- [MODIFY] `README.md`: seção 4.2 com o modo e as teclas.

Nenhum arquivo de `src/physics/` muda. Registros gerados pelo mentor: requisito RF-6, a tarefa e os índices.

## Critérios de aceite

1. `cargo run -- --desafio` abre o modo e `--help` o lista.
2. `desafio::regras::tests::sem_efeito_nao_ha_solucao`: numa grade de direção, altura e força, nenhuma cobrança com 0 rpm dá o desfecho objetivo.
3. `desafio::regras::tests::existe_solucao_por_fora_no_angulo`: a cobrança de referência cumpre o objetivo e continua cumprindo com ±0,25° de direção e de altura.
4. `desafio::regras::tests::cada_desfecho_tem_um_caso`: um caso de referência para barreira, ângulo por cima, gol, trave e fora.
5. `desafio::regras::tests::simulacao_e_deterministica`: a mesma cobrança dá o mesmo cruzamento, bit a bit.
6. `desafio::regras::tests::previa_coincide_com_o_voo`: os pontos da prévia são os do voo real nos primeiros 6 m.
7. `desafio::regras::tests::rede_segura_a_bola`: a bola que entra a 25 m/s termina parada dentro do gol.
8. `desafio::regras::tests::estrelas_por_tentativas`.
9. Gates declarados (`cargo check`, `cargo clippy -- -D warnings`, `cargo test`, `cargo build`) verdes por `mentor task gates`.
10. `git diff --stat -- src/physics` vazio.

O método do projeto é TDD: os testes 2 a 8 são registrados vermelhos antes da implementação.

## Impacto, riscos e corte

- **Impacto:** modo novo e isolado; os modos atuais e o solver não mudam; `main.rs` ganha uma flag.
- **API do Bevy 0.20** para bloom, neblina, HDR e UI: o fonte está no registro local do Cargo e é conferido na execução.
- **Bola atravessar a rede:** os painéis são finos e a bola chega a cerca de 25 m/s; a janela de micro-passos do solver cobre, e o teste 7 prende.
- **Dificuldade:** a janela de 1,6° a 2,5° pode frustrar. Os fantasmas e o erro em texto reduzem isso, e a posição da barreira é uma constante fácil de afrouxar.
- **Sobreposição com a TASK-RF-008:** o gol oficial e a barreira são parte do cenário daquela fatia. A arena fica em `desafio::campo`, pública, e o achado é anotado na TASK-RF-008 para o replanejamento dela.
- **Terceira definição de gol no código** (`carrinho/arena.rs`, `biomecanica/flight.rs` e esta): consolidar exigiria refatorar dois modos e fica fora desta tarefa.
- **Ordem de corte se o tamanho estourar:** rede que estufa, depois bloom e neblina, depois a segunda câmera.

**Dependências novas:** nenhuma.

**Proporcionalidade:** pediram um desafio de falta divertido de jogar; proponho um modo com 7 arquivos novos, 2 editados, um requisito e uma tarefa. É do tamanho do pedido porque um modo jogável precisa de regra, cenário, controle, câmera, HUD e retorno visual, e separar por responsabilidade mantém a regra testável sem abrir janela. Não entram: estrutura para várias fases, gravação de recordes, som, goleiro, outras posições de falta e mudanças no solver. O acabamento visual é a parte de "melhoria visual" do pedido e tem ordem de corte.

## Decisões aplicáveis

- **DIR-ADR-003-01** (contato no solver próprio): cumprida. Traves, rede e barreira são `ContactBody::fixed` no `step_ball_with_bodies`; o lançamento define o estado inicial da bola e não é colisão, então a exceção do golpe instantâneo não é usada.
- **DIR-ADR-004-01** (implementos): não se aplica.
- **Bevy 0.20 estável:** cumprida, sem crates novas.
- **Pesquisas por modo de jogo:** não se aplica; o modo não acrescenta pesquisa nem parâmetro físico.
- **Decisões irreversíveis do contexto:** física em `f64` e `f32` só na interpolação; nenhum `Vec` alocado no laço de subpassos.

## Reuso

- **Existentes:** `ActiveBall`, `spawn_active_ball`, `interpolate_ball_visuals`, `BallContactBodies`, `step_ball_with_bodies`, `BallLaunchConfig`, `CANONICAL_FOOTBALL`, `SURFACE_NATURAL_TURF`, `SURFACE_GOAL_POST`, `RoundedBox` e `ContactBody::fixed`; o padrão das traves de `carrinho/arena.rs`; a ideia de desfecho de `biomecanica/flight.rs`; o padrão `docs-mentor/padroes-de-stack/port-oop-to-bevy-ecs.md`.
- **Novos:** os sete arquivos de `src/desafio/`, pelas responsabilidades acima.

## Habilidades

- **Planejamento:** `planejamento`.
- **Execução:** `port-oop-to-bevy-ecs` (recursos e sistemas do modo), `test-design` (testes da regra), `physics-test-validator` (prova de que o desafio tem solução), `ui-design` (HUD).

## Avaliação

| | Tamanho | Complexidade | Dimensão dominante | Perfil | Effort |
|---|---|---|---|---|---|
| Planejamento | M | Moderada | incerteza (resolvida pela sonda) | geral | médio |
| Execução | G | Alta | validação discriminatória (visual e sensação só se conferem a olho) | avançado | alto |

Cerimônia Standard, tipo RF, esforço M/G.

## Discordância

- **O que eu faria diferente:** nada no escopo escolhido.
- **O que me preocupa:** é o quinto modo e a terceira definição de gol; o épico da falta fica parcialmente sobreposto; um desafio único tem vida curta depois de resolvido.
- **O que existe pronto que faz 80% disso:** nada fora do projeto. Dentro dele, o lançador e o contato com corpos já fazem cerca de metade do modo.

## Validação manual sugerida

1. `cargo run -- --desafio`: conferir cenário, alvo aceso e HUD.
2. Chutar reto no alvo: deve bater na barreira, com a mensagem certa.
3. Aplicar efeito e abrir a direção: ver a prévia curvar, a bola passar por fora e a câmera lenta entrar.
4. Acertar o ângulo: rede estufa, faixa de resultado com telemetria e estrelas.
5. `R`, `C` e `P`; conferir fantasmas das tentativas e taxa de quadros.

## Destino

Tarefa: o plano foi aprovado em 12/11/26 e virou a TASK-RF-022, com o requisito RF-6. O que mudou na execução está no desfecho da tarefa.

<!-- mentor:plano:fim -->

## Desfecho e Validação Real

### O que foi entregue

`cargo run -- --desafio` abre um campo de treino com a bola a 20 m do gol oficial, quatro bonecos a 9,15 m e o ângulo da trave de perto aceso. O batedor ajusta direção, altura, força e efeito, vê os primeiros 6 m do voo, chuta e recebe o desfecho com o erro em metros e a telemetria. As três últimas cobranças ficam na tela como rastro. O código está em `src/desafio/` (7 arquivos), mais a flag e a linha do `--help` em `src/main.rs` e a seção 4.2 do `README.md`. Nenhum arquivo de `src/physics/` mudou.

### O que mudou em relação ao plano aprovado

1. **Câmera lenta removida.** O mantenedor abriu o modo em 12/11/26 e pediu: "deixe sem camera lenta". O sistema, o recurso e o aviso no HUD saíram; a pausa (`P`) ficou.
2. **Fundo refeito.** O plano não detalhava o fundo e a primeira versão tinha arquibancada com textura de torcida e placas coloridas. O mantenedor disse "o fundo está feio". Virou campo de treino: céu em degradê numa cúpula, cerca viva escura em volta do gramado e árvores atrás dela. O fundo escuro e liso também destaca a rede, a bola e o alvo.
3. **A rede tem modelo próprio.** O plano previa painéis fixos e dizia que o modo não acrescentava parâmetro físico. Num painel fixo a bola voltava a 7 m/s de uma entrada a 24 m/s e rolava 18 m para fora do gol (ver armadilhas). A rede virou um corpo leve (0,35 kg) que a bola arrasta, segurado por mola (30 N/m) e amortecedor (35 N·s/m), com um bolso de quatro bordas que acompanha a bola até o toque, segura e depois se desfaz. Esses números e o material da rede são hipóteses sem medição, declaradas em `src/desafio/campo.rs` e no README.
4. **"Por fora" vale pelas duas pontas da barreira.** A sonda do planejamento só contava a ponta do lado da trave de perto.
5. **Rodada nova volta à mira inicial** depois do objetivo cumprido; mantendo o ajuste, a rodada seguinte daria 3 estrelas no primeiro chute.
6. **Câmera do batedor mais alta** (2,75 m): a 2,05 m a barreira cobria quase todo o ângulo.
7. **Testes além dos critérios** (descobertas): o modo roda uma rodada inteira sem janela e confere o voo do ECS contra a prévia, bit a bit; limites do ajuste; textos, barras e frases do HUD.
8. **Grade do teste sem efeito menor que a da sonda:** 156 cobranças no repositório contra 36.936 na sonda, para a suíte não dobrar de tempo (ficou entre 4 e 7 s nas medições, contra 3,6 s antes). A sonda é a prova de que não há solução sem efeito; o teste é a guarda de regressão.

### Armadilhas

- **O solver devolve cerca de 30% da velocidade em qualquer superfície.** Na volta da mola, `ContactSpring::force` soma ao COR um ganho por amassamento (`squash_impulse_boost`) que não depende do material: com `cor_retention` de 0,05 e 4,9 cm de amassamento, o COR efetivo foi 0,30. Não dá para modelar superfície que absorve só pelo `SurfaceMaterial`.
- **O atrito efetivo é a média com o da bola.** `mu_k = 0.5 * (bola + material)`: mesmo com material sem atrito, sobra cerca de 0,3.
- **Contato com corpo não tem resistência ao rolamento.** Atrito num ponto só leva a bola a rolar e para de agir; numa placa lisa a bola seguia rolando de lado a 60% da velocidade lateral de entrada. Só segunda superfície (o bolso) tira esse movimento.
- **O ruído da esteira usa o gerador da `BallCondition`,** que `execute_on_ball` não reinicia. Sem repor a semente a cada cobrança, a prévia e o voo divergem depois da primeira tentativa.
- **A fonte padrão do Bevy não tem acentos, grau nem ponto médio:** saíam como caixas. O modo reusa `biomecanica::ui::set_ui_font`, que carrega a Noto Sans de `assets/fonts/`.
- **A esfera UV do Bevy tem os polos no eixo Z,** não no Y: a textura do céu saiu deitada até a cúpula ser girada.
- **As faces laterais do `Cuboid` mapeiam a textura de pé:** a torcida de 512 × 32 virou listras horizontais. Foi a causa imediata do fundo feio.
- **Captura por contagem de quadros engana:** a janela roda bem acima de 60 quadros por segundo e a câmera ainda estava em trânsito. O roteiro passou a medir tempo real.
- **A janela de captura roubou o foco do teclado do mantenedor:** numa das execuções apareceram uma cobrança e 15 rpm de efeito que o roteiro não pediu. Parei de abrir janelas depois disso.

### Validação

- **Gates declarados**, por `mentor task gates TASK-RF-022`, na árvore final: `cargo check`, `cargo clippy -- -D warnings`, `cargo test` (149 passam, 3 ignorados) e `cargo build`, todos aprovados. O vermelho foi registrado antes da implementação, com os 8 testes de aceite falhando.
- **Critérios de aceite:** evidência por comando gravada nos critérios 0 a 7 e 9; o 8 são os gates.
- **Janela:** conferi por capturas de tela feitas por um roteiro temporário dentro do modo, que foi removido e não está no diff. Vi a mira, a prévia, o voo contornando a barreira, a bola na rede, a faixa de resultado com telemetria e estrelas, a câmera atrás do gol, uma bola na barreira e os fantasmas.
- **Não conferi:** a sensação do teclado e a dificuldade com mãos de verdade; a taxa de quadros (não medi); a rede cedendo, que nas capturas não dá para distinguir; o alvo piscando no acerto.
- **Validação manual do mantenedor:** parcial. Ele abriu o modo uma vez e pediu as duas mudanças acima; a versão final ainda não foi vista por ele.

### O que se reporta sempre (núcleo §6)

1. **Segurança:** nada encontrado. Nenhuma dependência nova.
2. **Dado pessoal:** nada encontrado. O modo não grava nem envia dado.
3. **Performance com impacto de usuário:** nada encontrado no modo. O laço de subpassos não aloca.
4. **Requisito ausente ou contradito pelo código:** dois, ambos em `src/physics/`, fora do escopo e não corrigidos. (a) O material de contato promete escalar a restituição, mas o ganho por amassamento põe um piso de cerca de 0,30 em impacto forte, qualquer que seja a superfície. (b) A bola rola no `SURFACE_NATURAL_TURF` desacelerando cerca de 0,3 m/s²; pela minha conta de cabeça o teste de rolagem da FIFA daria perto de 1 m/s² em grama natural. Não conferi a fonte: é indício, não medida.
5. **Gate que existe e não checa nada:** nada encontrado. A camada mecânica da revisão de task não está declarada (`contexto.revisao_de_task.lint_json`), então nenhuma regra conferiu as linhas novas.

### Achados encaminhados

- **TASK-RF-008** (arena de falta com barreira e gol oficial): o gol oficial com traves físicas, a rede que segura a bola, a barreira de bonecos, as linhas e o gramado já existem em `src/desafio/campo.rs` e `src/desafio/regras.rs`. A nota está na narrativa do épico, `docs-mentor/tarefas/abertas/TASK-RF-005.md`.

### O que não foi feito

- Som, recordes em disco, goleiro, outras posições de falta e estrutura para várias fases: fora do escopo aprovado.
- Consolidar as três definições de gol (`carrinho/arena.rs`, `biomecanica/flight.rs` e esta): exige refatorar dois modos.
- Mover `set_ui_font` para um módulo compartilhado: exigiria editar o modo biomecânica.
- Revisão geral do projeto: esta é a 30ª tarefa concluída e o `doctor` passa a marcar atraso.

```json mentor:memoria
{
  "resultado": "Modo --desafio em src/desafio: falta a 20 m, barreira de bonecos a 9,15 m e alvo no ângulo da trave de perto, com lançamento direto (direção, altura, força, efeito), prévia de 6 m, rastro das 3 últimas cobranças, desfecho e estrelas. Sem câmera lenta, a pedido do mantenedor. 149 testes passam e os 4 gates declarados estão aprovados; src/physics não mudou.",
  "aprendizados": [
    "ContactSpring::force soma um ganho por amassamento que põe o COR efetivo em cerca de 0,30 em impacto forte, qualquer que seja o SurfaceMaterial: superfície que absorve precisa ser um corpo que cede, não um material.",
    "No contato com corpos o atrito efetivo é a média com o da bola e não há resistência ao rolamento: para parar a bola é preciso uma segunda superfície.",
    "O ruído de esteira usa o gerador da BallCondition e execute_on_ball não o reinicia: para repetir um voo, recrie a condição com a mesma semente.",
    "A fonte padrão do Bevy 0.20 não tem acentos; biomecanica::ui::set_ui_font carrega a Noto Sans de assets/fonts.",
    "No Bevy 0.20 a esfera UV tem os polos em Z e as faces laterais do Cuboid mapeiam a textura de pé.",
    "Para conferir o visual sem o mantenedor, um sistema temporário com Screenshot::primary_window e save_to_disk funciona, mas a janela rouba o foco do teclado dele."
  ],
  "limites_conhecidos": [
    "Massa, rigidez e amortecimento da rede e o material dela são hipóteses sem medição.",
    "O teto da rede é fixo, porque os corpos do solver só andam no plano do piso.",
    "Sensação do teclado, dificuldade e taxa de quadros não foram medidas.",
    "É a terceira definição de gol no código; a TASK-RF-008 pode reaproveitar desafio::campo.",
    "Sem som, sem recordes em disco, sem goleiro e com uma única posição de falta."
  ]
}
```
