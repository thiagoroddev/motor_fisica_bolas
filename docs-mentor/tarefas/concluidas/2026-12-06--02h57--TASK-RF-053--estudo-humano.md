# TASK-RF-053 · Catraca segura a bola 2 s antes de soltar e rotação lenta dos rotores em 27 rpm (normal 57)

## Origem

Pedido do mantenedor: "faça a catraca demorar 2 segundos para soltar a bola. e o rpm da velocidade lenta do motor está em 10, coloque em 27, pq o normal é 57, pra 10 é muita diferença".

## Plano aprovado (Portão 1)

- `assets/sorteio/globo_stresa.json`:
  - `ciclo.espera_da_catraca_s` de 0,5 para 2,0;
  - `roda_de_pas.rpm_lento` e `agitador.rpm_lento` de 10,125 para 27;
  - texto de origem do ciclo atualizado.
- Testes que fixam esses valores:
  - `sorteio_rampa_suave_e_velocidade_lenta_calibrada` passa a cobrar 27 rpm e 2 s.
- Os sorteios completos da suite verificam que o ciclo continua fechando.

**Proporcionalidade:** pediram dois tempos do ciclo; muda-se dois valores no JSON (a fonte única) e o teste que os fixa.

## Decisoes tomadas

- **Só o JSON muda no código de produção.** A rotação lenta e a espera da catraca já eram parâmetros do `globo_stresa.json`.
- **O harness de teste de `sorteio.rs` fica como está.** Ele tem rpm próprio (8 a 57) e espera de 3 s, e testa a lógica do ciclo, não a calibração do produto.

## O que nao foi feito, e por que

- `angulo_fase_lenta_graus` (120°) não mudou. Com 27 rpm a fase lenta dura menos no relógio (cerca de 0,7 s para 120°), e a suite mostrou que a captura continua acontecendo.

## Testes de descoberta

Nenhum teste novo. O teste de calibração passou a cobrar os valores novos e registrou o vermelho antes da mudança no JSON.

## Aprendizados

- A rotação lenta é interpolada por `mistura` entre `rpm_lento` e `rpm` (`Globe::comandar`). Mudar `rpm_lento` mexe também na rampa de frenagem, que o teste continua cobrando como suave nas pontas.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio`.
2. Na fase lenta, o HUD deve mostrar cerca de 27 rpm.
3. A bola capturada fica 2 s parada na catraca aberta antes de descer para a calha.

## Desfecho e Validacao Real

- Gates aprovados: tipos, lint, testes (246 passaram, 7 ignorados), build. Entre eles estão:
  - `sorteio_completo_da_mega_sena_sem_repeticao`: 6 bolas, sem captura dupla, intervalo médio entre capturas de 6 a 11 s;
  - `sorteio_completo_no_ambiente_real_segura_o_pino`.
- Reteste pesado de 110 sorteios em release (`spike_reteste_pino_completo`, 380 s): **passou**. O teste afirma os próprios resultados, e o bloco final visível (estresse exagerado: La Paz, Oslo e Cairo) deu 10/10 sorteios fechados por cidade, sem bola fora, captura dupla, captura vazia ou pulo do pino.
