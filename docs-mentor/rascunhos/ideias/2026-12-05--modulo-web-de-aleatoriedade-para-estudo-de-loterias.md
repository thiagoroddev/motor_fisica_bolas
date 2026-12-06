# Ideia · Módulo web de simulação de aleatoriedade para um site de estudo da loteria federal

- **Data:** 2026-12-05
- **Relacionado:** `docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Como funciona o sorteio e a aleatoriedade.md`; análise `docs-mentor/rascunhos/analises/2026-12-05--sorteio-justo-verificavel-e-dados-reais.md`.

## A ideia, nas palavras do mantenedor

> "colocar na web apenas, adaptado, como um módulo simulação de aleatoriedade de um site estudo de sorteios da loteria federal."

## Pergunta de fundo

Como adaptar o sorteio físico (globo Stresa, 60 bolas, auditoria de aleatoriedade) para rodar só no navegador, como peça educativa dentro de um site que estuda os sorteios da loteria federal?

## Pontos de partida já conhecidos

- O modo `--sorteio` já tem auditoria cumulativa de aleatoriedade (`src/sorteio/multi_globo.rs`) e simula 1 a 6 globos.
- Rodar na web traz as mesmas questões da ideia de comparar engines: desempenho no navegador e física no cliente ou só reproduzida.
- Precisa deixar claro que é simulação educativa, sem relação oficial com a loteria e sem apostas.

## Destino

Ideia em exploração; ainda sem análise nem plano.

Entrou no roteiro `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (05/12/2026), dividida entre **E4** (simulações em massa), **E5** (análise de históricos reais) e **E6** (produto web).
