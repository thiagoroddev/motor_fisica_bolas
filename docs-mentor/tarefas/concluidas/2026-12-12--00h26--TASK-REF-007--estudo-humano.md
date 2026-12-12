# TASK-REF-007 · Gravação atômica do registro do sorteio e do ultimo.json

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A05 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto. Mexe em `.rs`: ramo `task/TASK-REF-007`.

### Problema

`registro::gravar` (`src/sorteio/registro.rs`) escreve o arquivo da rodada e o `ultimo.json` direto com `std::fs::write`. Um fechamento no meio da escrita deixa o JSON truncado. O dano é contido (o `--reproduzir` recusa o arquivo com mensagem, e a rodada se regrava no fim do globo), mas o `ultimo.json` é justamente o arquivo que o `--reproduzir` sem argumento abre.

**Nome canônico:** escrita atômica de arquivo (temporário + `rename`). O projeto já usa o padrão em `rig.rs::save_arsenal`.

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Temporário na mesma pasta, com o pid no nome, e `rename` | Sim para fechamento do processo. O pid evita que duas janelas do sorteio misturem o temporário do `ultimo.json` | Função privada de 4 linhas e um teste ampliado |
| B | A, mais `sync_all` do arquivo e da pasta | Também para queda de energia | Chamada de disco síncrona a cada largada e fim de globo, no `Update`; desproporcional para um registro que se regrava |
| C | Crate `tempfile` ou `atomicwrites` | Sim | Dependência nova para quatro linhas |
| D | Copiar o `save_arsenal` como está (`with_extension("tmp")`) | Sim para a rodada | Duas janelas abertas usariam o mesmo `ultimo.tmp` |

### O que muda (opção A)

- **[MODIFY] `src/sorteio/registro.rs`**: função privada `escrever_atomico(caminho, texto)`. Grava em `<nome>.<pid>.tmp` na mesma pasta e faz `rename` para o nome final. `gravar` usa a função nas duas escritas.
- **[MODIFY] `src/sorteio/registro.rs` (testes)**: `grava_no_disco_e_le_de_volta` grava duas vezes (a segunda substitui o `ultimo.json` existente) e confere que a pasta não guarda nenhum `.tmp`.

### Critérios de aceite

1. O nome final só passa a apontar para o texto completo (`rename` na mesma pasta). Garantia do sistema de arquivos, sem injeção de falha; registrada na doc da função.
2. Gravar de novo substitui o `ultimo.json` e lê de volta o registro novo.
3. Depois de gravar, a pasta não guarda temporário.
4. Gates `tipos`, `lint` e `testes` verdes.

### Discordância e riscos

- Se o processo morrer entre a escrita e o `rename`, sobra um `.tmp` na pasta. Ele fica fora do git junto com `telemetry/sorteios/`, e nada lê a pasta por listagem.
- O `save_arsenal` tem o mesmo desenho sem pid, mas o modo biomecânica só abre uma janela por vez. Não mexo nele.

### Proporcionalidade

Pediram gravação atômica do registro e do `ultimo.json`; proponho uma função privada de 4 linhas usada nas duas escritas e um teste ampliado, sem dependência.

### Decisões, reuso e avaliação

- **DIR-ADR-008-01:** a escrita em disco continua no app, fora do núcleo.
- **Reuso:** o padrão de `rig.rs::save_arsenal` e o teste existente de gravação.
- **Avaliação:** P/P, complexidade baixa.
- **Validação:** gates `tipos`, `lint` e `testes`. `build` e `determinismo` ficam de fora: o núcleo não muda, e a mudança é coberta pelos testes do app.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor: `escrever_atomico` grava em `<nome>.<pid>.tmp` na mesma pasta e faz `rename`. O nome do temporário é montado com `OsString::push`, e não com `with_extension`, para manter o `.json` no meio (`ultimo.json.1234.tmp`).
- A doc da função diz o limite: protege do fechamento do processo, não de queda de energia (sem `sync_all`, opção B descartada).

## O que nao foi feito, e por que
- `sync_all` (B), crate `tempfile` (C): descartados no Portão 1.
- `rig.rs::save_arsenal` continua com `with_extension("tmp")` sem pid: só uma janela da biomecânica por vez.

## Testes de descoberta
Nenhum. O teste ampliado é de caracterização: passaria também com a escrita direta, porque a atomicidade em si vem do `rename` e não foi testada com falha injetada (decidido no Portão 1).

## Aprendizados
- Temporário de escrita atômica precisa ficar na mesma pasta do destino: `rename` entre sistemas de arquivos falha (ou vira cópia).

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Rodar um sorteio: `cargo run --release -- --sorteio`, apertar Espaço e esperar o fim.
2. Conferir que `telemetry/sorteios/` tem o arquivo da rodada e o `ultimo.json`, sem `.tmp`.
3. Reproduzir: `cargo run --release -- --sorteio --reproduzir`; o resultado deve conferir.

## Desfecho e Validacao Real

Entregue: o arquivo da rodada e o `ultimo.json` passam por `escrever_atomico` (temporário com pid na mesma pasta + `rename`). `grava_no_disco_e_le_de_volta` agora grava duas rodadas, confere que o `ultimo.json` existente foi substituído pela segunda e que a pasta ficou só com os três `.json`, sem temporário.

Gates `tipos`, `lint` e `testes` aprovados. `build` e `determinismo` não rodados, por decisão do Portão 1 (núcleo intocado). Revisão de task registrada sem achados.

Validação manual: dispensada pelo mantenedor no Portão 2 (protótipo pessoal). O roteiro acima fica como referência.

```json mentor:memoria
{
  "resultado": "O registro do sorteio e o ultimo.json passam a ser gravados de forma atomica (temporario com pid na mesma pasta + rename); um fechamento no meio da escrita nao deixa mais JSON truncado.",
  "aprendizados": [
    "Temporario de escrita atomica fica na mesma pasta do destino; o pid no nome separa janelas que gravam o mesmo arquivo"
  ],
  "limites_conhecidos": [
    "Sem sync_all: queda de energia ainda pode perder a ultima escrita",
    "Processo morto entre write e rename deixa um .tmp em telemetry/sorteios/"
  ]
}
```
