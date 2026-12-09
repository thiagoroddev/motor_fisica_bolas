# TASK-REF-005 · E1 F4: semente pura no núcleo, mistura BLAKE3 em semente::misturar e coleta no app

Plano de referencia: `docs-mentor/rascunhos/planejamentos/2026-12-06--e1-nucleo-independente.md` (§ F4). Aprovado pelo mantenedor em 08/12/2026 ("ok prossiga. aprovado").

<!-- mentor:plano:inicio -->

## Plano da F4 · Semente pura no núcleo (Standard, P)

### Situação

`src/sorteio/entropia.rs` faz duas coisas:

- **coleta**: 32 bytes do `getrandom`, horário do `SystemTime` e um plano B pelo horário se o sistema operacional recusar os bytes;
- **mistura**: BLAKE3 com o domínio `motor_fisica_bolas::sorteio::v1`, os bytes, o horário, o índice do globo, o contador, país/UF/cidade e os 9 valores do ambiente.

A mistura já é pura (`derivar_semente_de_insumos`), mas mora no app. A DIR-ADR-008-01 diz que a semente vive no núcleo e que o que vem da plataforma entra como argumento.

### O que muda, arquivo por arquivo

| Arquivo | Mudança |
|---|---|
| `src/sorteio/entropia.rs` | **1º passo, antes de mover:** teste de caracterização com insumos fixos (cidade, ambiente e bytes literais), fixando a semente e o hash curto que o código atual produz |
| `crates/nucleo_bolas/src/semente.rs` (novo) | `semente::misturar(&InsumosDaSemente) -> ResultadoSemente`, com a mistura copiada sem mudar um byte nem a ordem. País, UF e cidade entram como `&str` (`Localidade` é do app, com serde e catálogo). Os testes de determinismo e sensibilidade vêm para cá, e o de caracterização também, **com os mesmos valores** |
| `crates/nucleo_bolas/src/lib.rs` | `pub mod semente;` |
| `crates/nucleo_bolas/Cargo.toml` | `blake3 = { version = "1.8", default-features = false }` (já no lock via Bevy, sem download) |
| `src/sorteio/entropia.rs` | fica só a coleta (`getrandom`, horário, plano B), que monta os insumos e chama `misturar`. O teste com `getrandom` real continua aqui |
| `Cargo.toml` do app | sai o `blake3` (só a `entropia.rs` usava) |
| `Cargo.lock` | aresta `nucleo_bolas → blake3` (versão 1.8.7 já presente) |
| ADR-008, plano do E1 e skill gerada | linha da F4 citando a tarefa |

### Critérios de aceite

1. O teste de caracterização escrito contra o código atual dá os mesmos valores depois da mudança: as mesmas sementes para as mesmas entradas.
2. O núcleo não importa `getrandom` nem `SystemTime`.
3. O gate `tipos` compila o núcleo com `blake3` para wasm32 (conferido antes num crate de rascunho: o `blake3` 1.8.7 compila em Rust puro para `wasm32-unknown-unknown`).
4. Os gates `lint`, `testes` e `build` passam.
5. Os 8 digests de referência ficam iguais: o `--semente` da linha de comando não passa pela mistura.

### Alternativas

- **Mover a mistura para o núcleo como função pura (escolhida).** É o padrão *functional core, imperative shell*. Com ela, a web e o servidor recalculam a mesma semente a partir dos mesmos insumos; o BLAKE3 só usa inteiros, então dá o mesmo bit em todo alvo.
- **Deixar no app e o núcleo só receber o `u64`.** Não custa nada agora, mas contradiz a DIR-ADR-008-01, e a verificação pública na web teria de reimplementar a mistura.
- **Trocar BLAKE3 por FNV ou SipHash.** Mais leve, mas muda todas as sementes e perde a imprevisibilidade criptográfica de um sorteio auditável. Descartada.

### Proporcionalidade

Pediram a F4 (P); proponho 1 módulo novo de cerca de 80 linhas, quase todas movidas, e 1 teste de caracterização. É do tamanho da F4 porque nenhum comportamento muda, só o lugar do código.

### Decisões, reuso, habilidades e avaliação

- **Decisões:** DIR-ADR-008-01 (a coleta pela plataforma fica no app). DIR-ADR-008-02 não se aplica: não há transcendental, e os `f64` entram pelos bits (`to_bits`).
- **Reuso:** `AmbienteLocal` (já no núcleo), a constante de domínio, a função pura atual e os testes existentes.
- **Habilidades:** `test-design` (caracterização antes de mover), `consistencia-do-projeto` e o padrão `rust.md`.
- **Avaliação:** complexidade baixa, com o risco no "mesmo byte, mesma ordem", coberto pela caracterização. Perfil geral, effort médio (plano do E1).
- **Validação manual:** curta e consultiva: `cargo run --release -- --sorteio` duas vezes; o hash no HUD muda e o sorteio corre normalmente.

### Varredura do §6 (no planejamento)

- **Segurança (pré-existente, fora do escopo):** se o `getrandom` falhar, o plano B usa só horário, contador e índice, sem aviso; a semente fica previsível em tese. Registrado aqui, não corrigido nesta tarefa.
- Demais itens: nada encontrado.

<!-- mentor:plano:fim -->

## Decisoes tomadas

- **Insumos num struct (`InsumosDaSemente`) com `&str` e `&AmbienteLocal`:** a `Localidade` é do app (serde, catálogo, clima salvo) e não entra no núcleo; oito argumentos soltos estourariam o `too_many_arguments` do clippy.
- **O app mantém uma função privada `derivar_semente_de_insumos`** que só monta os insumos a partir da `Localidade` e chama `misturar`. Assim o teste de caracterização do app continua valendo e prova a ligação (país, UF e cidade nos campos certos), enquanto o do núcleo prova a mistura. Os dois têm os mesmos valores.
- **`blake3` sem `default-features` no núcleo:** o recurso `std` só liga a interface `io::Write` e a comparação em tempo constante da `std`; o hash é o mesmo. No app, o Bevy liga o recurso; no núcleo sozinho (wasm32), fica sem.
- **O teste antigo de determinismo e sensibilidade saiu do app** e voltou no núcleo mais amplo: muda cada um dos seis tipos de insumo e exige semente diferente.

## O que nao foi feito, e por que

- **Aviso quando o plano B (sem `getrandom`) é usado:** problema anterior à tarefa, fora do escopo da F4. Registrado como dívida na revisão.
- **Prefixo de tamanho em país, UF e cidade:** mudaria todas as sementes (domínio v2). Descartado com motivo na revisão.
- **Prova entre x86_64 e wasm32:** é a F5.

## Testes de descoberta

- Ao fixar o primeiro vetor, digitei um dígito errado no valor (`0xf97e…` no lugar de `0xf97d…`), e o próprio teste de caracterização falhou. Isso mostra que ele percebe a diferença de um único dígito.

## Aprendizados

- Teste de caracterização com dois vetores diferentes (UTF-8 com acento e UF vazia) antes de mover código que produz hash: grava contra o código antigo, move e exige os mesmos valores dos dois lados.
- O `blake3` 1.8.7 compila para `wasm32-unknown-unknown` em Rust puro, sem C nem SIMD; o gate `tipos` passou a cobrir isso.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio` duas vezes: o hash curto no HUD deve mudar entre as execuções, e o sorteio corre normalmente.
2. ~~`cargo run --release -- --sorteio --semente 2026` duas vezes, esperando os mesmos números~~: **expectativa errada do roteiro**, escrita sem conferir o caminho do app visual (ver o achado abaixo). A repetição com semente fixa se confere sem tela: `cargo run --release -- --benchmark-sorteio` duas vezes deve dar `[31, 24, 51, 40, 41, 56]`.

## Desfecho e Validacao Real

- **Caracterização:** gravada no app contra a mistura antiga e verde antes de mover (vetor 1: `0xf97d_eaad_eb71_fba9` / `a9fb71ebadea`; vetor 2: `0x60ca_792b_f3a0_5be9` / `e95ba0f32b79`). Os mesmos valores passam no núcleo (`semente::misturar`) e no app depois da mudança.
- **Gates** (`task gate`, dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`):
  - `tipos` APROVADO, e o log mostra o `blake3` compilado para wasm32 junto com o núcleo. Foi rodado de novo porque o `Cargo.lock` mudou durante a primeira execução (a aresta do `blake3` passou do app para o núcleo);
  - `lint` APROVADO;
  - `testes` APROVADO: 107 no núcleo (105 mais os 2 de `semente.rs`, 6 ignorados) e 151 no app (mais a caracterização, menos o teste que foi para o núcleo; 1 ignorado). `digest_de_referencia_de_8_sorteios` sem mudança;
  - `build` APROVADO.
- **Núcleo sem plataforma:** nenhum `getrandom` nem `SystemTime` em `crates/nucleo_bolas/src`.
- **Validação manual (08/12/2026), aprovada pelo mantenedor ("Autorizo", no Portão 2):** ele rodou cada comando duas vezes.
  - `--sorteio` (Belo Horizonte): os sorteios correram normalmente, com números diferentes entre as execuções (`06·17·18·20·40·43` e `09·15·17·22·37·58`), como esperado.
  - `--sorteio --semente 2026` (Petrópolis, mesmo clima exibido): números **diferentes** entre as execuções (`01·12·14·20·22·40` e `02·15·19·41·42·52`). Esse resultado contrariou o passo 2 do roteiro, mas **não vem da F4**: com `--semente`, `alocar_semente` (`src/sorteio/mod.rs`) devolve a semente antes de chamar a mistura, e esse caminho não mudou.
  - Repetição conferida sem tela depois da F4: `--benchmark-sorteio` duas vezes deu `[31, 24, 51, 40, 41, 56]` nas duas, igual ao da F3.
- **Achado (pré-existente, fora do escopo):** a documentação promete "Replay exato" com `--semente` (`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Como funciona o sorteio e a aleatoriedade.md`), e o app visual não cumpre. Mecanismos vistos no código, sem prova de qual atuou:
  - cada leitura de clima que chega com o globo em "bolas nos tubos" recria o globo com a **próxima** semente (`sincronizar_ambiente_local` chama `alocar_semente`: 2026 → 3035 → ...), então a semente usada depende de quantas leituras chegaram antes do início;
  - a cidade é sorteada a cada abertura, e o clima real (valores exatos, não os arredondados do HUD) entra na física.

### Varredura obrigatória (núcleo §6)

1. **Segurança:** o plano B sem `getrandom` gera semente previsível em tese e não avisa. É anterior à tarefa e ficou registrado como dívida na revisão. Fora isso, o `blake3` é a crate oficial, já no lock.
2. Dado pessoal exposto: nada encontrado (a localidade é a cidade escolhida no estúdio, não dado de pessoa).
3. Performance com impacto de usuário: nada; uma chamada de hash por globo.
4. **Requisito contradito pelo código (pré-existente):** o "Replay exato" com `--semente` documentado não vale no app visual (ver o achado no desfecho). Não é desta tarefa; proposto como tarefa própria.
5. Gate que existe e não checa nada: nada; a caracterização foi vista falhar com um dígito errado.

```json mentor:memoria
{
  "resultado": "Mistura BLAKE3 da semente movida para o núcleo como semente::misturar (pura, blake3 sem std por padrão); app só coleta getrandom e horário; caracterização com dois vetores prova as mesmas sementes; blake3 compila para wasm32; digests sem mudança.",
  "aprendizados": [
    "Antes de mover código que produz hash, gravar caracterização com vetores literais contra o código antigo e exigir os mesmos valores dos dois lados.",
    "blake3 1.8.7 compila para wasm32-unknown-unknown em Rust puro.",
    "Insumos de plataforma entram no núcleo como struct com &str, sem levar tipos do app (serde, catálogo)."
  ],
  "limites_conhecidos": [
    "Plano B sem getrandom gera semente previsível e não avisa (dívida).",
    "Igualdade entre x86_64 e wasm32 ainda não executada: é a F5."
  ]
}
```
