# TASK-REF-001 · Sensores do ciclo (bola no suporte e comporta ocupada) calculados a partir do trilho da calha, sem alturas fixas (RG-001-A03)

## Origem

Recomendação RG-001-A03 da revisão geral: em `Globe::entradas` (`src/physics/globe.rs`), os sensores "bola no suporte" e "comporta ocupada" usavam alturas absolutas fixas (`p.y <= 0.768` e `p.y < 0.775`), escritas na TASK-RF-031 (01/12). A calha mudou no JSON em 03/12 (TASK-BG-004) sem revisão dos sensores. Funcionava, mas uma próxima mudança de altura da calha no `globo_stresa.json` não seria acompanhada.

## Plano aprovado (Portão 1)

- Altura do fundo do trilho por `z`, como a reta contínua de `z_tras_m` a `z_frente_m` (o trilho em V da TASK-BG-004).
- Cada limite passa a ser o trilho no ponto do pino mais uma folga nomeada.
- Teste de caracterização (mesmas alturas na geometria atual) e teste de acompanhamento (trilho +10 mm move os sensores +10 mm).

**Proporcionalidade:** uma função e duas constantes no mesmo arquivo.

## Desfecho e Validação Real

### O que foi feito

- `GlobeConfig::y_do_trilho(z)`, `limite_y_bola_no_suporte()` e `limite_y_comporta_ocupada()`.
- `SENSOR_SUPORTE_ACIMA_DO_TRILHO_M = 0,0598` e `SENSOR_COMPORTA_ACIMA_DO_TRILHO_M = 0,0668`: as folgas que, sobre o trilho no pino (0,708208 m hoje), reproduzem 0,768 e 0,775 m com diferença de 0,008 mm.
- O comentário registra a referência física: o centro de uma bola apoiada fica cerca de 26 mm acima do fundo do trilho (r / cos 17°, pelo ângulo do V).

### Como as alturas antigas foram entendidas

Na época dos literais, o topo do pino era 0,762 m; os números não vinham do pino, e sim do trilho junto a ele. Medidos a partir do trilho, viram folgas acima do centro da bola apoiada: 59,8 mm (suporte) e 66,8 mm (comporta).

### Evidência TDD

- Vermelho registrado com `--esperando-vermelho`, com as alturas fixas: "sensor do suporte não acompanhou".
- Verde: 243 passaram, 7 ignorados; os sorteios completos (inclusive Ambiente Real no Cairo) seguem verdes.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-REF-001-tipos-1796501407608.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-REF-001-lint-1796501409987.log` |
| testes | APROVADO (vermelho registrado antes) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-REF-001-testes-1796501440496.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-REF-001-build-1796501476227.log` |
| validação manual | não se aplica | refatoração interna sem mudança de comportamento na geometria atual, coberta pela suíte |

### Varredura §6

Nada encontrado nas cinco classes.
