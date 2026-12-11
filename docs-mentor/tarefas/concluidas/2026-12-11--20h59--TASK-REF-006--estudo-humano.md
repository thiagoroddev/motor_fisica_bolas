# TASK-REF-006 · Comentários de documentação no item certo em sorteio.rs, globe.rs e sorteio/mod.rs

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A04 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto. Mexe em arquivo `.rs`: roda no ramo `task/TASK-REF-006`.

### Problema

Quatro comentários de documentação (`///`) ficaram no item errado. O padrão é o mesmo nos quatro: um item novo foi inserido entre a doc e o dono dela. O rustdoc mostra o texto trocado, e três itens ficaram sem doc.

| Arquivo | Onde está | De quem é |
|---|---|---|
| `crates/nucleo_bolas/src/sorteio.rs` | 1ª linha de `sorteada_ha_pelo_menos`: "O início já foi pedido (tecla ou modo automático)…" | `iniciado()`, hoje sem doc |
| `crates/nucleo_bolas/src/globe.rs` | acima de `SENSOR_SUPORTE_ACIMA_DO_TRILHO_M`: "Geometria do globo lida do JSON embutido no binário." | `carregar_config()`, hoje sem doc |
| `crates/nucleo_bolas/src/globe.rs` | 1ª linha de `y_do_trilho`: "Face de cima da bandeja no ponto `x`…" | `y_da_bandeja`, hoje sem doc |
| `src/sorteio/mod.rs` | `linhas_da_reproducao` tem duas primeiras linhas concorrentes | fica a que descreve o retorno ("Linhas da reprodução no cartão `[I]`, curtas para caber nele.") |

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Mover as quatro linhas para os donos, sem reescrever texto | Sim | Quatro movimentos de linha |
| B | A, mais o lint `missing_docs` no núcleo | Só o item sem doc, não o texto trocado; acenderia em dezenas de itens públicos | Muito maior que o achado |

### Critérios de aceite

1. Cada texto fica no item que ele descreve, e nenhum item perde doc.
2. Nenhuma linha de código muda: `git diff -U0` só com linhas `///`.
3. Gates `tipos` e `lint` verdes.

### Discordância e riscos

Nenhuma ferramenta pega doc no item errado; fica a lição (ao inserir um item logo abaixo de uma doc, a doc passa a ser dele). Sem riscos: só comentário.

### Proporcionalidade

Pediram corrigir quatro comentários fora do lugar; proponho mover quatro linhas, sem reescrever nem acrescentar nada.

### Decisões, reuso e avaliação

- **DIR-ADR-008-01:** só comentário no núcleo.
- **Reuso:** os próprios textos, que estão certos e só no lugar errado.
- **Avaliação:** P/P, complexidade baixa.
- **Validação:** gates `tipos` e `lint`. `testes`, `build` e `determinismo` ficam de fora: comentário não muda o binário nem o comportamento (validação proporcional, núcleo §7).
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor: as linhas foram movidas sem mudar uma palavra.
- Em `linhas_da_reproducao` ficou a frase que descreve o retorno ("Linhas da reprodução no cartão `[I]`, curtas para caber nele."); a outra ("Linha do cartão `[I]` no modo Reproduzir.") foi apagada, porque diz o mesmo com menos precisão.

## O que nao foi feito, e por que
- Lint `missing_docs` (opção B): descartado no Portão 1.

## Testes de descoberta
Nenhum.

## Aprendizados
- Inserir um item logo abaixo de uma doc existente faz a doc passar a ser dele, e nenhuma ferramenta acusa. Ao inserir item novo, conferir a linha de cima.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só comentários de documentação mudam.

## Desfecho e Validacao Real

Entregue: os quatro textos estão nos itens que descrevem (`iniciado`, `carregar_config`, `y_da_bandeja`, e uma só frase em `linhas_da_reproducao`). `git diff -U0` dos `.rs` não tem nenhuma linha que não seja `///`.

Gates `tipos` e `lint` aprovados. `testes`, `build` e `determinismo` não rodados, por decisão do Portão 1: comentário não muda o binário. Revisão de task registrada sem achados.

Validação manual: não se aplica (só comentário).

```json mentor:memoria
{
  "resultado": "Quatro comentarios de documentacao voltaram aos itens donos (iniciado, carregar_config, y_da_bandeja, linhas_da_reproducao); nenhuma linha de codigo mudou.",
  "aprendizados": [
    "Item inserido logo abaixo de uma doc existente herda a doc; nenhuma ferramenta acusa"
  ],
  "limites_conhecidos": []
}
```
