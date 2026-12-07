# Decisão — implementos do carrinho com atuadores cinemáticos

## Contexto e restrições

A fatia 3 do épico TASK-RF-001 (TASK-RF-004) põe à frente do carrinho objetos com juntas controladas: pistão de soco, lâmina e braço de escavadeira. A pergunta da bancada é como o ângulo, a velocidade e o tempo de contato mudam a direção da bola. O contato segue a ADR do contato com corpos; falta decidir como as juntas se movem e o que acontece com elas no impacto.

## Alternativas

1. Atuador cinemático (servo ideal): a junta segue o comando com limite de curso e velocidade máxima e não cede; a reação vai para o carrinho e o trabalho do atuador é registrado. Ângulo e velocidade ficam sob controle direto.
2. Juntas dinâmicas com motor de força limitada: a peça cede ao impacto, como um membro, mas exige dinâmica de cadeia articulada no laço de micro-passos.
3. Engine (Avian/Rapier) para a cadeia: duas autoridades sobre a bola.

## Decisão

Opção 1. As peças são formas do corpo do carrinho com movimento próprio; o trabalho do atuador é a força na bola vezes a velocidade da peça em relação ao carrinho.

## Consequências

A massa efetiva no impacto é a do carrinho (tecla M). O balanço de energia fecha com o trabalho do atuador. A peça nunca amortece: a fatia da perna (épico TASK-CHORE-001) revisa esta decisão com juntas dinâmicas.

## Diretrizes operacionais

```json mentor:diretrizes
[
  {
    "id": "DIR-ADR-004-01",
    "adr": "2026-10-26--implementos-com-atuadores-cinematicos",
    "titulo": "Implementos com atuador cinemático e trabalho registrado",
    "estado": "aceita",
    "regra": "Implementos do carrinho movem as juntas por atuador cinemático (limite de curso e velocidade máxima, sem ceder ao impacto); a reação vai para o corpo do carrinho e todo impacto registra o trabalho do atuador.",
    "alcance": "crates/nucleo_bolas/src/implements.rs e o contato com corpos do solver",
    "excecoes": ["Membros que precisam amortecer o impacto (perna do épico do chute) usam juntas dinâmicas em decisão própria."],
    "substitui": []
  }
]
```
