# TASK-DOC-009 · Documento de aleatoriedade aponta semente::misturar como fonte da mistura da semente

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A08. Cerimônia Standard, perfil compacto. Só documentação: direto na `main`.

### Problema

A seção 4 de `Como funciona o sorteio e a aleatoriedade.md` diz que `gerar_semente_criptografica()` (`entropia.rs`) mistura com BLAKE3 e que "a função pura `derivar_semente_de_insumos()` é determinística e testada (`entropia.rs`)". Desde a TASK-REF-005, a mistura e o teste de caracterização estão em `crates/nucleo_bolas/src/semente.rs` (`misturar`, `mistura_igual_a_de_antes_para_insumos_fixos`, `misturar_e_deterministica_e_sensivel_aos_insumos`); `entropia.rs` coleta bytes do sistema e horário, e `derivar_semente_de_insumos` só adapta a `Localidade` do app. Quem for escrever o verificador (E9) procuraria a mistura no lugar errado.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Corrigir as duas frases que apontam a fonte | Sim | Duas frases |
| B | Reescrever a seção 4 | Sim | Maior, sem ganho: a tabela de insumos está certa |

### O que muda (opção A)

- Abertura da semente (seção 4) vira:

  > Desde a `TASK-RF-045`, a semente vem de `gerar_semente_criptografica()` (`src/sorteio/entropia.rs`), que coleta da plataforma os bytes do sistema e o horário e chama `semente::misturar` (`crates/nucleo_bolas/src/semente.rs`, desde a `TASK-REF-005`), que mistura com **`BLAKE3`**:

- Última frase do parágrafo do digest vira:

  > A mistura é a função pura `semente::misturar`, igual em todo alvo e testada no núcleo (`mistura_igual_a_de_antes_para_insumos_fixos`, `misturar_e_deterministica_e_sensivel_aos_insumos`); `derivar_semente_de_insumos()` (`entropia.rs`) só passa a `Localidade` do app para os insumos.

### Critérios de aceite

1. O documento aponta `semente::misturar` como a fonte da mistura e `entropia.rs` como a coleta da plataforma.
2. Os testes citados existem com esses nomes no núcleo.

### Proporcionalidade

Pediram apontar a fonte certa da mistura; proponho trocar as duas frases que apontam a errada.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** correção no documento canônico. **Reuso:** a tabela de insumos, que continua certa. **Avaliação:** P/P, baixa.
- **Validação:** leitura do diff contra o código e `mentor verificar`; gates do produto não se aplicam.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor com as duas frases propostas, sem mudança de texto.

## O que nao foi feito, e por que
- O resto da seção 4 (tabela de insumos, sementes fixas) continua certo e não foi tocado.

## Testes de descoberta
Nenhum.

## Aprendizados
Nada novo.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só um documento muda.

## Desfecho e Validacao Real

Entregue: a seção 4 aponta `semente::misturar` (`crates/nucleo_bolas/src/semente.rs`) como a fonte da mistura e `entropia.rs` como a coleta da plataforma. Os dois testes citados existem com esses nomes em `semente.rs`. Gates do produto não se aplicam (só documentação); `mentor verificar` aprovado.

Validação manual: não se aplica (só documentação).

```json mentor:memoria
{
  "resultado": "O documento do sorteio aponta semente::misturar no nucleo como a fonte da mistura da semente; entropia.rs aparece como a coleta da plataforma.",
  "aprendizados": [],
  "limites_conhecidos": []
}
```
