# TASK-DOC-008 · Documento de aleatoriedade sem a divergência de passo entre app e núcleo já resolvida

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A07 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto. Só documentação: roda direto na `main`.

### Problema

`Como funciona o sorteio e a aleatoriedade.md`, seção 6, parágrafo "Limite honesto", termina com: "O passo do app (`1/240 s ÷ 4`, arredondado pelo `Duration`) ainda não é o passo do núcleo (`1/960 s`): um registro do app reproduz no app, não na web, até essa diferença ser resolvida."

A TASK-BG-010 resolveu isso: `EstadoSorteio::avancar_tick` usa `config.passo_s()`, e os testes `registro_novo_grava_o_passo_do_nucleo`, `app_e_nucleo_dao_o_mesmo_sorteio` e `reproducao_usa_o_passo_gravado` provam o passo novo e o tratamento dos registros antigos. A seção 1 e a tabela do registro (campo `passo`) já dizem o certo; o documento se contradiz.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Trocar a frase pela situação atual, no mesmo parágrafo | Sim; quem lê o "Limite honesto" procura ali os limites da reprodução | Uma frase |
| B | Apagar a frase | Sim, a tabela já cita o passo antigo | O limite dos registros antigos some da seção de limites |

### O que muda (opção A)

- **[MODIFY] `Como funciona o sorteio e a aleatoriedade.md`**, seção 6, "Limite honesto": a última frase vira

  > Registros gravados antes da `TASK-BG-010` guardam o passo antigo do app (`1/240 s ÷ 4`, arredondado pelo `Duration`) e reproduzem com ele, só no app; os gravados depois usam o subpasso do núcleo (`1/960 s`), o mesmo que o gate `determinismo` prova igual no x86_64 e no wasm32.

### Critérios de aceite

1. A seção 6 não diz mais que o passo do app difere do passo do núcleo.
2. A frase nova bate com o código e os testes citados.
3. A frase nova não contradiz a seção 1 nem a tabela do registro.

### Discordância e riscos

Não prometer reprodução na web: ainda não existe player web (E2). A frase fala do passo que o gate `determinismo` prova igual no wasm32, não de um reprodutor na web.

### Proporcionalidade

Pediram corrigir uma frase desatualizada; proponho trocar essa frase, nada além.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** a correção fica no documento canônico do sorteio.
- **Reuso:** o texto já correto da seção 1 e da tabela do registro.
- **Avaliação:** P/P, complexidade baixa.
- **Validação:** leitura do diff contra o código; `mentor verificar`. Gates do produto não se aplicam.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor com a frase proposta, sem mudança de texto.

## O que nao foi feito, e por que
- A seção da semente do mesmo documento (RG-002-A08) fica para a TASK-DOC-009.

## Testes de descoberta
Nenhum.

## Aprendizados
Nada novo.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só um documento muda.

## Desfecho e Validacao Real

Entregue: o "Limite honesto" da seção 6 diz a situação atual do passo (registros antes da `TASK-BG-010` com o passo antigo, só no app; depois, o subpasso do núcleo, provado igual no wasm32). Conferido contra `avancar_tick` (`config.passo_s()`) e os testes `registro_novo_grava_o_passo_do_nucleo`, `reproducao_usa_o_passo_gravado` e `app_e_nucleo_dao_o_mesmo_sorteio`; não contradiz a seção 1 nem a linha `passo` da tabela do registro. Gates do produto não se aplicam (só documentação); `mentor verificar` aprovado.

Validação manual: não se aplica (só documentação).

```json mentor:memoria
{
  "resultado": "O documento do sorteio nao diz mais que o passo do app difere do passo do nucleo; o Limite honesto descreve registros antigos (passo antigo, so no app) e novos (1/960 s).",
  "aprendizados": [],
  "limites_conhecidos": []
}
```
