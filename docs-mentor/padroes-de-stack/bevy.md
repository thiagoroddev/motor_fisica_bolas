# bevy

Papel no projeto: Motor de jogo ECS, agendamento de sistemas e renderização 3D · Versao: 0.20.0 estável (crates.io; Cargo.lock versionado)

## Decidido

- Execute a física no agendamento `FixedUpdate` configurado a 240 Hz (`Time::<Fixed>::from_hz(240.0)`)
- Sistemas do jogador articulado que interagem com a bola compartilham a mesma cadência e o fator de tempo da simulação; nenhum solver separado aplica um segundo impulso à bola.
- Use `overstep_fraction_f64()` no `Update` para interpolação suave da posição e rotação dos visuais 3D
- Represente o estado da simulação como Resources (`RoomSimulationState`, `BallVisualMaterials`) e componentes ECS específicos
- Isole a lógica de física pura (`src/physics/`) sem dependências diretas de Bevy para permitir execução headless ultrarrápida via CLI
- Alterne bolas por troca de materiais e ajuste de escala visual na raiz da entidade, sem destruir/recriar malhas
- Resolva o Bevy do produto pelo pacote estável oficial do crates.io e versione `Cargo.lock` para fixar a árvore validada; evite misturar crates Bevy vindas de path/Git e registry
- No perfil dev, compile as dependências com `opt-level = 3` e `debug = "line-tables-only"`, e o código do projeto com `opt-level = 1` e depuração completa, declarados em `.cargo/config.toml` (vale para o produto e para os spikes quando o cargo roda dentro do repositório)

## Por que

- Desacoplar a física do Bevy permite rodar a suíte de calibração por IA em 30 ms no modo headless sem inicializar janela ou contexto gráfico.
- Sem otimização, Avian e Rapier gastaram 2,9–4,5 ms por passo fixo em debug (orçamento de 4,17 ms a 240 Hz) e travaram a janela; otimizar só as dependências mantém a recompilação do nosso código rápida (TASK-CHORE-005).
- Com depuração completa nas dependências, o linker passou de 6,7 GB de RAM por recompilação e travou a máquina de 14 GiB; só arquivo e linha mantêm os backtraces úteis com bem menos memória (TASK-CHORE-005).

## Nao usamos

- Motores de física genéricos (Rapier, XPBD) para a bola: motores de corpo rígido não reproduzem viscoelasticidade dependente de velocidade, saturação Magnus ou crise de arrasto.
- Recriação de malha ao trocar de bola: despawn/spawn causa stuttering e gargalo visual.

## Exemplo curto

```rust
App::new()
    .insert_resource(Time::<Fixed>::from_hz(240.0))
    .add_systems(FixedUpdate, step_physics_fixed)
    .add_systems(Update, interpolate_ball_visuals);
```

## Revisar quando

- O depurador precisar entrar no código do Bevy ou de uma engine: rebaixar o `opt-level` só daquele pacote em `[profile.dev.package.<nome>]`.
- Uma nova versão estável do Bevy ou um plugin mudar a origem/versão das crates; conferir o guia oficial, a árvore resolvida e os gates antes de atualizar `Cargo.toml` e `Cargo.lock`.
