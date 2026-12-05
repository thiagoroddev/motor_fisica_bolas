# TASK-BG-006 · Clima que chega durante a espera inicial descarta o sorteio recém-iniciado (RG-001-A01)

## Origem

Achado bloqueante da revisão geral `docs-mentor/arquitetura/revisoes-gerais/RG-001.md`:

- `sincronizar_ambiente_local` (`src/sorteio/mod.rs`) troca todo globo em `Loading` por um globo novo, criado com o ciclo em modo manual (`Globe::novo_sorteio_com_ambiente(config, false, ...)`).
- Depois do `Espaço`, o ciclo continua em `Loading` por `espera_inicial_s = 1 s`.
- Se o clima da cidade chega nessa janela (abrir o app ou escolher uma cidade e apertar `Espaço` logo em seguida), o sorteio pedido some sem aviso.

## Plano aprovado (Portão 1)

- `src/physics/sorteio.rs`: `CicloSorteio::iniciado()` diz se o início já foi pedido.
- `src/sorteio/mod.rs`: ao renovar um globo em `Loading`, se o início já tinha sido pedido, chamar `iniciar()` no ciclo novo. O globo recebe clima e semente novos e parte sozinho.
- Teste: iniciar, fazer o clima chegar, rodar 1,5 s e conferir que o globo saiu de `Loading`; um globo não iniciado tem que continuar parado.

**Alternativa descartada:** não renovar globos já iniciados. Não cancelaria, mas o sorteio usaria o clima antigo, contrariando a TASK-RF-045.

**Proporcionalidade:** um método de leitura, duas linhas na renovação e um teste.

## Desfecho e Validação Real

### O que foi feito

- `CicloSorteio::iniciado()` expõe o pedido de início, que já existia como campo privado.
- `sincronizar_ambiente_local` lê esse pedido antes de recriar o globo e o repassa ao ciclo novo.
- O teste `clima_que_chega_depois_do_espaco_nao_cancela_o_sorteio` compara dois estados: o iniciado sai dos tubos em 1,5 s simulados, o não iniciado continua parado (comportamento anterior preservado).
- A localidade usada nos testes virou um helper (`localidade_de_teste`), compartilhado com o teste da câmera lenta.

### Efeito colateral aceito

O globo renovado recomeça a espera inicial de 1 s; quando o clima chega na janela, o sorteio atrasa até 1 s, mas não se perde.

### Evidência TDD

- Vermelho registrado com `--esperando-vermelho`: "o clima cancelou o sorteio pedido" (229 passaram, 1 falhou).
- Verde: 230 passaram, 7 ignorados.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-BG-006-tipos-1796485421372.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-BG-006-lint-1796485426248.log` |
| testes | APROVADO (vermelho registrado antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-BG-006-testes-1796485461959.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-BG-006-build-1796485502785.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026: escolheu cidade no painel e apertou Espaço o mais rápido possível, várias vezes; as bolas sempre desceram |

### Roteiro de validação manual

O defeito depende de tempo de rede, então a reprodução manual é difícil; o teste cobre o caminho.

1. `cargo run --release -- --sorteio`.
2. Aperte `L`, escolha uma cidade **ainda não usada na sessão** (sem cache de clima) e, assim que o painel fechar, aperte `Espaço`.
3. O sorteio tem que começar (as bolas descem dos tubos), mesmo que a pílula do topo troque de "..." para a temperatura logo depois.

### Discussão que gerou trabalho novo

Ao validar, o mantenedor perguntou por que não esperar o clima antes de soltar as bolas. Ficou combinado (fora desta tarefa): clima salvo por cidade no catálogo, pílula `Local` verde (ao vivo) ou cinza (salvo), espera pela consulta em andamento antes de soltar e trava de troca de local durante o sorteio, com botão explícito "Encerrar sorteio e trocar".

### Varredura §6

Nada encontrado nas cinco classes.
