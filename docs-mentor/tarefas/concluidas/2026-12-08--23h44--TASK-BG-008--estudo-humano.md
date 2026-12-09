# TASK-BG-008 · Instante do Espaco nao muda o sorteio: globo parado nos tubos ate o inicio, com liga e desliga na config do ciclo

## Contexto e diagnóstico

`cargo run --release -- --sorteio --semente 2026`, rodado duas vezes, dava números diferentes no primeiro sorteio, embora a ficha do sorteio prometa "Replay exato" (`docs/DOC IMPLEMENTADO - SINTEZE/2 — Sinteze Detalhada por Modalidade/10 - Bola de Sorteio/Como funciona o sorteio e a aleatoriedade.md`, linha 76). O diagnóstico usou uma cópia do núcleo tirada do `HEAD` (`git archive`), compilada fora do repositório e conferida contra o benchmark do mantenedor (`[31, 24, 51, 40, 41, 56]`, idêntico). Ele achou três mecanismos, e qualquer um sozinho muda os 6 números:

1. **Instante do Espaço (esta tarefa).** As bolas nunca ficam paradas bit a bit nos tubos: de 1 s a 30 s, uma bola chega a 1,7 cm/s e outra anda 2,6 mm. Com o Espaço depois da espera inicial de 1 s, a largada acontece no tick do Espaço. Com semente 2026 e João Pessoa, o tick 300 deu `10 22 23 36 32 04` nas duas vezes; o tick 301 (+4,2 ms) deu `40 11 50 36 15 21`; o 302, `42 06 57 50 60 21`; o Espaço aos 5 s, `17 40 59 33 18 22`.
2. **Semente que depende do histórico** (Tarefa B). Cada leitura de clima ou troca de cidade com o globo em `Loading` o remonta com `alocar_semente`, que soma 1009 (`src/sorteio/mod.rs:482-509`).
3. **Cidade e clima exatos** (Tarefa B). A cidade de abertura é sorteada, e 0,04 °C ou 0,3 hPa, invisíveis no HUD, mudam o sorteio.

Achado relacionado, fora desta tarefa: o app avança a física com `Duration(1/240)/4` = 0,00104166675 s, e o núcleo com `passo_s()` = 1/960 = 0,00104166667 s (item D, tarefa própria do E1 se o mantenedor aprovar).

O relatório completo do diagnóstico e dos planos (revisões 1 e 2) ficou nas notas da sessão de origem: `/home/thiagorod/.config/Claude/side-session-notes/local_2a649fa4-a3a2-494c-97cc-aabae5795d21/replay-semente--diagnostico-e-plano.md`.

## Plano técnico (Portão 1, revisão 2, aprovado em 08/12/2026)

**Decisão do mantenedor:** "tick fica irrelevante (mas mantenha possivel de religa-lo se quiser falsimente com true/false)". Revisão 2 aprovada: "Aprovo a revisão 2".

**Regra.** Com o booleano ligado, o globo fica parado nos tubos, assentado, no subpasso anterior à largada automática, até o comando. O primeiro subpasso depois do Espaço é exatamente o da largada automática, e o instante do Espaço deixa de importar. Com o booleano desligado, vale o comportamento de antes.

**Por que "no subpasso anterior".** Se o globo parasse só depois de passar do limite, a largada manual sairia um subpasso depois da automática, com uma integração a mais das travas fechadas. O resultado seria canônico, mas diferente do benchmark e do digest. Parando antes, a largada manual é bit a bit a automática. Por isso a condição repete a aritmética do `passo` do ciclo: `(tempo + dt) - inicio_do_estado >= espera_inicial_s`, com as mesmas operações na mesma ordem.

**O que para.** Enquanto espera, `Globe::passo` retorna sem chamar o ciclo, sem `scene.step` e sem somar o tempo do globo. Somar o tempo do ciclo também mudaria os bits: `no_estado` subtrai tempos absolutos, e outro valor absoluto pode arredondar diferente e mover o fim de uma fase em um subpasso.

**Onde fica o booleano (alternativas):**

| Lugar | Prós | Contras |
|---|---|---|
| **Campo no `ciclo` do `assets/sorteio/globo_stresa.json` (`CicloConfig`)** (escolhido) | O ciclo decide a largada. O valor vai com a configuração do globo, entra no identificador da configuração do registro (Tarefa B) e vale igual no app, na web e no servidor. O teste só troca o valor na config. | O JSON é embutido (`include_str`): trocar exige recompilar. |
| Opção de linha de comando no app | Liga e desliga sem recompilar. | Só no app; teria de atravessar até o núcleo; a web não veria. |
| Constante no código | Simples. | Recompila do mesmo jeito; fica escondida e fora do identificador da configuração. |
| Parâmetro dos construtores `Globe::novo_sorteio*` | Explícito. | Muda quatro construtores e todos os chamadores. |

Uma opção de linha de comando que sobrescreva o campo no app fica como acréscimo, se o mantenedor quiser trocar sem recompilar.

**O que muda:**
- `[MODIFY] crates/nucleo_bolas/src/sorteio.rs`
  - Campo `congelar_carga_ate_o_inicio` em `CicloConfig`, com `#[serde(default)]` verdadeiro.
  - `pub fn aguardando_inicio_na_carga(&self, dt: f64) -> bool`, falso com o campo desligado.
  - O `config()` dos testes ganha o campo.
  - Teste `congelamento_ligado_por_padrao`.
- `[MODIFY] crates/nucleo_bolas/src/globe.rs`
  - `Globe::passo` retorna cedo enquanto `aguardando_inicio_na_carga(dt)`.
  - Doc-comentário atualizado.
  - Testes `inicio_tardio_igual_ao_automatico` e `sem_congelamento_o_instante_conta`.
- `[MODIFY] assets/sorteio/globo_stresa.json`: `"congelar_carga_ate_o_inicio": true` no `ciclo`, e o `origem` do ciclo diz o que o valor faz e que, desligado, o resultado volta a depender do instante do Espaço.

**Testes (escritos antes; o gate de testes visto vermelho):**
1. `inicio_tardio_igual_ao_automatico` (regra ligada): mesma semente; largada automática contra Espaço no subpasso do limite, em +1 tick, em +301 ticks e em +1200 ticks. Os `bits()` das bolas, o tempo do globo e do ciclo e o estado do ciclo devem ser iguais alguns segundos depois da largada. Sem a mudança, falha: no diagnóstico, os ticks 300 e 301 divergem.
2. `sem_congelamento_o_instante_conta` (regra desligada): Espaço em +301 ticks contra +302 ticks dá `bits()` diferentes. Documenta o comportamento antigo e prova que o desligamento funciona de verdade.
3. `congelamento_ligado_por_padrao`: um `ciclo` sem o campo lê `true`.
4. `digest_de_referencia_de_8_sorteios` e `sorteio_determinismo_bit_a_bit_por_semente` passam sem mexer nos valores: a largada automática nunca passa pelo congelamento.

**Critérios de aceite:** os do `TASK-BG-008.json`, cada um com o seu teste.

**Riscos:**
- Errar a aritmética do limite poria a largada manual um subpasso fora da automática; o teste 1 pega.
- O tempo do globo e o do ciclo param durante a espera; o placar só usa diferenças de tempo (`src/sorteio/placar_tv.rs:1575`).
- Na tela, as bolas nos tubos param de vez depois de 1 s (movimento residual de mm/s). O som de contato em `Loading`, se houver, fica mudo.

**Protótipo (fora do repositório, antes do plano).** Com a regra aplicada à cópia do núcleo:
- semente 2026 com Espaço em 0; 1,25; 1,26; 5 e 16,7 s deu sempre `33 30 06 02 24 09`, igual à largada automática de antes;
- semente 3035 com Espaço em 0 e 3,24 s deu `25 47 16 40 03 01`;
- o benchmark continuou `[31, 24, 51, 40, 41, 56]`.

**Sequência.** A Tarefa B (registro de cada sorteio e modo `--reproduzir`, app) vem depois desta e grava o valor do booleano no registro.

## Decisoes tomadas
- **O booleano mora no `ciclo` do `globo_stresa.json`** (`CicloConfig.congelar_carga_ate_o_inicio`), com `#[serde(default)]` verdadeiro. O ciclo é quem decide a largada; o valor vai com a configuração do globo e vale igual em app, web e servidor. Trocar exige recompilar, porque o JSON é embutido; uma opção de linha de comando que o sobrescreva fica como acréscimo, se o mantenedor pedir.
- **O globo para no subpasso anterior à largada automática, não depois do limite.** Parar depois daria uma largada canônica, mas um subpasso mais tarde que a automática, e mudaria o digest de referência. A condição repete a aritmética de `CicloSorteio::passo` (`(tempo + dt) - inicio_do_estado`), com as mesmas operações na mesma ordem.
- **Enquanto espera, nada avança:** nem o ciclo, nem a cena, nem o tempo do globo. Avançar só o tempo do ciclo bastaria para mudar bits: `no_estado` subtrai tempos absolutos, e outro valor absoluto pode arredondar diferente e mover o fim de uma fase em um subpasso. O teste compara também os dois relógios.
- **TDD:** o campo entrou primeiro, sem comportamento, junto com os três testes; o gate de testes foi visto vermelho (só `inicio_tardio_igual_ao_automatico`, Espaço 4 subpassos depois da largada automática) e depois verde.

## O que nao foi feito, e por que
- **Registro de cada sorteio e modo `--reproduzir`** (semente, cidade e clima exatos): Tarefa B, aprovada na mesma revisão 2, vem a seguir. Sem ela, duas execuções do app ainda divergem pela semente que avança a cada leitura de clima e pela cidade sorteada.
- **Item D** (passo do app igual ao do núcleo): fora, como tarefa própria do E1 se o mantenedor aprovar.
- **Opção de linha de comando para o booleano:** não pedida; trocar o valor exige editar o JSON e recompilar.
- **Documentação da ficha do sorteio:** a linha 76 ("Replay exato") e a ficha do modo são reescritas na Tarefa B, que define o que é replay no app; esta tarefa documenta a regra no `origem` do `ciclo` do JSON e no código.

## Testes de descoberta
Nenhuma borda nova apareceu na implementação: o protótipo do diagnóstico já tinha mostrado onde o limite cai. O teste da regra desligada (`sem_congelamento_o_instante_conta`) nasceu para provar que o booleano desliga de verdade, não de uma descoberta.

## Aprendizados
- **Repouso não é estado fixo.** As 60 bolas nos tubos nunca param bit a bit (`allow_sleep` desligado em `Loading`): de 1 s a 30 s, uma chega a 1,7 cm/s e outra anda 2,6 mm. Num sistema caótico, qualquer espera que integra física vira entrada do resultado.
- **Para que um atraso não mude nada, o estado inteiro tem de parar, relógios incluídos.** Tempo absoluto em ponto flutuante entra nas comparações de fase.
- **Para medir o efeito de uma hipótese no sorteio sem tocar o repositório:** `git archive HEAD crates/nucleo_bolas assets/sorteio/globo_stresa.json` numa pasta temporária, mais um binário que dependa dela por caminho. Compila em segundos e reproduz o benchmark do app bit a bit (o perfil release não usa `target-cpu`).

## Roteiro Sugerido de Validacao Manual (Usuario)
O que já dá para ver no app (a comparação entre execuções completa só chega com a Tarefa B, porque a cidade e a semente ainda variam):

```bash
cargo run --release -- --sorteio --info
```

1. Na abertura, olhe as bolas nos tubos: depois de cerca de 1 s elas ficam paradas (antes havia um tremor de mm, quase invisível).
2. Espere alguns segundos e aperte Espaço: as travas abrem e o sorteio corre normal até 6/6, com placar, TV e câmera da catraca como antes.
3. Com `[R]` e Espaço de novo, o segundo sorteio também corre normal.
4. Opcional: troque `"congelar_carga_ate_o_inicio": true` por `false` em `assets/sorteio/globo_stresa.json`, recompile e confira que o app abre e sorteia como antes da tarefa; volte para `true`.

## Desfecho e Validacao Real
**Comportamento observado (testes automatizados, 08/12/2026):**
- Com a regra ligada, o Espaço no subpasso da largada automática e 1, 301 e 1200 ticks depois dá o mesmo estado da largada automática, 2 s depois da largada: bits das 60 bolas, tempo do globo, tempo do ciclo e fase. Cada globo larga exatamente no subpasso do Espaço.
- Com a regra desligada, Espaço em 301 ou 302 ticks dá estados diferentes (comportamento antigo).
- O `digest_de_referencia_de_8_sorteios` do E1 e o `sorteio_determinismo_bit_a_bit_por_semente` passaram sem mudar valor: a largada automática não passa pelo congelamento.

**Gates (comandos declarados, rodados por `task gate`/`task gates`):**
- testes: visto **vermelho** às 23:21, antes da regra existir (saída 101; só `inicio_tardio_igual_ao_automatico` falhou, com o Espaço 4 subpassos depois da largada automática), e **verde** às 23:27 (núcleo 110 ok, app 151 ok).
- tipos (inclui `cargo check -p nucleo_bolas --target wasm32-unknown-unknown`), lint (`clippy -D warnings`) e build: APROVADO às 23:25-23:27, já com a correção da revisão.

**Revisão de task:** 2 achados.
- Recomendação: os testes não conferiam o subpasso da largada manual. Corrigido com `assert_eq!` nos dois testes, e os gates rodaram de novo.
- Observação: a conta do limite fica em dois lugares. Descartada, porque o teste de bits pega qualquer descompasso.

**Armadilhas:**
- O gate de testes roda a suíte inteira (núcleo e app, cerca de 70-115 s): rodar dentro do `systemd-run` com `MemoryMax=8G`.
- Durante um gate em segundo plano, não editar código rastreado: a evidência fica presa à árvore em que o comando rodou.

**Validação manual:** pendente do mantenedor, pelo roteiro acima. A tarefa muda a física do passo do globo (algoritmo); o efeito visível é só as bolas paradas nos tubos depois de 1 s. A repetição entre execuções só fica verificável no app com a Tarefa B.
