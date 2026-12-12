# TASK-RF-055 · Documentação da semente não promete verificar a origem dela antes do E9

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A06 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`), observação. Requisito RF-7. Cerimônia Standard, perfil compacto. Ramo `task/TASK-RF-055`.

### Problema

A doc do módulo `crates/nucleo_bolas/src/semente.rs` diz que "qualquer pessoa com os insumos publicados recalcula a semente de um sorteio". O registro guarda a semente e o hash curto, não os insumos (32 bytes do CSPRNG do sistema, horário em ns, contador, índice do globo). Hoje o registro prova que **a semente reproduz o sorteio**, não **de onde ela veio**. É a única promessa desse tipo no projeto (busca por "recalcul", "insumos publicados", "qualquer pessoa").

**Nome canônico:** aleatoriedade verificável por compromisso e revelação (*commit-reveal*). Sem um compromisso publicado antes do sorteio, gravar os insumos não impede que alguém escolha a semente por tentativa (*grinding*): sortear bytes até achar o resultado desejado e gravar esses bytes.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| A | Gravar os insumos por globo no registro e o `--reproduzir` recalcular a mistura e conferir com a semente | Não no sentido que importa: confere a conta, mas os insumos são escritos pelo próprio programa depois do sorteio. Parece verificação sem ser | M: campo novo no registro, compatibilidade com registros antigos, conferência no `--reproduzir`, testes |
| **B (recomendada)** | Corrigir a doc que promete a verificação; os insumos ficam para o E9 | Sim para o achado, que pede só que nenhuma documentação prometa a verificação da origem antes do E9 | P: duas linhas de comentário |
| C | Compromisso e revelação já agora | Sim, é o desenho certo | G, e precisa de alguém para receber o compromisso antes do sorteio: é o próprio E9 |

### O que muda (opção B)

- **[MODIFY] `crates/nucleo_bolas/src/semente.rs`**, doc do módulo: a frase passa a dizer o que vale hoje (a mesma mistura em todo alvo; o registro guarda a semente, que reproduz o sorteio, não os insumos) e que verificar a origem é trabalho do E9, com compromisso publicado antes do sorteio.

### Critérios de aceite

1. Nenhum documento ou comentário promete verificar a origem da semente antes do E9 (busca das frases).
2. A doc do módulo diz o que o registro prova (a semente reproduz o sorteio) e o que não prova (de onde ela veio).
3. Gates `tipos` e `lint` verdes.

### Discordância e riscos

- **O que eu faria diferente:** não faria o que o título pede agora. A gravação local dos insumos daria aparência de prova sem ser prova, e o E9 troca a origem da semente pelo compromisso no servidor de qualquer jeito.
- **O título:** com B, "guarda os insumos" deixa de descrever a entrega. Renomeio a tarefa, ou, se o mantenedor preferir, cancelo esta e faço a correção junto da TASK-DOC-009, que também mexe na documentação da semente.

### Proporcionalidade

O título pedia campo novo no registro e conferência no `--reproduzir` (M); proponho corrigir as duas linhas que prometem a verificação (P), porque a verificação de verdade só existe com compromisso prévio, no E9.

### Decisões, reuso e avaliação

- **DIR-ADR-008-01:** só comentário no núcleo.
- **Reuso:** o planejamento do E9 (`2026-12-05--sorteio-online-justo-verificavel.md`) já prevê compromisso e revelação.
- **Avaliação:** planejamento P, moderada (decisão de produto e de modelo de ameaça); execução P, baixa.
- **Validação:** busca das frases e gates `tipos` e `lint`.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção B**, aprovada pelo mantenedor: a doc do módulo `semente` deixa de prometer a verificação da origem e diz por que gravar os insumos não bastaria (escolha por tentativa) e o que bastaria (compromisso e revelação, E9).
- **Tarefa renomeada** por decisão do mantenedor: de "Registro do sorteio guarda os insumos da semente para verificar a origem dela" para "Documentação da semente não promete verificar a origem dela antes do E9". O ID e o tipo (RF, ligado ao RF-7) ficaram; não existe comando de renomear no mentor, então o título foi trocado no JSON e as vistas regeneradas com `mentor gerar`.

## O que nao foi feito, e por que
- Gravar os insumos no registro (A) e compromisso e revelação (C): descartados no Portão 1. A verificação da origem fica para o E9.

## Testes de descoberta
Nenhum.

## Aprendizados
- Registrar os insumos de um sorteio depois do fato não prova a origem da semente: sem compromisso prévio, quem gera os insumos pode tentar até achar o resultado que quer.

## Roteiro Sugerido de Validacao Manual (Usuario)
Nada a testar no app: só a documentação do módulo semente muda.

## Desfecho e Validacao Real

Entregue: a doc do módulo `crates/nucleo_bolas/src/semente.rs` diz que o registro prova que a semente reproduz o sorteio, não de onde ela veio, e que verificar a origem exige compromisso antes do sorteio (E9). A busca pelas frases de promessa não acha mais nada fora de rascunhos, tarefas e revisões.

Gates `tipos` e `lint` aprovados; `testes`, `build` e `determinismo` não rodados, porque só comentário mudou. Revisão de task registrada sem achados.

Validação manual: não se aplica (só documentação).

```json mentor:memoria
{
  "resultado": "A doc do modulo semente nao promete mais verificar a origem da semente; diz que o registro so prova a reproducao e que a origem fica para o compromisso e revelacao do E9.",
  "aprendizados": [
    "Insumos gravados depois do sorteio nao provam a origem da semente (escolha por tentativa); so compromisso previo prova"
  ],
  "limites_conhecidos": [
    "O registro continua sem os insumos da semente ate o E9"
  ]
}
```
