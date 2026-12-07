# Decisão — contato entre bolas no passo de cena do solver próprio

## Contexto e restrições

O simulador de sorteio (épico TASK-RF-023) precisa de 60 bolas de sorteio se tocando o tempo todo no globo Stresa: no leito de cerca de 8 cm, nas barras e na captura. As restrições são estas:

- **Tempo real:** a P2 do épico pede o sorteio assistido em tempo real, com câmera lenta opcional.
- **Física calibrada:** cada bola mantém a física calibrada dela (TASK-RF-025).
- **Determinismo:** a D5 do épico exige o mesmo resultado para a mesma semente.

O solver próprio integra uma bola por vez. A DIR-ADR-003-01 já pôs o contato da bola com corpos rígidos no mesmo contato contínuo, em micro-passos. A Pesquisa 12 (G1 a G7) recomendou a lei do par:

- normal: Hertz com amortecimento casado à restituição;
- tangencial: mola de Mindlin com limite de Coulomb;
- giro: resistência ao rolamento.

Ela também apontou os testes de Chung & Ooi (2011) como referência.

## Alternativas

1. **Passo de cena com ilhas de contato no solver próprio.** Os pares entram por penalidade viscoelástica, nos mesmos micro-passos dos planos.
   - A favor: reaproveita a mola, a calibração e o determinismo.
   - Risco: o custo de CPU.
2. **Impulso instantâneo entre bolas** (eventos ou impulsos sequenciais).
   - A favor: é barato.
   - Contra: fixa o tempo de contato e falha em pilhas e contatos permanentes, que são o leito do globo.
3. **Engine externa para as bolas** (Rapier, Avian ou MuJoCo).
   - A favor: a detecção vem pronta.
   - Contra: põe duas autoridades sobre a bola, perde a lei calibrada e contraria a DIR-ADR-003-01.

## Decisão

Opção 1, com estes elementos:

- **Fase larga:** testa todos os pares, em ordem fixa de índice. Um par entra na ilha se está em contato ou se as bolas podem se alcançar no subpasso. A velocidade de alcance sobe até a maior da ilha, para a bola que recebe o impulso de outra no meio do subpasso.
- **Bola isolada:** segue o `step_single_ball` de sempre. O teste da cena compara bit a bit.
- **Ilha:** é integrada em micro-passos Velocity-Verlet com os planos de cada bola e os pares. A força de cada par é igual e oposta nas duas bolas. O torque do par entra no giro em duas metades, o que conserva o momento angular até a terceira ordem.
- **Lei do par** (`crates/nucleo_bolas/src/ball_contact.rs`):
  - normal de duas fases, como a do plano, com as duas bolas compostas como dois corpos de Hertz;
  - restituição pela regra de cada bola, ponderada pela deformação;
  - mola tangencial incremental com a rigidez do pico do contato e limite de Coulomb;
  - freio de rolamento e de pivô, que não inverte o giro.
- **Planos dentro da ilha:** usam a mesma mola tangencial, porque o atrito por velocidade da bola sozinha não segura uma pilha. A bola sozinha não muda.
- **Repouso por grupo:** a ilha parada por 0,5 s dorme inteira e acorda quando outra bola chega.

As fórmulas estão no Bloco III do catálogo (`docs/DOC IMPLEMENTADO - SINTEZE/4 - Sinteze motor e formulas/`).

## Consequências

- **Modos existentes:** a bola sozinha e todos os modos seguem iguais (suíte inteira verde).
- **CPU:** medida pelo `--benchmark-contato` em release, no pior caso: 60 bolas de sorteio em 2 a 3 camadas numa caixa de 0,25 × 0,60 × 0,25 m, chutes de 1 a 3,6 m/s e sem repouso por grupo.
  - Gasto: de 0,306 a 0,346 s de CPU por segundo simulado em quatro rodadas, contra o orçamento de 0,5. A física é a mesma em todas (40,2 pares em contato por passo); só o tempo varia com a carga da máquina. O relatório guarda a última rodada.
  - Carga: em média 40 pares em contato por passo (máximo 71) e 56 bolas em ilhas.
  - O micro-passo adaptativo previsto no plano não foi necessário.
  - Relatório completo: `telemetry/benchmark_contato.json`.
  - *Nota de 16/11/2026 (TASK-RF-029):* esse benchmark usou passo de cena de 1/240 s, com micro-passo de ~65 µs. No passo real dos modos (240 Hz × 4 subpassos), micro-passos fixos de ~20 µs custariam cerca de 3,3 vezes mais. Desde a DIR-ADR-006-01, o micro-passo das ilhas sai do tempo de contato do perfil (50 por contato). O globo, medido no passo real, gasta 0,309 a 0,313 em duas rodadas (`telemetry/benchmark_globo.json`).
- **Hipóteses a calibrar na F5:**
  - a restituição de perfis diferentes;
  - a média de μ e de c_rr do par;
  - KT/KN = 2/3 e ζ = 0,5 na mola tangencial.
- **Bola dentro da ilha:** o contato com o plano ganha atrito com histórico e freio de rolamento. Uma bola rolando encostada em outra freia como no piso, e não como no ar.
- **Limite:** até 100 bolas, por causa da fase larga de todos os pares. Para mais que isso, a cena precisa da grade espacial que o solver já tem.

## Diretrizes operacionais

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-005-01",
    "adr": "2026-11-15--contato-entre-bolas-no-passo-de-cena",
    "titulo": "Contato entre bolas no passo de cena do solver próprio",
    "estado": "aceita",
    "regra": "Contato entre bolas usa o passo de cena do solver próprio: pares por penalidade viscoelástica integrados nos mesmos micro-passos dos planos, com força igual e oposta nas duas bolas; a bola isolada segue o step_single_ball sem mudança; nenhuma engine nem impulso extra aplica força entre bolas. Estende a DIR-ADR-003-01 (contato bola–corpo) às bolas.",
    "alcance": "src/physics (scene.rs, ball_contact.rs e o contato com planos do solver)",
    "excecoes": [],
    "substitui": []
  }
]
```
