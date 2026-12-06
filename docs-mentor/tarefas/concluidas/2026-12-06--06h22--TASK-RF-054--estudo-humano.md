# TASK-RF-054 · Sem a coluna do motor, palco fixo para 7 mesas, câmera pendurada no aro mirando a catraca, TV com o número certo e luzes de show só com os feixes

## Origem

Pedidos do mantenedor, em rodadas validadas no jogo:

1. "remova o suporte central que atravessa o motor" e "o chão do studio precisa comportar 7 mesas ... melhor deixar de um tamanho fixo".
2. Câmera da mesa:
   - mais perto do corredor;
   - desligável sem desligar as TVs (que passam a mostrar a bola em 2D).
3. "o feixe de luz volumétrica não está saindo da lâmpada".
4. Câmera: mais alta e com lente ampla. Depois: presa no aro frontal, fixa na catraca. Depois: pendurada embaixo do aro como no desenho, menor.
5. TV sem câmera: número 1 s depois de a bola cair na catraca.
6. Câmera: da catraca de 1 s antes de abrir até 1 s depois de fechar; lente normal; mirar um pouco mais para cima.
7. **GRAVE:** a TV mostrava números que não foram sorteados.
8. Luzes no chão com os feixes desligados: manchas laterais, central, na mesa e, por fim, uma bola branca.

## Plano aprovado (Portão 1)

Plano registrado e atualizado a cada rodada no `plano` do JSON da tarefa (`muda`, `criterios_aceite`):

- **Gerador do globo** (`ferramentas/blender/preparar_globo_th.py`):
  - `remover_coluna_central`;
  - cabo do sensor pelo braço;
  - câmera pendurada no aro.
- **Gerador do estúdio** (`ferramentas/blender/gerar_estudio_tv.py`):
  - palco em estádio para 7 mesas;
  - holofotes de show apontados para o feixe.
- **Rust:**
  - sem alongamento do pódio;
  - TVs e câmera separadas;
  - pivô e mira da câmera fixos;
  - janela da câmera na catraca;
  - número da bola correto;
  - luzes de show amarradas aos feixes;
  - alcance do contraluz.

**Proporcionalidade:** cada pedido virou uma função nos geradores que já existem ou um ajuste local no Rust, com teste onde há regra.

## Decisoes tomadas

- **Palco em formato de estádio** (retângulo com pontas redondas) de tamanho fixo, em vez de tirar os degraus: preserva a altura dos globos e a câmera.
- **Câmera fixa no aro:**
  - abraçadeira no ponto mais baixo do aro, haste, motor de giro e garfo de cabeça para baixo, a 70% do tamanho;
  - a cabeça é desenhada já apontada para `ALVO_CATRACA_PIP`, e o rastreio da bola no Rust saiu.
- **Janela da câmera:** começa em "Preparando captura". A mistura desce de 1 a 0,30 em 0,98 s antes de a gaveta abrir. A janela termina 1 s depois de a catraca fechar.
- **Luzes, uma por vez:**
  - holofotes de show e banhos coloridos apagam com os feixes;
  - o preenchimento sob o globo vai com feixes e neon, mais fraco;
  - a luz esférica de teto saiu;
  - o contraluz ficou com alcance de 3,9 m.

## O que nao foi feito, e por que

- **Sétimo globo:** o palco já comporta 7 mesas, mas `MAX_GLOBOS` continua 6. É o E3 do roteiro.
- **Tema claro:** perdeu a luz esférica de teto. Se ficar escuro, compensar com as luzes de área.

## Testes de descoberta

- `palco_do_estudio_comporta_7_mesas` (lê o `estudio_tv.glb`).
- `feixe_volumetrico_sai_da_lente_do_holofote` (lê o `estudio_tv.glb`).
- `tv_mostra_bolas_em_2d_com_a_camera_desligada`.
- `pivo_da_camera_coincide_com_o_no_do_glb` e `cabeca_da_camera_aponta_para_a_catraca`.
- `sorteada_aparece_depois_do_tempo_na_catraca` (`src/physics/sorteio.rs`).
- `camera_ve_a_catraca_de_antes_de_abrir_ate_depois_de_fechar`. Ele pegou um defeito: depois de reiniciar o sorteio, a câmera ficava ligada mais 1 s.
- `tv_usa_o_numero_da_bola_e_nao_o_indice`: reproduz o defeito grave (vermelho registrado antes da correção).

## Aprendizados

- **O defeito grave foi introduzido nesta tarefa e corrigido antes do commit:** o ciclo guarda índices de bola (0 a 59) e a TV precisa do número (`Globe::numero`, índice + 1). As funções novas mandavam o índice.
- **Achar luz por dedução falhou duas vezes.** A captura do próprio jogo (`--captura` com câmera alta), desligando luz por luz, provou na primeira tentativa que a bola branca era o contraluz.
- **Rodar o binário direto não carrega os GLBs** (só as bolas procedurais aparecem); é preciso `cargo run`, que acerta a pasta de assets.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio` com 1 e com 6 globos: o palco fica igual e o motor está sem a coluna.
2. Câmera da mesa:
   - ligada: a TV mostra a catraca de 1 s antes de abrir até 1 s depois de fechar, e depois o número;
   - desligada: o número aparece 1 s depois de a bola cair na catraca.
3. Feixes desligados: nenhuma luz colorida ou bola branca no chão.

## Desfecho e Validacao Real

- O mantenedor validou no jogo, rodada a rodada:
  - "O tempo da câmera está ok";
  - "O bug foi corrigido";
  - posição e mira da câmera;
  - por fim, o chão limpo.
- Gates (tipos, lint, testes e build) aprovados na última rodada.
- GLBs regenerados (`globo_stresa_th.glb`, `estudio_tv.glb`). Antes de mexer, o estúdio regenerado sem mudanças saiu idêntico ao versionado.
- `.blend` da cena final: `globo_stresa_th-final-2026-12-06-9` a `-14` (fora do git).
- O código temporário de diagnóstico das luzes foi removido antes de fechar.
