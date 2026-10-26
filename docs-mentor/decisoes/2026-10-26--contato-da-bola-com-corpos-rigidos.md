# Decisão — contato da bola com corpos rígidos no solver próprio

## Contexto e restrições

O modo carrinho (TASK-RF-003) precisa que a bola bata num carrinho de massa finita e nas traves, e que o carrinho sinta a reação. A bola tem solver próprio com contato contínuo viscoelástico; o tempo de contato e o giro de saída precisam sair da física (épico TASK-RF-001), e a pesquisa 5.1 proíbe duas autoridades aplicando impulso na mesma colisão.

## Alternativas

1. Estender o contato contínuo a corpos analíticos, com reação integrada no corpo: reaproveita a mola e a calibração; exige forma e detecção próprias.
2. Impulso instantâneo com massa efetiva: simples, mas fixa o tempo de contato.
3. Avian ou Rapier para carrinho e traves: detecção pronta, mas duas autoridades sobre a bola e dependência nova.

## Decisão

Opção 1. Uma primitiva, a caixa arredondada (caixa orientada varrida por esfera), cobre placa, chassi e traves. Quando um corpo está ao alcance no subpasso, o subpasso roda em micro-passos de ~20 µs com os planos e os corpos no mesmo laço multi-contato; fora disso, o passo da bola é o de sempre.

## Consequências

O simulador principal não muda. A fatia 3 e o épico do chute usam os mesmos corpos. Coeficientes bola–objeto seguem como hipóteses até haver medição. Corpos são planos (x, z, guinada): reação vertical vai para o piso.

## Diretrizes operacionais

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-003-01",
    "adr": "2026-10-26--contato-da-bola-com-corpos-rigidos",
    "titulo": "Contato bola–corpo no solver próprio",
    "estado": "aceita",
    "regra": "Contato da bola com corpos rígidos usa o contato contínuo do solver próprio, com a reação oposta integrada no corpo nos mesmos micro-passos; nenhuma engine nem impulso extra aplica força à bola na mesma colisão.",
    "alcance": "src/physics (solver da bola e corpos de contato)",
    "excecoes": ["O golpe articulado instantâneo do simulador principal (apply_articulated_strike) continua até ser substituído."],
    "substitui": []
  }
]
```
