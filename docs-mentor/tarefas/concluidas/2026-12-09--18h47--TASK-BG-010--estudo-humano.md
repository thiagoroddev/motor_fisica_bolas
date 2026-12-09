# TASK-BG-010 · Passo do app igual ao do núcleo no sorteio: subpasso por GlobeConfig::passo_s

Origem: item D do plano do replay (achado registrado na TASK-BG-008, destino dívida) e ADR-008. Aprovado pelo mantenedor em 09/12/2026 ("Aprovado").

<!-- mentor:plano:inicio -->

## Plano do item D · Passo do app igual ao do núcleo (Standard, P)

**O problema.** Hoje, em `avancar_tick` (`src/sorteio/mod.rs`), cada subpasso dura o intervalo do relógio fixo do Bevy dividido por 4. O relógio guarda 1/240 s em nanossegundos inteiros (4.166.667 ns), e o subpasso sai 0,00104166675 s. O núcleo usa `GlobeConfig::passo_s()` = 1/960 s = 0,001041666… s. Isso vale para o benchmark, os testes e o digest, e é o que a web e o servidor vão usar. A diferença está na 8ª casa decimal, mas basta para o globo caótico dar outro sorteio: o desktop nunca bate com a verificação feita pelo núcleo.

Os registros antigos não se perdem: a TASK-BG-009 grava o passo usado, e o `--reproduzir` refaz o sorteio com ele. O motivo para fazer agora é a promessa da ADR-008, o mesmo resultado no desktop e na web.

### O que muda

| Arquivo | Mudança |
|---|---|
| `src/sorteio/mod.rs` | No modo normal, o subpasso passa a ser `config.passo_s()`, sem depender do relógio do Bevy. O parâmetro `dt_base` sai de `avancar_tick`, e `passo_fixo` deixa de ler o intervalo do relógio. O `--reproduzir` continua usando o passo gravado no registro |
| `src/sorteio/mod.rs`, testes | Teste novo, que precisa falhar antes da mudança: com a mesma semente e o mesmo ambiente, o app avança N ticks e um `Globe` do núcleo avança 4N vezes com `passo_s()`; os bits das bolas e dos rotores têm de ser iguais. Mais dois: um registro novo grava 1/960 s; um registro com o passo antigo continua avançando com o passo gravado |
| ADR-008 | Nas consequências: o app avança o globo com o passo do núcleo |
| Ficha "Como funciona o sorteio e a aleatoriedade" | Uma linha sobre o passo, se ela tratar do assunto |
| Dívida registrada na TASK-BG-008 | Marcada como resolvida |

### Critérios de aceite

1. O teste de paridade entre app e núcleo falha hoje e passa depois.
2. Um registro gravado antes da mudança continua sendo reproduzido igual, porque usa o passo gravado.
3. O digest dos 8 sorteios e o benchmark não mudam.
4. Os gates `tipos`, `lint`, `testes` e `build` passam.

**Impacto:** no app visual, os números de cada semente mudam uma vez.

### Alternativas

- **O app usar o passo do núcleo (escolhida):** uma linha, igualdade por construção.
- **O núcleo copiar o passo arredondado do Bevy:** o núcleo dependeria de detalhe da engine que a web e o servidor não têm, e o digest mudaria.
- **Dar ao relógio do Bevy um passo exato:** inviável, 1/240 s não cabe em nanossegundos inteiros.
- **Deixar como está:** a reprodução local funciona, mas o desktop nunca bate com a web.

**Proporcionalidade:** pediram o item D; uma linha de código, um parâmetro removido, três testes e uma nota na ADR.

**Fora do escopo:** a sala principal e os modos falta, desafio e carrinho têm o mesmo arredondamento, mas lá não há verificação entre plataformas.

**Decisões:** DIR-ADR-008-01; a DIR-ADR-008-02 não muda. **Reuso:** `bits_do_globo`, `app_passo_fixo`, testes do registro. **Habilidades:** `test-design`, `physics-test-validator`. **Avaliação:** complexidade baixa, perfil geral, effort médio.

**Validação manual (consultiva):** `--reproduzir` sem arquivo reproduz o último sorteio gravado antes da mudança e deve conferir; depois, um sorteio novo com `--sorteio` e outro `--reproduzir`, que também deve conferir.

**Varredura do §6:** nada além do próprio item D (requisito da ADR-008 contradito pelo código).

<!-- mentor:plano:fim -->

## Decisoes tomadas

- **Os subpassos por tick vêm da mesma configuração que dá o passo** (`config.simulacao.subpassos`), como antes; só o tamanho do subpasso deixou de vir do relógio.
- **`passo_fixo` não lê mais o `Time<Fixed>`:** o relógio só decide quando cada tick roda (240 por segundo de relógio virtual, menos na câmera lenta). O comentário da câmera lenta, "todos de 1/240 s", passou a ser verdade.
- **O teste de paridade monta o globo do núcleo com as mesmas entradas do app** (semente, regra da largada, ambiente e modo) e dispara os dois ciclos direto, sem esperar o clima: o teste isola o passo.
- **A "dívida" do item D não tinha registro próprio:** era um achado da TASK-BG-008 com destino dívida, sem item em `docs-mentor/dividas/dividas.json`. A origem desta tarefa ficou como ADR-008, e esta narrativa registra que o achado foi resolvido; a tarefa concluída não foi editada.

## O que nao foi feito, e por que

- **Sala principal e modos falta, desafio e carrinho:** têm o mesmo arredondamento, mas não têm replay nem verificação entre plataformas. Registrado na revisão como observação descartada, com o motivo.

## Testes de descoberta

- Nenhum além dos planejados. O teste de paridade foi visto vermelho no gate (`--esperando-vermelho`, 162 passaram e só ele falhou) antes da mudança.

## Aprendizados

- O `Duration` de `Time::<Fixed>::from_hz(240)` guarda 4.166.667 ns; dividido por 4, dá 0,00104166675 s, diferente de 1/960 s na 8ª casa. Num sistema caótico, o passo da física tem de vir de um número exato da configuração, nunca do relógio da engine.

## Roteiro Sugerido de Validacao Manual (Usuario)

1. `cargo run --release -- --sorteio --reproduzir`: reproduz o último sorteio gravado antes desta mudança (com o passo antigo, que o registro guarda) e deve dizer que confere.
2. `cargo run --release -- --sorteio`: faça um sorteio até o fim e feche.
3. `cargo run --release -- --sorteio --reproduzir` de novo: reproduz esse sorteio novo (já com 1/960 s) e deve conferir.

## Desfecho e Validacao Real

- **Vermelho antes do verde:** `task gate TASK-BG-010 testes --esperando-vermelho` falhou só em `app_e_nucleo_dao_o_mesmo_sorteio` (162 passaram no app, 110 no núcleo). Depois da mudança, o mesmo teste passou.
- **Gates** (dentro de `systemd-run --user --scope -p MemoryMax=8G -p MemorySwapMax=0`, `CARGO_BUILD_JOBS=4`, `RUST_TEST_THREADS=4`): `tipos`, `lint`, `testes` e `build` aprovados. Testes: 110 no núcleo (6 ignorados) e 165 no app (162 mais os 3 novos; 1 ignorado). `digest_de_referencia_de_8_sorteios` e os testes de reprodução seguem verdes sem mudança de valores.
- **Benchmark:** `--benchmark-sorteio` duas vezes deu `[31, 24, 51, 40, 41, 56]` nas duas, igual a antes (o benchmark já usava o passo do núcleo).
- **Registros antigos:** `reproducao_usa_o_passo_gravado` prova que um registro com o passo antigo avança com ele (o tempo do globo depois de um tick tem os bits de 4 × 0,00104166675 s, e o teste confere que esse valor difere do de 4 × 1/960 s).
- **Validação manual:** aprovada pelo mantenedor em 09/12/2026 ("Sim, conferiram"): a reprodução do último registro, gravado com o passo antigo, conferiu; um sorteio novo, já com 1/960 s, também conferiu ao ser reproduzido. A primeira versão do roteiro trazia `--reproduzir` sem `--sorteio`, e o app abriu o modo padrão (futebol): o `--reproduzir` só vale junto do `--sorteio` (`src/main.rs:410`), como a ficha documenta. Erro do roteiro, corrigido.
- **Achado (pré-existente, fora do escopo):** `--reproduzir` sem `--sorteio` é ignorado em silêncio e abre o modo padrão. Sugestão para tarefa própria: o `--reproduzir` implicar o `--sorteio`, ou o app avisar.

### Varredura obrigatória (núcleo §6)

1. Segurança: nada encontrado.
2. Dado pessoal exposto: nada encontrado.
3. Performance com impacto de usuário: nada; a mudança não altera o custo do passo.
4. Requisito contradito pelo código: o próprio item D (ADR-008: o mesmo resultado no desktop e na web), resolvido nesta tarefa. Os outros modos têm o mesmo arredondamento sem requisito de verificação (observação descartada na revisão).
5. Gate que existe e não checa nada: nada; o gate de testes foi visto vermelho com o teste novo.

```json mentor:memoria
{
  "resultado": "O app avança o globo do sorteio com GlobeConfig::passo_s (1/960 s), e não com o Duration do Time<Fixed> ÷ 4 (0,00104166675 s): o sorteio do desktop passa a bater bit a bit com o núcleo; registros antigos reproduzem com o passo gravado; digest e benchmark sem mudança.",
  "aprendizados": [
    "Time::<Fixed>::from_hz(240) guarda 1/240 s arredondado ao nanossegundo; o passo da física de um sistema caótico tem de vir da configuração, não do relógio da engine.",
    "Paridade app x núcleo se testa montando o Globe do núcleo com as mesmas entradas e comparando os bits depois de N ticks."
  ],
  "limites_conhecidos": [
    "Sala principal e modos falta, desafio e carrinho mantêm o passo do relógio (sem verificação entre plataformas).",
    "Igualdade entre x86_64 e wasm32 ainda não executada: é a F5."
  ]
}
```
