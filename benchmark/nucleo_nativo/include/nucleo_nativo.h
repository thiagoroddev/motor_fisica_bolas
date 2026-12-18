/* Laboratório do E11 (TASK-SPIKE-011): ABI C do núcleo do sorteio, para Unity (P/Invoke) e Unreal (C++).
 *
 * Uma sessão por slot (0..9, um globo cada); as funções sem _slot usam o slot 0. Quem chama é uma só thread
 * (a de desenho). Por slot, uma thread da biblioteca calcula o sorteio inteiro, um quadro a cada 1/60 s
 * simulado, e nn_quadro_em devolve a interpolação no instante pedido. O quadro é o "quadro de estado v1"
 * do E2 (ver src/lib.rs):
 *   [0] tempo (s)   [1] estado (0 Loading ... 8 Finished)   [2..6] roda, agitador, catraca (rad),
 *   gaveta (0 a 1), pino (m)   [7] quantas sorteadas   [8..13] números   [14..] por bola px,py,pz,qx,qy,qz,qw
 * Unidades SI, eixos do núcleo. A conversão para os eixos de cada engine é da engine. */
#ifndef NUCLEO_NATIVO_H
#define NUCLEO_NATIVO_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Métricas, na ordem que nn_metricas escreve. */
enum {
  NN_M_CALCULADO_S = 0, /* tempo simulado já calculado (s) */
  NN_M_CUSTO_S = 1,     /* custo da thread para calcular esse tempo (s) */
  NN_M_R = 2,           /* custo / calculado: < 1 anda mais rápido que o tempo real */
  NN_M_QUADROS = 3,
  NN_M_ESPERAS = 4,     /* pedidos além do já calculado */
  NN_M_FIM = 5,         /* 1 quando o sorteio foi calculado inteiro */
  NN_M_BOLAS = 6,
  NN_M_QUADRO_LEN = 7,
  NN_M_QUANTAS = 8
};

/* Começa a sessão; rpm <= 0 usa o padrão do globo. Devolve a quantidade de bolas, ou 0 se a thread da física
 * não pôde ser criada (o slot fica sem sessão). */
uint32_t nn_iniciar(uint64_t semente, double rpm);
/* Recomeça com a mesma semente e o mesmo rpm (tecla R). 0 sem sessão. */
uint32_t nn_reiniciar(void);
void nn_encerrar(void);

uint32_t nn_quadro_len(void);
/* Quadro interpolado em t_s. O ponteiro é da biblioteca e vale até a próxima chamada; NULL sem sessão. */
const double *nn_quadro_em(double t_s);
/* 0 sem sessão, 1 calculando, 2 calculado inteiro. */
uint32_t nn_estado(void);
/* Escreve até n métricas (NN_M_*) em destino; devolve quantas. */
uint32_t nn_metricas(double *destino, uint32_t n);
/* Digest do fim do sorteio da sessão, ou 0 enquanto calcula. */
uint64_t nn_digest_final(void);

/* API multi-globo (slots 0..9 em paralelo, usada por Unity P/Invoke e Unreal C++). */
/* Como nn_iniciar, no slot; 0 também com slot inválido. */
uint32_t nn_iniciar_slot(uint32_t slot, uint64_t semente, double rpm);
uint32_t nn_reiniciar_slot(uint32_t slot);
void nn_encerrar_slot(uint32_t slot);
void nn_encerrar_todos(void);
uint32_t nn_quadro_len_slot(uint32_t slot);
const double *nn_quadro_em_slot(uint32_t slot, double t_s);
uint32_t nn_estado_slot(uint32_t slot);
uint32_t nn_metricas_slot(uint32_t slot, double *destino, uint32_t n);
uint64_t nn_digest_final_slot(uint32_t slot);

/* Casos de referência do núcleo. Fora de 0..nn_referencia_quantos()-1, as três seguintes devolvem 0 (nenhum
 * caso tem semente 0, e um digest 0 não ocorre na prática). */
uint32_t nn_referencia_quantos(void);
uint64_t nn_referencia_semente(uint32_t i);
uint64_t nn_referencia_esperado(uint32_t i);
/* Roda o caso i inteiro na thread de quem chama (dezenas de segundos) e devolve o digest. */
uint64_t nn_digest_referencia(uint32_t i);

#ifdef __cplusplus
}
#endif

#endif
