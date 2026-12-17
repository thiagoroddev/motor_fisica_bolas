# TASK-SPIKE-021 · E11 F2c parte B · Godot com a carga do produto: globos de 1 a 7 em linha (limite do modo de simulacao, TASK-RF-060) com a ABI de varios globos, TVs e CAM 2 ao vivo, placar animado, musica e efeitos

## A resposta
Sim — a Godot 4.8 entrega a carga completa do produto (1 a 7 globos em linha com física multi-thread paralela no `nucleo_nativo`, TVs 3D da mesa alternando entre tela 2D e feed ao vivo da `CAM 2`, monitor PiP `CAM 2`, placares animados com quadrado de destaque e áudio com trilha e SFX), mantendo determinismo bit a bit em todos os 7 casos de referência (`digest_ok = true` em `minima`, `media` e `alta`) e UI/atalhos equivalentes ao Bevy.

Principais ajustes mapeados e consolidados em [`benchmark/PARIDADE_ENGINES.md`](../../../benchmark/PARIDADE_ENGINES.md) e na habilidade [`.claude/skills/paridade-benchmark-engines/SKILL.md`](../../../.claude/skills/paridade-benchmark-engines/SKILL.md):
- Multi-slot paralelo (`MAX_SLOTS = 7`) em `nucleo_nativo` e `fisica_godot`, incluindo `iniciar_slot_str` para passar sementes `u64` de `--reproduzir` sem truncamento no `i64` do GDScript.
- Largada manual por padrão (`t = 0`), relógio controlável (`[P]` pausa e `[C]` `0,25×` fora da medição) e separação entre `Espaço` no `--reproduzir` e `Medir` nos casos de referência `1..N`.
- Métrica paralela de física (`custo_s` = máximo de parede entre slots em vez de soma das 7 threads) e fallback automático no desktop para `node benchmark/registro.mjs gravar` quando `servir.mjs` não estiver no ar.
- Enquadramento fechado em `globo_frontal` e `geral_movel` (`fov = 45°`, `alvo.y = 0,84`, `dist = 2,40 m`), mantendo a TV frontal inteira visível até o topo do globo acrílico.
- UI completa do Bevy adaptada para Godot: barra superior (`[K]`, `[G]`, `[I]`, `[M]`, `Local [L]`, selo de modo/semente), cartão flutuante `[N]`, modais `[K]` e `[I]`, cards `G1..G7` alinhados e quadrado arredondado de destaque animado (`y >= 0,689 m`) antes dos 6 círculos.

## O que foi descartado
- Manter cálculo síncrono em 1 slot ou instanciar 7 `SubViewport`s simultâneos para `CAM 2`: descartado em favor de slots paralelos no `nucleo_nativo` e um único `SubViewport` de `CAM 2` compartilhado (ligado apenas durante captura ou preview `[V]`), preservando GPU/FPS alto.
- Som desligado automaticamente no modo benchmark (`--benchmark-engines`): descartado a pedido do mantenedor para manter áudio ativo em todos os modos nas duas engines (desligável apenas com `--sem-audio` ou `[M]`).

## A tarefa que isto destrava
Habilita a comparação justa desktop Bevy × Godot com carga de 1 a 7 globos e destrava a paridade nas próximas engines (`TASK-SPIKE-016` Godot Web, Unity, Unreal, Babylon e Three.js) usando o checklist de `benchmark/PARIDADE_ENGINES.md`.

## Desfecho e Validacao Real
- Validado visualmente pelo mantenedor na janela exportada da Godot (`e11-godot.x86_64`) e por capturas automatizadas em 1 e 7 globos (`globo_frontal`, `geral_movel`, `--reproduzir`, `[I]`, `[K]`).
- Rodadas gravadas em `benchmark/resultados/godot/desktop/` (`alta` 1g: `152,6 FPS`, `r = 0,3311`; `alta` 7g: `130,5 FPS`, `r = 0,4279`; `media` 7g: `414,5 FPS`, `r = 0,4369`; `minima` 7g: `584,8 FPS`, `r = 0,4487`), todas com `dig_ok = true` e validadas pelo esquema v1 / contrato v4.
- Todos os testes (`cargo test -p nucleo_nativo`, `node --test benchmark/registro.test.mjs`) e os 5 gates do `mentor.mjs` (`tipos`, `lint`, `testes`, `build`, `determinismo`) aprovados.
