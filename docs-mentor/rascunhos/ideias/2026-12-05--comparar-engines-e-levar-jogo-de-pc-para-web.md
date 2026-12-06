# Ideia · Comparar beleza e desempenho entre engines, com foco em web

- **Data:** 2026-12-05
- **Relacionado:** seção 3 ("Portabilidade Multi-Engine, *Asset-First*") e Etapa 5 opcional de `docs-mentor/rascunhos/planejamentos/2026-12-01--acabamentos-estudio-tv-e-portabilidade-multi-engine.md`; seção 6 (plataformas) de `docs-mentor/rascunhos/planejamentos/2026-12-05--sorteio-online-justo-verificavel.md`.

## A ideia, nas palavras do mantenedor

> "comparar a beleza e desempenho em diferentes engines, principalmente web, para explorar como fazer um jogo de pc rodar no mesmo nível na web."

## Pergunta de fundo

O que separa um jogo de PC de um jogo no navegador, em gráfico e desempenho, e quanto dessa distância cada engine consegue fechar com o mesmo conteúdo (o globo Stresa, o estúdio de TV e as 60 bolas)?

## Pontos de partida já conhecidos

- O conteúdo foi pensado para ser portável: modelos em `.glb` e física própria em `src/physics/` sem dependência de Bevy.
- No navegador o Bevy roda praticamente numa thread só; efeitos como SSAO e feixes volumétricos pesam; WebGPU e WebGL2 têm recursos diferentes.
- A física (60 bolas, 960 Hz efetivos) também precisaria rodar no navegador, ou ser só reproduzida.

## Destino

Ideia em exploração; ainda sem análise nem plano.

Entrou no roteiro `docs-mentor/rascunhos/planejamentos/2026-12-05--roteiro-do-produto-sorteio-web.md` (05/12/2026) como **E2 · Teste da plataforma web** (Bevy web × Babylon.js × PlayCanvas, com o núcleo em Rust).
