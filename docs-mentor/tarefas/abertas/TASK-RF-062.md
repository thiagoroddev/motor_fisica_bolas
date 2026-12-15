# TASK-RF-062 · Câmeras por globo no --sorteio: F1 a F7 vão para o globo k, 0 para a visão geral, X/Shift+X trocam a câmera só do grupo em uso; contrato v4 com o roteiro por nome de câmera

## Plano aprovado no Portão 1 (14/12/2026, no chat da TASK-SPIKE-022)

**Pedido.** Um sistema de câmeras para mais de um globo:
- F1 vai para as câmeras do globo 1, e a tecla de troca passa só entre as dele;
- F2 faz o mesmo com o globo 2, e assim por diante;
- uma tecla vai para a visão geral, que enquadra todos, e ali a troca passa só entre as câmeras gerais (incluindo a que se move).

**Teclas aprovadas.**

| Tecla | Faz |
| :--- | :--- |
| `F1` a `F7` | vai para o globo 1 a 7, começando pela frontal; F de globo que não existe não faz nada |
| `0` | visão geral, começando pela 3/4 com todos |
| `X` / `Shift+X` | próxima e anterior câmera, só do grupo em uso |

- **Câmeras do globo:** frontal, catraca e 3/4, as de um globo só levadas para a pose de cada globo.
- **Câmeras gerais:**
  - 3/4 com todos (`enquadramento_3_4_para_globos`, da TASK-SPIKE-022);
  - frente da linha (o antigo F4; no anel e no arco, o caminho do arranjo);
  - câmera móvel, que passa em frente aos globos indo e voltando em 20 s.

**Por que essas teclas.**
- F8, F9 e F10 já estão ocupadas: colisores, desempenho e ocultar a interface.
- `0` e `X` estavam livres.
- Com 1 globo, `X` percorre as câmeras dele.

**Contrato v4.**
- A ação `camera` do `painel.json` passa a ter F1 a F7, 0 e X.
- O roteiro do benchmark cita as câmeras pelo nome (`medida.cameras`): geral_3_4, globo1_catraca, globo1_frontal, geral_frente e geral_movel.
- A Godot segue o v4 na TASK-SPIKE-017/021.

**Escopo.** É uma tarefa própria, não a TASK-SPIKE-022, porque é funcionalidade do `--sorteio`.

**Arquivos.** Os do `plano.muda`: `src/sorteio/mod.rs`, `src/sorteio/benchmark.rs`, `src/sorteio/atalhos.rs`, `src/sorteio/graficos_ui.rs`, `benchmark/contrato/painel.json`, `benchmark/registro.test.mjs` e as fichas Benchmark de engines e Globo de sorteio.

## Decisoes tomadas
- **Q/E:** ao pôr ou tirar globos, a câmera reenquadra na visão geral 3/4, que mostra todos. Antes ia para a vista de frente.
- **Shift+X:** fica fora da lista de teclas do contrato. O formato do contrato só aceita uma tecla por item, então o Shift+X aparece só no texto da ação.

## O que nao foi feito, e por que
- **Godot:** a troca para o contrato v4 fica para a TASK-SPIKE-017/021.
- **Conferência na tela:** as câmeras no anel e no arco (`--arranjo`) não foram vistas na tela.

## Testes de descoberta
- O teste do `gravar` supunha uma rodada de 1 globo. A primeira rodada gravada passou a ser de 7, e o nome esperado ganhou o sufixo `-gN`.

## Aprendizados
- O roteiro do benchmark cita as câmeras pelo nome; mudar uma tecla não muda mais o contrato da medida.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. `cargo run --release -- --benchmark-engines --globos 7`.
2. F3 e depois X algumas vezes: a câmera fica no globo 3, passando por frontal, catraca e 3/4.
3. 0 e depois X duas vezes: a câmera móvel passa em frente aos globos, indo e voltando. Mexer com o mouse ou as setas a interrompe.
4. E e Q: a câmera reenquadra todos os globos.

## Desfecho e Validacao Real
**Estado em 15/12/2026: código na main (11ca9ad), tarefa aberta.**
- **Verificado:**
  - clippy limpo;
  - testes do sorteio 85 de 85, inclusive `x_troca_so_dentro_do_grupo`, o roteiro contra `medida.cameras` e o enquadramento de 2 a 7 globos;
  - `node --test benchmark/` 9 de 9.
- **Medida:** o mantenedor já mediu uma rodada (Alta, 7 globos) com o roteiro v4.
- **Pendente:**
  - os gates da tarefa (`node mentor.mjs task gates TASK-RF-062`);
  - a conferência das câmeras na tela pelo roteiro acima, com atenção ao anel e ao arco;
  - o fechamento.
