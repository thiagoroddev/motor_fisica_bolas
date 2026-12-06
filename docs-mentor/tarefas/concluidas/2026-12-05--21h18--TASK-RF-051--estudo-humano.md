# TASK-RF-051 · Pistao com mola que move a catraca: atuador articulado abaixo da placa esquerda, animado pelo angulo da catraca, com cabo

## Origem

Pedido do mantenedor, com fotos da máquina real: modelar "um tipo de pistão com mola que fica abaixo da catraca, é ele quem movimenta a catraca", com "um fio que o conecte igual fez com o motor". Ajustes no Portão 1: o pistão fica preso na catraca e é ele que a faz girar (esboço de posição); pode ficar centralizado ou abaixo da placa lateral esquerda, "já que o centro dela embaixo está oco"; "pode inventar detalhes"; "a conexão do pistão com a catraca deve ser algo que suporte o giro ... pequeno eixo, parafuso que permita o giro".

## Plano aprovado (Portão 1)

Medidas tiradas do modelo (Z-up do Blender):

- Eixo da catraca ao longo de X em (y=-0,0482, z=0,8698).
- Centro de baixo da catraca oco (nada entre x=-0,01 e +0,01).
- Placa esquerda de x=-0,039 a -0,027.
- Pernas do suporte principal em |x| >= 0,066, com vão livre atrás.

Decisões do plano:

- **Posição:** pistão no plano x=-0,033, sob a placa esquerda.
- **Orelha:** com olhal na placa, embaixo e atrás do eixo, filha de `catraca_rotativa`.
- **Diagonal:** o pistão desce para trás até um suporte em garfo na mesa. Puxa para abrir (-48,6°) e a mola de retorno fecha.
- **Juntas giratórias:** garfo de duas abas com parafuso-pino ao longo de X nas duas pontas.
- **Animação:**
  - `src/sorteio/mod.rs` ganha uma função pura `pose_do_pistao` e três tipos de peça móvel (corpo, haste, mola);
  - a geometria vem das origens dos nós do GLB, e o comprimento de repouso da mola vem dos extras do glTF;
  - vale para cada globo.
- **Cabo:** do conector do cilindro até a base do motor.
- **Limite:** 5 mil triângulos, checado na auditoria.
- **Conferência:** teste de pose (haste no pino com a catraca fechada, a meio caminho e aberta; mola comprimindo); renders de aberta e fechada; gates; validação no app.

**Proporcionalidade:** pediram o pistão com mola que move a catraca e um cabo; proponho uma função no gerador (como o motor da TASK-RF-050) e um cálculo de pose no sistema de peças móveis que já existe.

## Decisoes tomadas

- **Placa esquerda, não o centro:** o centro de baixo é oco; a placa tem material para a orelha.
- **Nós com o eixo do pistão em +Z local, sem aplicar a rotação no Blender:** no glTF o eixo vira +Y local. O Rust só compõe `giro * rotação de repouso`, preservando a torção original, e a mola escala em Y local.
- **Nada de cota duplicada no Rust:**
  - pivô = origem de `catraca_rotativa`;
  - pino fechado = origem de `pistao_catraca_haste`;
  - âncora = origem de `pistao_catraca_corpo`;
  - assento da mola = origem de `pistao_catraca_mola`;
  - comprimento de repouso da mola = extras do glTF (`export_extras=True`).
- **Escala da mola = 1 + (L - L0) / repouso:** os dois assentos andam com o corpo e com a haste, então a mola muda o mesmo que o pistão.
- **Cabo em dois trechos:** um curto, filho do corpo, vai do conector até o eixo do pino da mesa (onde o corpo não se desloca ao inclinar); outro, parado, segue deitado na mesa até a base do motor.

## O que nao foi feito, e por que

- Segundo pistão espelhado no lado +X (as fotos mostram molas dos dois lados): o pedido foi "a peça", no singular.
- Colisor: o atuador é só visual.

## Testes de descoberta

- `pistao_acompanha_o_pino_da_catraca`: a haste termina no pino, o corpo aponta para ele e a mola fica sobre o corpo, a 0°, -24,3° e -48,6°. O teste lê os nós do próprio GLB.
- `mola_do_pistao_comprime_ao_abrir`: a mola sai do repouso, comprime sem voltar e para entre 50% e 90% do comprimento.

## Aprendizados

- Com `export_extras=True`, o exportador também grava propriedades de addons do mantenedor (`sdh_cage_deform`, `yp_decal` na catraca). Não atrapalha.
- O curso não é linear no ângulo: L = 0,1664 m fechada, 0,1472 m a meio caminho, 0,1399 m aberta (mola em 100%, 71% e 60%).
- Olhando pela esquerda com a catraca fechada, o braço do suporte esconde o garfo de cima; a junta aparece quando a catraca abre ou com a câmera mais baixa.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio`.
2. Aproximar do lado esquerdo, abaixo da catraca, e esperar uma captura: o pistão recolhe quando a catraca abre e a mola a devolve ao fechar.
3. Com vários globos, conferir que cada pistão acompanha a própria catraca.

## Desfecho e Validacao Real

- Peças: 3.724 triângulos (limite 5.000). Auditoria do script OK: 76 objetos e 121.820 faces; a orelha tem como pai `catraca_rotativa`. GLB de 9,37 para 9,51 MB.
- Renders de aberta e fechada sem interpenetração entre a placa e a haste.
- TDD: vermelho registrado com a função ainda vazia; verde depois de implementar.
- Gates: tipos, lint, testes (suíte inteira) e build aprovados.
- Validação manual: o mantenedor conferiu no app e validou.
- Os backups `.blend`/`.glb` locais em `assets/sorteio/` não foram alterados nem commitados.
