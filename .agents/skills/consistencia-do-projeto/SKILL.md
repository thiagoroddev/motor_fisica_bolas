---
name: consistencia-do-projeto
description: Diretrizes operacionais e restrições arquiteturais vigentes do projeto derivadas das ADRs.
---

# Consistência do Projeto: Diretrizes Arquiteturais Vigentes

<!-- Gerado por `node mentor.mjs gerar`. Não edite manualmente: edite a ADR de origem e rode gerar. -->

Este documento consolida as diretrizes operacionais extraídas das Architecture Decision Records (ADRs) do projeto.
Toda tarefa de planejamento, implementação e revisão técnica deve consultar e respeitar as diretrizes vigentes listadas abaixo.
Em caso de dúvida ou necessidade de aprofundamento de contexto e alternativas consideradas, consulte o documento integral da respectiva ADR.

## Diretrizes Vigentes

### DIR-ADR-003-01 · Contato bola–corpo no solver próprio
- **ADR de origem**: `2026-10-26--contato-da-bola-com-corpos-rigidos`
- **Alcance**: `src/physics (solver da bola e corpos de contato)`
- **Regra**: Contato da bola com corpos rígidos usa o contato contínuo do solver próprio, com a reação oposta integrada no corpo nos mesmos micro-passos; nenhuma engine nem impulso extra aplica força à bola na mesma colisão.
- **Exceções**: O golpe articulado instantâneo do simulador principal (apply_articulated_strike) continua até ser substituído.

### DIR-ADR-004-01 · Implementos com atuador cinemático e trabalho registrado
- **ADR de origem**: `2026-10-26--implementos-com-atuadores-cinematicos`
- **Alcance**: `src/physics/implements.rs e o contato com corpos do solver`
- **Regra**: Implementos do carrinho movem as juntas por atuador cinemático (limite de curso e velocidade máxima, sem ceder ao impacto); a reação vai para o corpo do carrinho e todo impacto registra o trabalho do atuador.
- **Exceções**: Membros que precisam amortecer o impacto (perna do épico do chute) usam juntas dinâmicas em decisão própria.

## Decisões Legadas em Linguagem Natural

⚠️ Os seguintes arquivos de ADR não possuem bloco estruturado `mentor:diretrizes` (extração pendente) e dependem de consulta direta ao texto original:

- `docs-mentor/decisoes/2026-10-21--bevy-0-20-estavel.md`
- `docs-mentor/decisoes/2026-10-21--organizacao-das-pesquisas-por-modo-de-jogo.md`
