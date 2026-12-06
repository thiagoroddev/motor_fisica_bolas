# Decisão — ADR-007 · Build do Cargo na pasta `target/` do projeto

## Contexto e restrições

Desde a TASK-CHORE-002 (22/10/2026), o `.cargo/config.toml` levava o build para fora do repositório, por `target-dir = "../../repo-outros-ubuntu/Engines/bevy/target"`, para reaproveitar o cache do clone do Bevy. As TASK-CHORE-002 e TASK-CHORE-005 reconfirmaram a restrição "O cache do Cargo é dirigido para ../bevy/target.", que está escrita no `.cargo/config.toml` e no `README.md`.

O motivo original deixou de existir: a [decisão do Bevy 0.20.0 estável](2026-10-21--bevy-0-20-estavel.md) tirou a dependência do clone vizinho, e a pasta `Engines/bevy` guardava só o `target/` deste projeto (23 GB). Em 05/12/2026, o mantenedor pediu o build na pasta raiz do projeto.

## Alternativas

1. **`target/` padrão na raiz do projeto, ignorado pelo git.** É o padrão do Cargo, não depende de onde outra pasta está no disco e mantém o cache junto do projeto.
2. **Manter o `target-dir` externo.** Funciona, mas prende o build a um caminho de outro repositório.
3. **`CARGO_TARGET_DIR` no ambiente.** Funciona por máquina, mas some do repositório e cada terminal precisa configurar.

## Decisão

Opção 1, aplicada no commit `7efb519` (`chore(light)`):
- o `.cargo/config.toml` não declara mais `target-dir`;
- `/target/` entra no `.gitignore`;
- saem do índice os 141 artefatos de compilação que o commit inicial tinha versionado.

O cache existente foi movido para `motor_fisica_bolas/target`, no mesmo disco (um `mv`, sem cópia). Uma compilação completa dos testes depois do move recompilou zero crates.

A restrição "O cache do Cargo é dirigido para ../bevy/target." fica **eliminada** por esta ADR.

## Consequências

- O `.cargo/config.toml` continua com um caminho absoluto: o rpath do `libmujoco` em `vendor/`. Ao mover o repositório, só ele precisa ser atualizado.
- A pasta `repo-outros-ubuntu/Engines/bevy` deixou de existir; nenhum outro projeto do mantenedor apontava para ela.
- Logs de gates de tarefas concluídas antes de 05/12/2026 citam `../../repo-outros-ubuntu/Engines/bevy/target`; são histórico e não mudam.
