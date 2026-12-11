# TASK-BG-013 · Sorteio com --iniciar espera o clima como o Espaço (até 5 s, depois o clima salvo) em vez de largar no primeiro tick

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** achado da validação manual da TASK-BG-011. Cerimônia Standard, perfil compacto.

### Problema

Com `--iniciar`, o sorteio larga no primeiro tick sem esperar o clima. `run()` (`src/sorteio/mod.rs`) chama `iniciar_todos_globos()` logo depois de montar o estado, e `EstadoSorteio::sem_globos` começa com `clima_pronto: true`. Como `pedir_inicio` só espera quando `clima_pronto` é falso, o globo larga na hora com o clima de reserva. O clima real que chega depois fica para o sorteio seguinte, porque `sincronizar_localidade` não aplica clima no meio de um sorteio. O registro do mantenedor mostra `leitura.origem: "Carregando"` e `inicio_no_tick: 0`.

O Espaço não tem o defeito: quando ele é apertado, o primeiro quadro já sincronizou `clima_pronto` com a localidade, e a espera de até 5 s (`ESPERA_MAXIMA_DO_CLIMA_S`, TASK-RF-049) funciona.

**Nome canônico:** inicialização fora de ordem (estado derivado lido antes da primeira sincronização com a fonte).

### Alternativas

| | Prática | Pega o caso? | Custo |
|---|---|---|---|
| **A (recomendada)** | Função `largada_automatica(estado, &localidade)` em `mod.rs`: copia `localidade.clima_pronto()` e pede o início; `run()` a chama | Sim, pela espera que já existe | Função de 3 linhas e um teste, sem precisar da janela do Bevy |
| B | Uma linha solta em `run()` | Sim | `run()` monta o App e não tem teste; o defeito voltaria sem aviso |
| C | `clima_pronto` começa falso em `sem_globos` | Sim | Muda o padrão para todos; vários testes que apertam Espaço sem localidade passariam a esperar |

### O que muda (opção A)

- **[MODIFY] `src/sorteio/mod.rs`**: função `largada_automatica`, e `run()` passa a usá-la no `--iniciar`.
- **[MODIFY] `src/sorteio/mod.rs` (testes)**: `iniciar_espera_o_clima_como_o_espaco`. Com a consulta em andamento, a largada fica pendente e sai pelo limite de 5 s; com o clima pronto, sai na hora. Escrito antes da correção, e precisa falhar primeiro.
- **[MODIFY] ficha `Globo de sorteio.md`**: a frase do `--iniciar` diz que ele espera o clima como o Espaço (DIR-ADR-009-02).

### Critérios de aceite

1. Com `--iniciar` e o clima ainda em consulta, o globo não larga: fica aguardando o clima.
2. Se o clima não chega em 5 s, a largada sai com o clima salvo da cidade.
3. Com o clima já pronto (ou na reprodução), `--iniciar` larga na hora, como antes.
4. Espaço, reprodução e os testes existentes da espera não mudam (gate `testes`).

### Discordância e riscos

- **O que eu faria diferente:** nada.
- **Risco:** `--captura <png> [segundos]` com `--iniciar` conta o tempo desde a abertura. Agora a largada pode atrasar até 5 s, e uma captura curta pode sair antes do sorteio começar. Só o relatório de 01/12 usou essa combinação, numa conferência visual pontual.

### Proporcionalidade

Pediram que o `--iniciar` espere o clima como o Espaço; proponho uma função de 3 linhas que reusa a espera existente, mais um teste, do tamanho do defeito. A função existe para o caminho do `--iniciar` ter teste.

### Decisões, reuso e avaliação

- **DIR-ADR-009-02:** a ficha do modo é atualizada junto. DIR-ADR-008-01 não se aplica (núcleo intocado).
- **Reuso:** `pedir_inicio`, `inicio_pendente`, `avancar_espera_do_clima` e `desistir_da_consulta` (TASK-RF-049); `EstadoLocalidadeSorteio::clima_pronto`.
- **Avaliação:** P/P, complexidade baixa; causa demonstrada.
- **Validação:** teste novo em vermelho e depois verde; gates `tipos`, `lint`, `testes`, `build` e `determinismo`.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Opção A**, aprovada pelo mantenedor: `largada_automatica(estado, &localidade)` copia `clima_pronto` da localidade e pede a largada; `run()` a chama no `--iniciar`. A função existe para o caminho do `--iniciar` ter teste, já que `run()` monta o App.
- O `clima_pronto` padrão de `sem_globos` continua `true`, para os testes que montam o estado sem localidade não passarem a esperar o clima (opção C descartada).

## O que nao foi feito, e por que
- Separar as flags de desenvolvimento (`--captura`, `--foco`, `--colisores`, `--iniciar`, `--semente`) do binário público com uma feature do Cargo: levantado na conversa, fica para quando houver distribuição.
- `--captura` curta com `--iniciar` pode fotografar antes da largada (até 5 s de atraso): aceito; quem usar pede mais segundos.

## Testes de descoberta
Nenhum além do teste do plano. O teste não depende da rede: `iniciar_com_cidade_br_aleatoria` dispara a consulta, mas a origem só sai de `Carregando` em `drenar_clima`, que o teste não chama.

## Aprendizados
- Estado derivado de outro recurso (`clima_pronto` vem da localidade) não pode ser lido antes da primeira sincronização. Tudo o que `run()` faz no estado antes do primeiro quadro precisa receber a fonte de forma explícita.

## Roteiro Sugerido de Validacao Manual (Usuario)
1. Abrir com largada automática:
   `cargo run --release -- --sorteio --iniciar`
2. Logo na abertura, o selo mostra "consultando..." e o placar avisa que aguarda o clima; o globo não larga.
3. Quando o selo muda para o clima da cidade (ou em até 5 s), o sorteio começa.
4. Sem internet, o sorteio começa em 5 s com o clima salvo da cidade.
5. O registro em `telemetry/sorteios/ultimo.json` não deve mais ter `"origem": "Carregando"`.

## Desfecho e Validacao Real

Entregue: o `--iniciar` passa pela mesma espera do clima que o Espaço. `largada_automatica` em `src/sorteio/mod.rs` copia o `clima_pronto` da localidade antes de pedir a largada, e a ficha do modo Globo de sorteio diz isso.

Teste em vermelho registrado antes da correção (log `TASK-BG-013-testes-1796953465938.log`): só `iniciar_espera_o_clima_como_o_espaco` falhou, na asserção "não larga com o clima de reserva"; os outros 166 passaram. Depois da correção, os gates `tipos`, `lint`, `testes`, `build` e `determinismo` foram aprovados. Revisão de task registrada sem achados.

Validação manual: dispensada pelo mantenedor no Portão 2 (protótipo pessoal). A regra está coberta pelo teste novo; o roteiro acima fica como referência.

```json mentor:memoria
{
  "resultado": "O --iniciar do sorteio espera o clima como o Espaco (ate 5 s, depois o clima salvo); antes largava no primeiro tick com o clima de reserva e gravava a leitura como Carregando.",
  "aprendizados": [
    "clima_pronto do EstadoSorteio comeca true e so reflete a localidade depois do primeiro quadro; quem pede largada antes disso precisa copia-lo da localidade (largada_automatica)"
  ],
  "limites_conhecidos": [
    "--captura com poucos segundos junto com --iniciar pode fotografar antes da largada",
    "As flags de desenvolvimento estao no mesmo binario que iria ao publico"
  ]
}
```
