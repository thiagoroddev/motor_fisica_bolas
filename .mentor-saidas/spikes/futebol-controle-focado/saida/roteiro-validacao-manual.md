# Roteiro de validação manual · SPIKE 001

## Antes de começar

Abra o terminal integrado do VS Code na raiz `sala_bolas`. Os manifestos Avian/Rapier usam a cópia diagnóstica `uma cópia temporária do Bevy com metadados normalizados para 0.20.0`; os alvos de compilação e os temporários ficam no SSD, em `.mentor-saidas`. Se a cópia em `/tmp` não existir, pare: recriar ou substituir essa cópia não deve ser confundido com validar o fork real.

As execuções são headless. O operador verá logs no terminal, não um jogador renderizado. A validação visual de equilíbrio, câmera lenta e legibilidade do controle segue pendente.

## Avian

Execute uma vez por modo, observando as seis amostras até `t=5.0`:

```bash
export CARGO_HOME=/tmp/cargo-futebol
export TMPDIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/tmp"
export CARGO_TARGET_DIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian"
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- no-input
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- control
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian/Cargo.toml -- contact
```

Confira se `no-input` mantém a perna perto da pose inicial, se `control` move a perna e se `contact` desloca a bola em `+X`. O manifesto habilita `xpbd_joints`; sem esse recurso as juntas não são resolvidas.

## Rapier

```bash
export CARGO_HOME=/tmp/cargo-futebol
export TMPDIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/tmp"
export CARGO_TARGET_DIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-rapier"
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- no-input
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- control
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier/Cargo.toml -- contact
```

O código atual usa a calibração mais forte (`300`, `800`, `40`). Compare ângulos e posições, não `foot_v`, que não é atualizado nessa instrumentação. O log com os parâmetros iniciais está preservado em `rapier-control-final.log`; o perfil atual está em `rapier-control-tuned.log`.

## Solver próprio atual

```bash
export CARGO_HOME=/tmp/cargo-futebol
export TMPDIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/tmp"
export CARGO_TARGET_DIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-solver"
cargo run --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/solver-proprio/Cargo.toml
```

Esse executável inclui diretamente `src/physics/solver.rs` e seus módulos existentes. Confirme que velocidade zero gera impulso zero e que a velocidade de referência do pé gera velocidade da bola em `+X`. Ele não integra um corpo articulado.

## Reproduzir a verificação do fork real

Estes dois comandos devem falhar neste estado; o erro esperado cita duas versões/identidades de `bevy_app` ao chamar `App::add_plugins`. A falha confirma o bloqueio semver/type-identity, não a compilação das engines contra o fork:

```bash
export CARGO_HOME=/tmp/cargo-futebol
export TMPDIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/tmp"
export CARGO_TARGET_DIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-avian"
cargo check --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/avian-fork-check/Cargo.toml
export CARGO_TARGET_DIR="$PWD/.mentor-saidas/spikes/futebol-controle-focado/codigo/target-rapier"
cargo check --offline --manifest-path .mentor-saidas/spikes/futebol-controle-focado/codigo/rapier-fork-check/Cargo.toml
```

## Registro

Use `casos-validacao.md` para anotar quais comandos rodaram no seu VS Code, se os valores conferem com os logs salvos e se considera suficiente a evidência numérica para avançar. Não marque como validado o equilíbrio, a resposta visual em câmera lenta ou a compatibilidade com o fork real: esses pontos ainda não estão cobertos.
