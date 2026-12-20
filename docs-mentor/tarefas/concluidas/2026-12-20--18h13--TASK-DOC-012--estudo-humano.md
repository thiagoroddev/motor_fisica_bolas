# TASK-DOC-012 · Habilidades de desenvolvimento de jogos a partir das armadilhas reais do repositório: 12 genéricas (também em ~/.claude/skills) e bevy-0-20-na-pratica

## Plano aprovado (Portão 1, 20/12/2026)

Pedido do mantenedor: habilidades de criação de jogos com o que só se aprende na prática, das dificuldades que a
própria IA teve e de como as resolveu, quantas houvesse com qualidade, específicas e genéricas para qualquer
plataforma.

Fonte: os aprendizados registrados nos JSON das tarefas concluídas (cerca de 300) e as seções de armadilhas dos
desfechos dos estudos. As skills por engine que já existiam (`unreal-5-9-benchmark`, `unity-6-7-urp-benchmark`,
`godot-4-8-benchmark`, `babylon-9-webgpu-benchmark`, `paridade-benchmark-engines`) ficam como estão e são
referenciadas, sem repetir as peculiaridades de versão.

Habilidades, em `docs-mentor/skills/<nome>/SKILL.md`, no formato sintoma, causa real, solução e como provar, com a
tarefa de origem de cada item:

| # | Habilidade | Escopo |
|---|---|---|
| 1 | `diagnostico-de-bugs-em-jogos` | diagnósticos errados da IA, testes que não provam, ferramentas que destroem trabalho |
| 2 | `determinismo-e-replay` | bit a bit entre x86_64, wasm32 e Android; tempo, sementes, replay |
| 3 | `fisica-de-contato-na-pratica` | solver de penalidade, cantos, contato enterrado, pilhas densas, calibração |
| 4 | `medicao-de-desempenho-em-jogos` | VSync, compositor, rAF, aquecimento, onde o custo está |
| 5 | `portar-cena-entre-engines` | contratos neutros, unidades de luz, limites, comparação de imagens |
| 6 | `build-e-exportacao-de-jogos` | stripping, cook, PSO, caminhos, Android, worktree |
| 7 | `pipeline-blender-gltf` | script idempotente, normais, z-fighting, compressão |
| 8 | `iluminacao-e-pos-pbr` | IBL, luz de área, neblina, pós e dependências, tela preta |
| 9 | `ui-input-e-hud-em-jogos` | ABNT2, catálogo de atalhos e flags, HUD, fontes, áudio |
| 10 | `cameras-secundarias-e-render-to-texture` | custo, pré-passes, UI, contraste |
| 11 | `nucleo-de-simulacao-compartilhado` | ABI C, abortos, travas, slots, digest por build |
| 12 | `jogos-na-web-webgpu-webgl` | Worker, contexto seguro, celular, pacote |
| 13 | `bevy-0-20-na-pratica` | armadilhas da API e do ambiente do Bevy 0.20 (só neste repositório) |

As 12 genéricas também em `~/.claude/skills/<nome>/SKILL.md`, para valerem em outros repositórios (aprovado "nos
dois"). Cópias do projeto em `.agents/skills/` e `.claude/skills/` pelo `node mentor.mjs gerar`.

Proporcionalidade: pediram quantas houvesse com qualidade; são 13, cada uma com pelo menos 6 casos reais. Áudio e
captura de tela ficariam magras e entraram em outras (9 e 1).

## Decisoes tomadas
- Uma habilidade por competência que atravessa engines; o que é de versão de engine fica na skill da engine, com
  referência cruzada.
- Cada item cita a tarefa de origem, para quem quiser o detalhe no estudo; na cópia do usuário a origem é nomeada
  como "repositório `motor_fisica_bolas`" e nenhum caminho deste repositório é necessário para aplicar a regra.
- `~/.claude/skills/synced/` é a pasta sincronizada pelo app e não foi tocada; as genéricas ficam ao lado dela.

## O que nao foi feito, e por que
- O `LEIA-ME.md` das skills não lista skills, então não precisou mudar (saiu de `plano.muda`).
- A tabela "Padrões de Stack e Habilidades de Domínio" do `AGENTS.md` não ganhou as novas: as skills se carregam pela
  descrição; incluir gatilhos ali é decisão do mantenedor.

## Testes de descoberta
Nenhuma: só documentação.

## Aprendizados
- O filtro por palavra-chave nos estudos pega só o cabeçalho dos blocos de aprendizados; o material estruturado está
  nos JSON das tarefas (`aprendizados`, `armadilhas`).
- O `mentor verificar` acusa o estudo da TASK-SPIKE-028 acima do teto de tamanho (anterior a esta tarefa).

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Abrir uma sessão nova em outro repositório e pedir algo de jogo (ex.: "meu FPS cai para 95 com VSync"): a skill
   `medicao-de-desempenho-em-jogos` deve aparecer entre as disponíveis.
2. Ler duas habilidades à escolha e conferir se os casos batem com a memória do que aconteceu.

## Desfecho e Validacao Real
- 13 habilidades criadas em `docs-mentor/skills/` (1.099 linhas no total), copiadas pelo `node mentor.mjs gerar`
  para `.agents/skills/` e `.claude/skills/`; as 12 genéricas instaladas em `~/.claude/skills/`, conferidas iguais à
  fonte por `cmp`.
- Frontmatter `name` igual ao nome da pasta nas 13.
- Carga real: logo depois da instalação, a lista de skills disponíveis da própria sessão do Claude Code passou a
  mostrar as 12 genéricas com as descrições, lidas de `~/.claude/skills/`.
- `node mentor.mjs verificar`: o único achado restante é o teto do estudo da TASK-SPIKE-028, anterior a esta tarefa.
- Gates do produto: não se aplicam (sem código; diff fora de `src/`, `crates/`, `assets/`, `benchmark/`).
- Armadilha: um nome de referência curto ("paridade") foi trocado pelo nome completo da skill, e a cópia do usuário
  foi atualizada depois.
