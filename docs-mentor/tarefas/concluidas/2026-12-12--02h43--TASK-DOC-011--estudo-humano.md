# TASK-DOC-011 · Caminhos antigos de src/physics nos registros Alterações feitas das bolas

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A10 (observação). Cerimônia Standard, perfil compacto. Só documentação: direto na `main`.

### Problema

Os registros `Alteraçoes feitas.md` das bolas 2 a 10 citam `src/physics/profile.rs` e `src/physics/solver.rs`, que desde a TASK-REF-002 estão em `crates/nucleo_bolas/src/`. São registros históricos: o caminho valia na época. Os outros caminhos citados (`src/physics/ai_calibration.rs` e `src/physics/mod.rs`) continuam valendo. O registro da bola de futebol de campo não cita `src/physics`.

**Nome canônico:** registro histórico (changelog) imutável com referências que envelheceram; o costume é anotar, não reescrever.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Nota de uma linha abaixo do título de cada registro, sem tocar no corpo | Sim: quem abre vê que os caminhos são da época e onde estão hoje; o histórico fica intacto | 9 linhas idênticas |
| B | Reescrever os caminhos no corpo | Sim para navegar | Reescreve história: diria que a mudança foi feita num arquivo que não existia na época |
| C | Não mexer e cancelar a tarefa | Não: o leitor continua procurando `src/physics/profile.rs` | Zero |

### O que muda (opção A)

Nos 9 registros (bolas 2 a 10), logo abaixo do título:

> Registro histórico: os caminhos são os da época. Desde a `TASK-REF-002`, `profile.rs` e `solver.rs` estão em `crates/nucleo_bolas/src/`; em `src/physics/` ficaram `ai_calibration.rs`, `mod.rs`, `biomecanica.rs` e `telemetry.rs`.

### Critérios de aceite

1. Os 9 registros levam a nota, idêntica, logo abaixo do título.
2. Nenhum caminho histórico do corpo é reescrito (`git diff -U0` só com as linhas da nota).
3. A nota bate com o código (`ls` de `crates/nucleo_bolas/src/` e `src/physics/`).

### Proporcionalidade

A RG-002 anotou caminhos envelhecidos em registros históricos; proponho uma linha idêntica no topo de cada um, sem reescrever o histórico.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** os registros continuam na pasta de cada bola. **Avaliação:** P/P, baixa.
- **Validação:** grep da nota, `git diff -U0`, `ls` das pastas e `mentor verificar`; gates do produto não se aplicam.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor com a nota proposta, sem mudança de texto. A nota entra logo abaixo do título, antes do primeiro parágrafo.

## O que nao foi feito, e por que
- Reescrever os caminhos no corpo (B): descartado, para não reescrever o histórico.
- O registro da bola de futebol de campo não cita `src/physics` e ficou sem nota.

## Testes de descoberta
Nenhum.

## Aprendizados
- Registro histórico se anota, não se reescreve: a nota diz onde o código está hoje sem mudar o que o registro afirma sobre a época.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só registros de documentação mudam.

## Desfecho e Validacao Real

Entregue: os 9 registros `Alteraçoes feitas.md` das bolas 2 a 10 têm a nota idêntica logo abaixo do título. `git diff -U0` só acrescenta as linhas da nota; nenhum caminho do corpo mudou. A nota bate com `ls` de `crates/nucleo_bolas/src/` e `src/physics/`. Gates do produto não se aplicam (só documentação); `mentor verificar` aprovado.

Validação manual: não se aplica (só documentação).

```json mentor:memoria
{
  "resultado": "Os registros Alteracoes feitas das bolas 2 a 10 ganharam uma nota dizendo que os caminhos sao da epoca e onde profile.rs e solver.rs estao hoje; o corpo historico ficou intacto.",
  "aprendizados": [
    "Registro historico se anota, nao se reescreve"
  ],
  "limites_conhecidos": []
}
```
