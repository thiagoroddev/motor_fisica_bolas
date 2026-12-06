# Modo cobrança de falta com chuteira (`--falta`)

> **Bola de origem:** futebol de campo (`CANONICAL_FOOTBALL`) · **Código:** `src/falta/` ·
> **Tarefas:** TASK-RF-006, TASK-RF-007, TASK-RF-010, TASK-RF-011

## Como rodar

```bash
cargo run -- --falta
```

## O que é

Cobrança em gramado aberto, com a bola na marca e uma chuteira anatômica em terceira pessoa. O pé
é um **corpo rígido de contato**: o chute avança a chuteira contra a bola e o resultado sai do
contato contínuo do solver, não de um lançamento com velocidade pronta (como no
[Desafio da falta](<Desafio da falta.md>)).

## Controles

Ajustes valem só na preparação, antes do `Espaço`.

| Tecla | Ação |
| :--- | :--- |
| **`1`** a **`5`** | Presets: peito do pé · chapa (curva interna) · trivela (efeito externo) · cavadinha · bico |
| **`←` / `→`** ou **`A` / `D`** | Mira lateral (ponto de contato no eixo Z) |
| **`↑` / `↓`** ou **`W` / `S`** | Altura do pé (−3 a 12 cm) |
| **`Q` / `E`** | Guinada do pé |
| **`T` / `G`** | Ponta do pé para cima / para baixo (tornozelo, −0,45 a 0,50 rad) |
| **`V` / `B`** | Inclinação lateral da sola (tornozelo, ±0,40 rad) |
| **`P`** | Calçado: chuteira → descalço → tênis |
| **`Z` / `C`** ou **`[` / `]`** | Velocidade do golpe (8 a 38 m/s, passo de 1 m/s) |
| **`Espaço`** | Chutar |
| **`R`** | Reiniciar bola e chuteira |
| **`H`** ou **`X`** | Ocultar / exibir o HUD |
| **Botão direito / roda do mouse** | Girar / aproximar a câmera |

## Regras que não podem quebrar

- Passo fixo de 240 Hz (`FIXED_HZ` em `src/falta/mod.rs`), o mesmo do simulador principal.
- O chute passa pelo contato contínuo com corpos (`step_ball_with_bodies`); o colisor da chuteira
  vem de `crates/nucleo_bolas/src/chuteira.rs` e é reconstruído a cada ajuste de pose.
- Depois do impacto, a chuteira desacelera até parar e não acompanha a bola.

## Onde aprofundar

- Bola: `../Ficha técnica e auditoria no código - Futebol de campo.md`
- Pesquisa do modo: `docs/Pesquisas/pesquisas-estruturadas/pesquisa-modos/Futebol de campo/01 - Controle focado/`
- Contato com corpos rígidos: `docs-mentor/decisoes/2026-10-26--contato-da-bola-com-corpos-rigidos.md`
