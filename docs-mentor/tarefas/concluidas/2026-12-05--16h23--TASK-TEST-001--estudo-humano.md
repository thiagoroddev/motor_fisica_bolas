# TASK-TEST-001 · SPIKE ambiental passa a testar o código de produção e a suíte ganha sorteio completo no modo Ambiente Real (RG-001-A02)

## Origem

Achado RG-001-A02 da revisão geral (`docs-mentor/arquitetura/revisoes-gerais/RG-001.md`): o `spike_ambiente.rs` tinha cópias próprias das fórmulas ambientais e da montagem do globo, diferentes da produção (partículas no atrito, limites de entrada, ordem de montagem). O reteste dos 110 sorteios, base da decisão de ligar `e(T)` e `μ(RH, poeira)` no modo padrão, validou essa cópia. Nenhum sorteio completo da suíte normal rodava no modo padrão "Ambiente Real".

**Decisão do mantenedor (05/12/2026):** a regra de produção fica (o maior entre poeira e PM10 no atrito). A explicação dada: nenhuma das duas é "a física correta", porque a relação partícula–atrito é hipótese limitada a ±5%; o PM10 é a medida mais ampla e faz a cidade importar também no Brasil, onde a poeira mineral é quase zero.

## Plano aprovado (Portão 1)

- `src/physics/globe.rs`: `Globe::novo_sorteio_com_parametros`, extraída de `novo_sorteio_com_ambiente` (mesma montagem, com os parâmetros físicos prontos).
- `src/physics/spike_ambiente.rs`: apagar as cópias; os modos do ensaio derivam de `calcular_parametros_ambientais` e montam pelo `novo_sorteio_com_parametros`; só os fatores do estresse exagerado ficam como fórmula de laboratório; teste novo, não ignorado, com sorteio completo no modo Ambiente Real.
- Rodar de novo os 110 sorteios pelo caminho de produção e registrar no relatório do SPIKE.

## Desfecho e Validação Real

### O que foi feito

- **Montagem única:** o modo do jogo e o laboratório montam o globo pela mesma `novo_sorteio_com_parametros`.
- **Fórmulas únicas:** o SPIKE importa `gravidade_wgs84`, `densidade_ar_umido`, `viscosidade_sutherland` e `calcular_parametros_ambientais` de `ambiente.rs`. O modo B do ensaio **é** o `AmbienteRealCompleto`; B1 e B2 isolam um fator sobre ele; o estresse usa o ambiente de produção com os fatores exagerados de laboratório (`fator_cor_estresse`, `fator_atrito_estresse`).
- **Perfil de cidade:** o campo virou `particulado_ug_m3`, entrando como poeira e como PM10 (a produção usa o maior).
- **Teste novo na suíte normal** (`sorteio_completo_no_ambiente_real_segura_o_pino`): sorteio completo no Cairo pelo caminho de produção, a cidade mais desfavorável ao pino (quique ×1,060 pelo calor, atrito ×0,989 pela poeira); exige 6 bolas distintas na bandeja, nenhum pulo de pino, nenhuma captura vazia e nenhuma bola fora.
- **Reteste com asserção:** `spike_reteste_pino_completo` só imprimia a tabela (o "110 de 110" era lido a olho); agora falha se qualquer sorteio tiver pulo de pino, captura vazia, bola fora, repetição ou não terminar.

### Reteste pelo caminho de produção (`--release`, 380 s)

| Modo | Sorteios | Resultado |
|---|---|---|
| B · Ambiente Real (São Paulo, Manaus, La Paz, Oslo, Cairo) | 50 | 50/50, 0 pulos, 0 vazias, 0 fora |
| B2 · só atrito (La Paz, Oslo, Cairo) | 30 | 30/30, 0 pulos, 0 vazias, 0 fora |
| Estresse exagerado (La Paz, Oslo, Cairo) | 30 | 30/30, 0 pulos, 0 vazias, 0 fora |

O binário foi compilado depois das mudanças desta tarefa e antes das mutações abaixo.

### Prova por mutação

- **Pino 16 mm mais baixo** (`y_pino_topo_m` 0,7318 → 0,7158): o teste novo falhou com `pulou_pino: 6`. Restaurado.
- **Quique ×1,6 no calor:** o teste **não** falhou. Para conferir que não era o fator sendo ignorado, um experimento temporário (removido) comparou globos com a mesma semente: mudar só o quique ou só o atrito muda a trajetória. Conclusão: o pino segura mesmo com quique muito maior; o teste vigia o comportamento, não o valor do fator.

### Armadilhas

- A troca em massa de `poeira_ug_m3` por `particulado_ug_m3` atingiu também o campo do `AmbienteLocal`; corrigido na compilação.
- A sessão caiu enquanto os gates rodavam; o reteste em segundo plano já tinha terminado e o log ficou completo (`saida=0`).
- A suíte ficou mais lenta: um sorteio completo a mais (~22 s em paralelo com os outros testes); a execução registrada levou 56 s, parte disso disputando CPU com o reteste.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-TEST-001-tipos-1796497564340.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-TEST-001-lint-1796497574637.log` |
| testes | APROVADO (vermelho dispensado com mutação) | `cargo test`, 240 passaram, `docs-mentor/.evidencias/logs/TASK-TEST-001-testes-1796497546347.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-TEST-001-build-1796498209546.log` |
| validação manual | não se aplica | só testes e uma função de montagem extraída, sem mudança de comportamento no jogo |

### Varredura §6

Item 5 (gate que não checa nada): o reteste sem asserção era um caso; corrigido nesta tarefa. Nada mais nas cinco classes.
