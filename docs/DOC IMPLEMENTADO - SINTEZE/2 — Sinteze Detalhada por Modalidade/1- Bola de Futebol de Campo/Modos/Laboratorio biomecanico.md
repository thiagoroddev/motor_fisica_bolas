# Modo laboratório biomecânico (`--biomecanica`)

> **Bola de origem:** futebol de campo (`CANONICAL_FOOTBALL`) · **Código:** `src/biomecanica/` ·
> **Tarefas:** TASK-RF-012, TASK-RF-013, TASK-RF-014, TASK-RF-018, TASK-RF-019, TASK-RF-020,
> TASK-CHORE-006

## Como rodar

```bash
cargo run -- --biomecanica
```

Precisa do `libmujoco` em `vendor/mujoco-3.17.0/lib` (o caminho fica no `rpath` do
`.cargo/config.toml`) e do modelo `assets/models/free_kick.xml`.

## O que é

Estúdio de chute com o esqueleto MyoSim (MuJoCo) e uma perna de 7 eixos articulados. A pose de
preparação e a de finalização definem o golpe; depois do contato, o voo da bola é aerodinâmico
(`src/biomecanica/flight.rs`). O modo assistido monta a pose a partir do preset; o manual parte dos
eixos que você ajustou.

## Controles

| Tecla | Ação |
| :--- | :--- |
| **`1`** a **`7`** + **`←` / `→`** | Escolher um eixo e ajustá-lo |
| **`W/S`** · **`D/A`** · **`E/Q`** | Quadril: flexão · abertura · rotação |
| **`R/F`** | Joelho: flexão |
| **`T/G`** · **`Y/H`** · **`U/J`** | Tornozelo: flexão · subtalar · antepé |
| **`Shift`** | Ajuste fino (20% da velocidade) |
| **`I/K`** · **`O/L`** | Posição do corpo: frente / trás · lateral |
| **`V`** | Próximo preset: peito do pé · chapa · trivela · cavadinha · neutra |
| **`Tab`** | Modo assistido / manual |
| **`Espaço`** | Executar / pausar o chute |
| **`N`** | Avançar um passo (com o chute pausado) |
| **`[` / `]`** | Escala de tempo (0,02 a 1) |
| **`-` / `=`** | Velocidade do balanço da perna (0,25 a 1,5) |
| **`P`** | Calçado: chuteira anatômica / só esqueleto |
| **`M`** | Mostrar / ocultar músculos |
| **`C`** | Próxima câmera |
| **`F5`** ou **`Ctrl+S`** | Salvar a pose no slot ativo |
| **`F6`** ou **`B`** | Trocar de slot |
| **`Backspace`** · **`Shift+Backspace`** | Reiniciar · voltar aos valores de fábrica do preset |
| **`Esc`** | Sair |
| **Botão direito / roda do mouse** | Girar / aproximar a câmera |

## Regras que não podem quebrar

- O arsenal de poses fica em `assets/data/biomecanica_arsenal.json`, com 5 slots e a última sessão.
  É estado de uso, local e fora do git (TASK-BG-012): os presets de fábrica vêm do código
  (`ArsenalStorage::default`), e sem o arquivo o modo abre com eles e o cria ao salvar. JSON
  corrompido volta para o padrão em vez de travar o modo; os testes gravam numa cópia temporária,
  nunca no arquivo real.
- O esqueleto é o do modelo MuJoCo: o calçado 3D não pode deformar a anatomia (TASK-CHORE-006).

## Onde aprofundar

- Bola: `../Ficha técnica e auditoria no código - Futebol de campo.md`
- Pesquisa do modo: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/`
- Build com MuJoCo: `docs-mentor/decisoes/2026-12-05--ADR-007--build-do-cargo-na-pasta-do-projeto.md`
