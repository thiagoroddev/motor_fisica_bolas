# TASK-RF-049 · Pílula de local ao vivo/salvo, espera pelo clima antes de soltar as bolas e nada muda durante o sorteio

## Pedido

> "com dados reais ativados, vai usá-lo sempre que disponível, se der problema usa o salvo e aparece no label (...) pra ter consistência, vai ter trava (...) qual é a melhor opção (...) Aprovar as duas"

Combinado com o mantenedor: um rótulo só; a regra é que **nada muda durante um sorteio**; trava de troca de local com saída explícita ("Encerrar sorteio e trocar"), em vez de reiniciar sozinho ou de rótulo por globo.

## Plano aprovado (Portão 1)

- **Selo:** o selo colorido da pílula foi feito na TASK-RF-048; aqui ele passa a ficar cinza também quando só a qualidade do ar falhou.
- **Espera:** `Espaço` com a consulta em andamento não solta as bolas; o placar mostra "Aguardando clima de <cidade>…"; solta quando o clima chega ou depois de 5 s, com o clima salvo.
- **Nada muda durante o sorteio:** resposta de clima que chega no meio do sorteio fica guardada para o próximo.
- **Trava:** escolher local e `Shift+L` são recusados durante o sorteio, com aviso e o botão "Encerrar sorteio e trocar".
- **Arquivos:** `localidade.rs`, `sorteio/mod.rs`, `painel_local.rs`, `placar_tv.rs` e o doc "Como funciona o sorteio".

**Alternativas:** reiniciar sozinho ao trocar (apaga sorteio por clique acidental) e rótulo por globo (mostra a inconsistência em vez de evitá-la; descartado pelo mantenedor).

**Proporcionalidade:** mudanças em 4 arquivos existentes, sem arquivo novo nem dependência.

## Desfecho e Validação Real

### O que foi feito

- **Início pendente** (`EstadoSorteio::pedir_inicio`): com `clima_pronto` falso, o pedido de início fica em `inicio_pendente`; `avancar_espera_do_clima` solta os globos quando o clima chega ou quando passam `ESPERA_MAXIMA_DO_CLIMA_S = 5 s`. Ao desistir, `desistir_da_consulta` passa a origem para o clima salvo (ou padrão), e a pílula fica cinza.
- **`sorteio_em_andamento()`:** algum globo já iniciado e não concluído.
- **`sincronizar_localidade`** (extraída do sistema da pílula): a busca é sempre recebida; o clima (`drenar_clima`) e a renovação dos globos só acontecem fora do sorteio. Resposta tardia fica no canal até o sorteio terminar.
- **Trava no painel:** `escolher_local` guarda a escolha e mostra o aviso "Sorteio em andamento: termine ou encerre para trocar para <cidade>." com o botão **Encerrar sorteio e trocar** (`encerrar_e_trocar` reinicia os globos e aplica a cidade). `Shift+L` durante o sorteio sorteia a cidade e abre o painel já com a trava. Fechar o painel descarta a escolha.
- **Qualidade do ar:** `LeituraAoVivo.ar_ao_vivo`; sem ela, a origem é `AoVivoParcial` e o selo cinza diz `Online parcial (hora)`.
- **Placar:** "AGUARDANDO CLIMA · Consultando o clima de <cidade>" enquanto há início pendente.
- `reiniciar_todos_globos` limpa os inícios pendentes.

### Decisões e armadilhas

- `clima_pronto` começa verdadeiro no construtor (testes e `--iniciar` partem na hora); no app, a primeira sincronização do quadro o põe falso enquanto a consulta corre.
- O início pendente **não** conta como sorteio em andamento: se contasse, a resposta do clima ficaria bloqueada justamente durante a espera por ela, e tudo cairia no limite de 5 s.
- Os testes de canal usam outra cidade do catálogo para a resposta simulada não se misturar com a resposta real da cidade sorteada na abertura (o teste cria o estado de localidade de verdade, que dispara a consulta).

### Evidência TDD

- Os testes foram escritos depois do código nesta tarefa. Dispensa registrada com prova por mutação: com `sorteio_em_andamento()` sempre falso e `pedir_inicio` soltando sem esperar, falham `espaco_espera_o_clima_ou_o_limite`, `clima_atrasado_nao_muda_sorteio_em_andamento` e `troca_de_local_travada_durante_o_sorteio`.
- Verde: 239 passaram, 7 ignorados. Testes novos: os três acima, `qualidade_do_ar_salva_nao_conta_como_ao_vivo` e `desistir_da_consulta_assume_a_reserva_e_aceita_resposta_tardia`.

### Gates

| Gate | Rótulo | Evidência |
|---|---|---|
| tipos | APROVADO | `cargo check`, `docs-mentor/.evidencias/logs/TASK-RF-049-tipos-1796495707885.log` |
| lint | APROVADO | `cargo clippy -- -D warnings`, `docs-mentor/.evidencias/logs/TASK-RF-049-lint-1796495714787.log` |
| testes | APROVADO (vermelho dispensado com mutação) | `cargo test`, `docs-mentor/.evidencias/logs/TASK-RF-049-testes-1796495703173.log` |
| build | APROVADO | `cargo build`, `docs-mentor/.evidencias/logs/TASK-RF-049-build-1796495747642.log` |
| validação manual | APROVADO | mantenedor em 05/12/2026 seguiu o roteiro abaixo e confirmou espera pelo clima, trava de troca de local e o botão Encerrar sorteio e trocar |

### Roteiro de validação manual

1. `cargo run --release -- --sorteio`; aperte `L`, escolha uma cidade ainda não usada e aperte `Espaço` assim que o painel fechar: o placar mostra "AGUARDANDO CLIMA" por um instante, e as bolas só descem com o selo já verde.
2. Com o sorteio misturando, aperte `L` e escolha outra cidade: aparece o aviso "Sorteio em andamento" e o local não muda. Clique em **Encerrar sorteio e trocar**: os globos voltam aos tubos e a cidade troca.
3. Durante o sorteio, aperte `Shift+L`: o painel abre já com o aviso.
4. Sem internet, aperte `Espaço` logo ao abrir: depois de até 5 s as bolas descem e o selo fica cinza `offline (2024)`.

### Varredura §6

Nada encontrado nas cinco classes.
