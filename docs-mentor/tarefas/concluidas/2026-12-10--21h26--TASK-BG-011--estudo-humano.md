# TASK-BG-011 · Registro do --reproduzir recusa ambiente NaN ou infinito

<!-- mentor:plano:inicio -->
## Plano (Portão 1)

**Origem:** RG-002-A01 (`docs-mentor/arquitetura/revisoes-gerais/RG-002.md`). Cerimônia Standard, perfil compacto: correção localizada, com causa e solução demonstradas.

### Problema

O registro do sorteio guarda os 9 valores do ambiente pelos bits (`F64Exato`). Na leitura, `F64Exato::deserialize` aceita quaisquer 16 dígitos hexadecimais, inclusive NaN (`7ff8000000000000`), +∞ (`7ff0000000000000`) e −∞ (`fff0000000000000`). `ler_texto` valida o formato, a quantidade de globos e o passo, mas não o ambiente. Os limites de `crates/nucleo_bolas/src/ambiente.rs` usam `f64::clamp`, que devolve NaN quando recebe NaN, e a densidade, a viscosidade e o fator de restituição viram NaN. O sorteio do `--reproduzir` vira NaN sem nenhuma mensagem.

É a ameaça mapeada em `contexto.seguranca.ameacas_mapeadas` ("injeção de valores inválidos (NaN / infinito) nos cálculos de passo temporal"). O único caminho de NaN para a física hoje é esse arquivo: o Open-Meteo e a reserva offline chegam por JSON, que não representa NaN.

**Nome canônico:** validação de entrada na fronteira ("parse, don't validate"); NaN se propaga por toda conta IEEE 754 em que entra.

### O que muda

- **[MODIFY] `src/sorteio/registro.rs`**
  - Função privada que percorre os 9 campos de `AmbienteGravado` com o nome de cada um e devolve o primeiro que não é finito (`!f64::is_finite`).
  - `ler_texto` chama essa função depois da checagem do passo e recusa com `registro com ambiente inválido: <campo> não é finito (bits <hex>)`.
  - Teste novo `leitura_recusa_ambiente_nao_finito`: para cada um dos 9 campos e para NaN, +∞ e −∞, troca os bits num registro válido e confere que a leitura falha e que a mensagem nomeia o campo. São 27 casos num laço.

Nada muda em `abrir_reproducao` (`src/sorteio/mod.rs`): ela já imprime o erro de `registro::ler` e encerra com código 2, antes de abrir a janela.

### Critérios de aceite

1. Registro com qualquer um dos 9 valores do ambiente NaN, +∞ ou −∞ é recusado na leitura, e a mensagem nomeia o campo. Teste: `registro.rs > leitura_recusa_ambiente_nao_finito`.
2. Registro válido continua lido bit a bit, inclusive zero negativo e subnormal. Teste: `registro.rs > ida_e_volta_preserva_os_bits` (já existe).
3. `--reproduzir` com o registro recusado encerra com a mensagem e código 2, sem abrir a janela. Caminho que já existe; conferido no roteiro manual.
4. Gates `testes`, `tipos` e `lint` verdes.

### Alternativas consideradas

| Prática | Pegaria o caso? | Custo |
|---|---|---|
| **Validar na fronteira (escolhida):** o leitor do arquivo recusa o que não é válido, e o resto do app só recebe registro bom | Sim. É o único caminho de NaN hoje | Uma função e um teste em `registro.rs` |
| **Saneamento no núcleo:** `calcular_parametros_ambientais` troca valor não finito por padrão, ou `AmbienteLocal` passa a ter construtor validado | Sim, mas a troca é silenciosa: a reprodução rodaria com outro ambiente e terminaria em "diverge", escondendo a causa. O construtor validado é o mais forte, mas muda a API pública do núcleo | Mexe no núcleo (gate `determinismo`, cerca de 100 s) e em todo ponto que monta `AmbienteLocal`; maior que o problema |

### Discordância

- **O que eu faria diferente:** nada para este escopo. A defesa no núcleo só faz sentido quando a web (E9) receber registros de terceiros, e então o lugar certo é o leitor de registro da web, não um saneamento silencioso na física.
- **O que me preocupa:** a checagem é só de finitude, não de plausibilidade. Um registro editado com 500 °C continua aceito, e o núcleo limita o valor. É intencional: reproduzir exatamente o que foi gravado.
- **O que existe pronto:** `f64::is_finite` da std. O `serde` não tem atributo pronto para recusar NaN num tipo customizado; nenhuma biblioteca justificaria dependência nova.

### Impacto, riscos e dependências

- **Impacto:** só a leitura do registro no app. Gravação, formato do arquivo, núcleo e física não mudam.
- **Risco:** registro válido antigo ser recusado. Não ocorre: o app nunca grava ambiente não finito.
- **Dependências novas:** nenhuma.

### Proporcionalidade

Pediram que o `--reproduzir` recuse ambiente NaN ou infinito; proponho uma checagem de finitude dos 9 campos em `ler_texto`, ao lado da checagem de passo que já existe, mais um teste. É do tamanho do pedido porque não cria tipo, módulo nem dependência e não toca o núcleo.

### Decisões aplicáveis

- **DIR-ADR-008-01** (núcleo sem plataforma): cumprida. A leitura do arquivo e a validação ficam no app.
- **DIR-ADR-008-02** (transcendentais pela libm): não se aplica.

### Reuso e habilidades

- **Existente:** `registro::ler_texto` e a recusa do passo inválido (mesmo padrão de mensagem); `AmbienteGravado` com os campos nomeados; `abrir_reproducao`, que já encerra com código 2; `docs-mentor/padroes-de-stack/rust.md`.
- **Novo:** uma função privada em `registro.rs`, junto do único leitor.
- **Habilidades:** `planejamento` (planejamento individual); `test-design` na execução, para o teste falhar hoje e passar depois.

### Validação

- **Automatizada:** o teste novo roda vermelho antes da correção (`task gate TASK-BG-011 testes --esperando-vermelho`) e verde depois; depois, os gates `tipos`, `lint` e `testes`. O gate `determinismo` não se aplica: o núcleo não muda.
- **Manual (sugerida, sem bloqueio em protótipo):** ver roteiro abaixo.

### Avaliação

| | Tamanho | Complexidade | Dimensão dominante | Modelo | Effort |
|---|---|---|---|---|---|
| Planejamento | P | Baixa | validação discriminatória | econômico | baixo |
| Execução | P | Baixa | validação discriminatória | econômico | baixo |

O cuidado está no teste: cobrir os 9 campos e os três valores não finitos, e falhar antes da correção.
<!-- mentor:plano:fim -->

## Decisoes tomadas
- **Ramo próprio:** a tarefa foi iniciada na `main` e movida para `task/TASK-BG-011` antes de qualquer código, por pedido do mantenedor (código só em ramo de tarefa; `main` direto só para documentação). O `commit_base` (`df114ef`) não mudou. O registro de posse do mentor guarda `ramo: main`, gravado no `iniciar`; é informativo e ficou como está.
- **Validar na fronteira, não no núcleo:** a recusa fica em `registro::ler_texto`, ao lado da do passo. O núcleo não muda (DIR-ADR-008-01), e a reprodução nunca roda com um ambiente trocado em silêncio.
- **Só finitude:** valor fora da faixa física continua aceito, para reproduzir exatamente o que foi gravado; o núcleo já limita.
- **Mensagem com campo e bits:** `registro com ambiente inválido: <campo> não é finito (bits <hex>)`, para o operador achar o valor no arquivo.

## O que nao foi feito, e por que
- Defesa em profundidade no núcleo (`calcular_parametros_ambientais` ou construtor validado de `AmbienteLocal`): descartada no Portão 1; trocaria o valor em silêncio e mudaria a API pública do núcleo.
- Documento `Como funciona o sorteio e a aleatoriedade.md`: não cita a nova recusa. Ele não fica errado (lista o que é recusado como exemplo), e o mesmo documento tem duas tarefas abertas (TASK-DOC-008 e TASK-DOC-009), que podem incluir uma linha.

- **Defeito achado na validação manual, fora do escopo:** com `--iniciar`, o sorteio larga no primeiro tick sem esperar o clima. `run()` (`src/sorteio/mod.rs`) chama `iniciar_todos_globos()` na montagem do estado, quando `clima_pronto` ainda vale `true` (valor inicial de `sem_globos`); só o primeiro quadro o sincroniza com a localidade. O registro gerado mostra `leitura.origem: "Carregando"` e `inicio_no_tick: 0`. O Espaço respeita a espera de até 5 s (TASK-RF-049). Encaminhado para a TASK-BG-013.
- **Reprodução com a regra da largada ligada espera o Espaço:** comportamento esperado, não defeito. O selo "Reproduzindo · consultando..." reproduz fielmente a leitura do sorteio original afetado pelo defeito acima.

## Testes de descoberta
Nenhuma borda nova. O teste cobre 27 casos (9 campos × NaN, +∞, −∞); zero negativo e subnormal já eram cobertos por `ida_e_volta_preserva_os_bits` e continuam aceitos.

## Aprendizados
- `f64::clamp` devolve NaN quando recebe NaN, e `f64::max`/`min` devolvem o outro operando: num núcleo que limita entradas com `clamp`, o limite não protege contra NaN. Validar finitude onde o número entra.
- O `task gates` roda os 5 gates declarados, inclusive `determinismo` (cerca de 100 s), mesmo quando o núcleo não muda.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. Rodar um sorteio normal até o fim para gerar `telemetry/sorteios/ultimo.json`:
   `cargo run --release -- --sorteio --iniciar`
2. Copiar o registro e trocar os `bits` de `ambiente.temperatura_c` por `7ff8000000000000` (NaN).
3. `cargo run --release -- --sorteio --reproduzir <copia.json>`: deve imprimir `--reproduzir: registro com ambiente inválido: temperatura_c não é finito (bits 7ff8000000000000)` e sair sem abrir a janela.
4. `cargo run --release -- --sorteio --reproduzir`: o registro original continua reproduzindo e conferindo.

## Desfecho e Validacao Real

Comportamento entregue: `--reproduzir` recusa registro com qualquer valor de ambiente NaN ou infinito, com a mensagem que nomeia o campo e os bits; `abrir_reproducao` imprime o erro e sai com código 2, antes da janela. Registro válido segue igual.

Gates (`task gate`/`task gates`, evidência em `docs-mentor/.evidencias/logs/`):
- `testes` vermelho antes da correção: só `leitura_recusa_ambiente_nao_finito` falhou (165 + 111 passaram);
- depois: `tipos` ok (14 s), `lint` ok (conferiu `sala_bolas`), `testes` ok (111 + 166 passaram, 7 ignorados), `build` ok, `determinismo` ok (10 de 10 casos).

Revisão de task registrada sem achados.

Validação manual: dispensada pelo mantenedor no Portão 2 (protótipo pessoal). Conferido por execução: `--reproduzir` com `temperatura_c` em NaN (cópia do `ultimo.json` que o mantenedor editou) imprimiu `registro com ambiente inválido: temperatura_c não é finito (bits 7ff8000000000000)` e saiu com código 2 sem abrir a janela. O mantenedor abriu a reprodução do registro válido; ela esperou o Espaço, como a regra da largada ligada manda. Armadilha do roteiro: `<copia.json>` escrito literalmente no bash vira redirecionamento; o roteiro precisa dar o caminho real.

```json mentor:memoria
{
  "resultado": "registro::ler_texto recusa ambiente com NaN ou infinito em qualquer dos 9 campos, nomeando o campo e os bits; o --reproduzir encerra com codigo 2 sem abrir a janela",
  "aprendizados": [
    "f64::clamp propaga NaN: limites com clamp no nucleo nao protegem contra NaN; validar finitude na fronteira de entrada",
    "task gates roda os 5 gates declarados, inclusive determinismo (~100 s), mesmo sem mudanca no nucleo"
  ],
  "limites_conhecidos": [
    "So finitude e validada; valor implausivel mas finito continua aceito de proposito, e o nucleo limita",
    "O nucleo continua sem defesa propria contra NaN; um leitor de registro futuro (web, E9) precisa repetir a checagem"
  ]
}
```
